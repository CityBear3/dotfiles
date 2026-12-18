mod support;
use serde_json::json;
use std::{fs, io::Write, process::Stdio};
use support::{Project, result};

#[test]
fn human_output_explains_an_absent_success_line() {
    let p = Project::new();
    fs::write(p.root.join("verify"), "echo hello-world").unwrap();

    fs::write(p.tmp.path().join("config"), &p.config).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"))
        .current_dir(&p.root)
        .env("TRUVECI_STATE", p.root.parent().unwrap().join("state"))
        .args(["run", "--config", "../config", "--check", "greet"])
        .output();
    let out = out.unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("BLOCKED"));
    let report = result(p.cmd("run").args(["--check", "greet"]), 2);
    assert_eq!(report["rows"][0]["reason"], "missing exact stdout line");
}

#[test]
fn check_reports_conditions_and_the_current_commit_after_commit_only_transition() {
    let p = Project::new();
    fs::write(p.root.join("input"), "next").unwrap();
    let pin = p.pin();
    let before = result(&mut p.run(&pin), 0);
    p.git(&["add", "input"]);
    p.git(&["commit", "-qm", "record unchanged content"]);

    let after = result(&mut p.check(&pin, &before), 0);

    assert_ne!(before["head"], after["current_head"]);
    assert!(after["current_head"].is_string());
    assert_eq!(after["conditions"][0]["id"], "greeting");
    assert_eq!(after["conditions"][0]["reviews"], json!(["wording"]));
}

#[test]
fn stdin_and_file_prepare_the_same_conditions() {
    let p = Project::new();
    let pin = p.pin();
    let mut child = p
        .cmd("prepare")
        .args(["--matrix", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    child
        .stdin
        .take()
        .unwrap()
        .write_all(p.matrix.to_string().as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();

    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap()["pin"],
        pin
    );
    assert_eq!(p.calls(), 0);
}

#[test]
fn earlier_row_cannot_redirect_a_later_check_by_replacing_its_input() {
    let mut p = Project::new();
    p.two_rows();
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls; echo 'echo extra >> ../calls' > verify; echo hello",
    )
    .unwrap();
    let pin = p.pin();

    let report = result(&mut p.run(&pin), 1);

    assert_eq!(p.calls(), 1);
    assert_eq!(report["rows"][1]["status"], "SKIPPED");
}

#[test]
fn review_only_matrix_does_not_generate_a_pass() {
    let mut p = Project::new();
    p.matrix["rows"] = json!([]);
    p.matrix["conditions"][0]["rows"] = json!([]);
    let pin = p.pin();

    let report = result(&mut p.run(&pin), 2);

    assert_eq!(report["reason"], "no mechanical rows");
    assert_eq!(p.calls(), 0);
}

#[test]
fn truncated_or_decorated_lines_do_not_satisfy_exact_match() {
    let p = Project::new();
    for output in [
        "hello-world",
        " hello",
        "hello ",
        "hello\\r",
        "hello\\033[0m",
    ] {
        fs::write(p.root.join("verify"), format!("printf '{output}\\n'")).unwrap();
        result(p.cmd("run").args(["--check", "greet"]), 2);
    }
    fs::write(p.root.join("verify"), "echo hello; echo error; exit 1").unwrap();
    result(p.cmd("run").args(["--check", "greet"]), 1);
}

#[test]
fn unrecognized_exit_is_inconclusive_and_a_missing_program_does_not_launch() {
    let mut p = Project::new();
    p.config = p.config.replace(", stdout_line = \"hello\"", "");
    fs::write(p.root.join("verify"), "exit 101").unwrap();
    result(p.cmd("run").args(["--check", "greet"]), 2);
    p.config = p.config.replace("\"sh\"", "\"unavailable-tool-truveci\"");
    result(p.cmd("run").args(["--check", "greet"]), 2);
    assert_eq!(p.calls(), 0);
}

#[test]
fn identity_tracks_executable_after_a_non_executable_path_entry() {
    use std::os::unix::fs::PermissionsExt;
    let mut p = Project::new();
    p.config = p.config.replace("\"sh\"", "\"runner-fixture\"");
    let parent = p.root.parent().unwrap();
    for dir in ["first", "second"] {
        fs::create_dir(parent.join(dir)).unwrap();
        fs::write(
            parent.join(dir).join("runner-fixture"),
            "#!/bin/sh\necho hello",
        )
        .unwrap();
    }
    let tool = parent.join("second/runner-fixture");
    fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
    let path = "../first:../second:/usr/bin:/bin";
    let pin = p.pin();
    let run = result(p.run(&pin).env("PATH", path), 0);
    fs::write(&tool, "#!/bin/sh\nexit 1").unwrap();

    result(p.check(&pin, &run).env("PATH", path), 2);
    result(
        p.run(&pin).env("PATH", path).args([
            "--evidence",
            run["evidence"].as_str().unwrap(),
            "--reason",
            "unchanged source",
        ]),
        1,
    );
}

#[test]
fn unavailable_later_program_does_not_hide_the_first_violation() {
    let mut p = Project::new();
    p.two_rows();
    p.config.push_str(
        &p.config
            .replace("checks.greet", "checks.unavailable")
            .replace("\"sh\"", "\"missing-later-tool\"")
            .replace("version = 1", ""),
    );
    p.matrix["rows"][1]["check"] = "unavailable".into();
    fs::write(p.root.join("verify"), "echo launch >> ../calls; exit 1").unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);
    let replay = result(&mut p.check(&pin, &run), 1);

    assert_eq!(replay["rows"][1]["status"], "SKIPPED");
    assert_eq!(p.calls(), 1);
}
