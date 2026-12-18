mod support;
use std::{fs, os::unix::fs::symlink};
use support::{Project, result};

#[test]
fn source_or_index_changes_fail_even_after_an_inconclusive_exit() {
    for script in [
        "echo changed > input",
        "echo changed > input; git add input; printf initial > input",
        "echo new > untracked",
    ] {
        let p = Project::new();
        fs::write(p.root.join("verify"), format!("{script}\nexit 37")).unwrap();

        let report = result(p.cmd("run").args(["--check", "greet"]), 1);

        assert!(!report["changes"].as_array().unwrap().is_empty());
        assert!(
            !std::process::Command::new("git")
                .current_dir(&p.root)
                .args(["status", "--porcelain"])
                .output()
                .unwrap()
                .stdout
                .is_empty()
        );
    }
}

#[test]
fn escapes_and_undeclared_artifacts_do_not_launch() {
    let mut p = Project::new();
    symlink("..", p.root.join("escape")).unwrap();
    fs::write(p.root.join(".gitignore"), "out/\nverify\ninput\n").unwrap();
    let config = p.config.clone();

    for path in ["../", "escape/", "input", "verify", "plain/"] {
        p.config = config.replace("artifacts = []", &format!("artifacts = [\"{path}\"]"));
        result(p.cmd("run").args(["--check", "greet"]), 2);
    }
    p.config = config.replace("cwd = \".\"", "cwd = \"escape\"");
    result(p.cmd("run").args(["--check", "greet"]), 2);

    assert_eq!(p.calls(), 0);
}

#[test]
fn only_declared_ignored_artifacts_can_change() {
    let mut p = Project::new();
    fs::write(p.root.join(".gitignore"), "out/\n").unwrap();
    fs::write(
        p.root.join("verify"),
        "mkdir -p out; echo data >> out/log; echo hello",
    )
    .unwrap();
    result(p.cmd("run").args(["--check", "greet"]), 1);
    p.config = p.config.replace("artifacts = []", "artifacts = [\"out/\"]");

    let report = result(p.cmd("run").args(["--check", "greet"]), 0);

    assert!(!report["artifacts"].as_array().unwrap().is_empty());
}

#[test]
fn range_cannot_claim_a_dirty_checkout() {
    let mut p = Project::new();
    p.matrix["scope"] = "range".into();
    let sha = std::process::Command::new("git")
        .current_dir(&p.root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let head = String::from_utf8(sha.stdout).unwrap();
    let id = head.trim();
    let scope = format!("range:{id}:{id}");
    let pin = p.pin();
    let run = || {
        let mut cmd = p.matrix_cmd("run");
        cmd.args(["--pin", &pin, "--target", &scope]);
        cmd
    };

    result(&mut run(), 0);
    fs::write(p.root.join("input"), "changed").unwrap();
    result(&mut run(), 2);

    assert_eq!(p.calls(), 1);
}

#[test]
fn adding_an_ignored_artifact_to_the_index_is_a_violation() {
    let mut p = Project::new();
    fs::write(p.root.join(".gitignore"), "out/\n").unwrap();
    fs::write(
        p.root.join("verify"),
        "mkdir out; echo data > out/log; git add -f out/log; echo hello",
    )
    .unwrap();
    p.config = p.config.replace("artifacts = []", "artifacts = [\"out/\"]");

    let report = result(p.cmd("run").args(["--check", "greet"]), 1);

    assert!(report["changes"].to_string().contains("index:out/log"));
}

#[test]
fn preparation_cannot_read_an_escaped_verification_input() {
    let mut p = Project::new();
    p.config = p
        .config
        .replace("inputs = [\"verify\"]", "inputs = [\"../config\"]");

    result(&mut p.matrix_cmd("prepare"), 2);

    assert_eq!(p.calls(), 0);
}

#[test]
fn git_flags_cannot_hide_dirty_content_in_a_range() {
    let mut p = Project::new();
    p.matrix["scope"] = "range".into();
    let sha = std::process::Command::new("git")
        .current_dir(&p.root)
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let head = String::from_utf8(sha.stdout).unwrap();
    let id = head.trim();
    let pin = p.pin();
    p.git(&["update-index", "--assume-unchanged", "input"]);
    fs::write(p.root.join("input"), "changed").unwrap();

    result(
        p.matrix_cmd("run")
            .args(["--pin", &pin, "--target", &format!("range:{id}:{id}")]),
        2,
    );

    assert_eq!(p.calls(), 0);
}
