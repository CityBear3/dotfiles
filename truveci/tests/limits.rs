mod support;
use std::{
    fs,
    process::Stdio,
    time::{Duration, Instant},
};
use support::{Project, result};

#[test]
fn holding_a_tree_excludes_only_that_tree_and_interrupt_kills_group() {
    let p = Project::new();
    let other = Project::new();
    fs::write(p.root.join("verify"), "sleep 8 & echo $! > ../pid; wait").unwrap();
    let child = p
        .cmd("run")
        .args(["--check", "greet"])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(4);
    let pid_file = p.tmp.path().join("pid");
    while fs::read_to_string(&pid_file)
        .unwrap_or_default()
        .trim()
        .is_empty()
    {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    let pid = fs::read_to_string(pid_file)
        .unwrap()
        .trim()
        .parse::<i32>()
        .unwrap();
    let second = p.cmd("run").args(["--check", "greet"]).output().unwrap();
    result(other.cmd("run").args(["--check", "greet"]), 0);
    // SAFETY: address only this test's live process.
    unsafe {
        libc::kill(child.id() as i32, libc::SIGTERM);
    }
    let interrupted = child.wait_with_output().unwrap();

    assert!(Instant::now() < deadline);
    assert_eq!(second.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&second.stdout).contains("locked"));
    assert_eq!(interrupted.status.code(), Some(2));
    // SAFETY: signal zero probes existence only.
    assert_eq!(unsafe { libc::kill(pid, 0) }, -1);
}

#[test]
fn output_limit_keeps_confirmed_failure_and_stops_following_rows() {
    let mut p = Project::new();
    p.two_rows();
    p.config = p.config.replace(
        "fail_if = { exit = 1 }",
        "fail_if = { stdout_line = \"bad\" }",
    );
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls; echo bad; yes x | head -10000",
    )
    .unwrap();
    let pin = p.pin();

    let run = result(p.run(&pin).args(["--max-output", "128"]), 1);

    assert_eq!(p.calls(), 1);
    assert_eq!(run["rows"][1]["status"], "SKIPPED");
    assert_eq!(run["rows"][0]["reason"], "output limit");
    result(&mut p.check(&pin, &run), 1);
}

#[test]
fn exhausted_storage_cannot_pass_and_retry_reserves_another_id() {
    let p = Project::new();
    let pin = p.pin();

    let first = result(p.run(&pin).args(["--max-evidence", "100"]), 2);
    let next = result(&mut p.run(&pin), 0);

    assert_ne!(first["run_id"], next["run_id"]);
    assert_eq!(first["reason"], "evidence capacity exceeded");
    result(&mut p.check(&pin, &first), 2);
}

#[test]
fn caller_timeout_keeps_final_source_violation() {
    let p = Project::new();
    fs::write(p.root.join("verify"), "echo changed > input; sleep 6").unwrap();
    let pin = p.pin();
    let start = Instant::now();

    let report = result(p.run(&pin).args(["--max-seconds", "1"]), 1);

    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(report["rows"][0]["reason"], "timeout");
    assert_eq!(report["changes"][0], "input");
}

#[test]
fn expired_check_never_passes_or_replaces_a_confirmed_failure() {
    for (script, exit, check) in [("echo hello", 0, 2), ("exit 1", 1, 1)] {
        let p = Project::new();
        fs::write(p.root.join("verify"), script).unwrap();
        let pin = p.pin();
        let run = result(&mut p.run(&pin), exit);

        result(p.check(&pin, &run).args(["--max-seconds", "0"]), check);
        result(&mut p.check(&pin, &run), exit);
    }
}

#[test]
fn an_inherited_pipe_is_bounded_and_never_passes() {
    let p = Project::new();
    fs::write(p.root.join("verify"), "sleep 8 & echo hello").unwrap();
    let start = Instant::now();

    let result = result(p.cmd("run").args(["--check", "greet"]), 2);

    assert!(start.elapsed() < Duration::from_secs(5));
    assert!(
        result["rows"][0]["reason"]
            .as_str()
            .unwrap()
            .contains("pipe")
    );
}

#[test]
fn cancellation_during_replay_stops_acceptance_without_changing_the_record() {
    use std::os::unix::fs::PermissionsExt;
    let p = Project::new();
    let root = p.root.parent().unwrap();
    let git = root.join("git");
    // Pause a Git query during target capture, after signal registration.
    fs::write(
        &git,
        r#"#!/bin/sh
if test -e ../pause; then
    echo ready > ../observed
    sleep 1
fi
PATH="${PATH#*:}"
export PATH
exec git "$@"
"#,
    )
    .unwrap();
    fs::set_permissions(&git, fs::Permissions::from_mode(0o700)).unwrap();
    let path = format!("{}:{}", root.display(), std::env::var("PATH").unwrap());
    let pin = p.pin();
    let first = result(p.run(&pin).env("PATH", &path), 0);
    fs::write(root.join("pause"), "").unwrap();
    let child = p
        .check(&pin, &first)
        .env("PATH", &path)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let start = Instant::now();
    while !root.join("observed").exists() {
        assert!(start.elapsed() < Duration::from_secs(5));
        std::thread::sleep(Duration::from_millis(5));
    }

    // SAFETY: this process is our own unreaped child.
    assert_eq!(unsafe { libc::kill(child.id() as i32, libc::SIGTERM) }, 0);
    fs::rename(root.join("pause"), root.join("resume")).unwrap();
    let out = child.wait_with_output().unwrap();

    assert_eq!(out.status.code(), Some(2));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["status"], "BLOCKED");
    result(p.check(&pin, &first).env("PATH", &path), 0);
    assert_eq!(p.calls(), 1);
}

#[test]
fn stdout_eof_completes_the_last_line_before_a_later_timeout() {
    let mut p = Project::new();
    p.config = p
        .config
        .replace(
            "fail_if = { exit = 1 }",
            "fail_if = { stdout_line = \"bad\" }",
        )
        .replace("timeout_seconds = 5", "timeout_seconds = 1");
    fs::write(p.root.join("verify"), "printf bad; exec 1>&-; sleep 5").unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);
    let replay = result(&mut p.check(&pin, &run), 1);

    assert_eq!(replay["rows"][0]["stdout"]["length"], 3);
    assert_eq!(run["rows"][0]["reason"], "timeout");
}
