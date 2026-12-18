mod support;
use std::{fs, path::Path};
use support::{Project, result};

#[test]
fn replay_recomputes_without_launch_and_rejects_incomplete_or_mixed_records() {
    let p = Project::new();
    let pin = p.pin();
    let run = result(&mut p.run(&pin), 0);
    let other = result(&mut p.run(&pin), 0);

    let check = result(&mut p.check(&pin, &run), 0);

    assert_eq!(check["rows"], run["rows"]);
    let dir = Path::new(run["evidence"].as_str().unwrap());
    let log = dir.join("0.stdout");
    let original = fs::read(&log).unwrap();
    fs::write(&log, "other\n").unwrap();
    result(&mut p.check(&pin, &run), 2);
    fs::write(&log, original).unwrap();
    let manifest = dir.join("record.json");
    let original = fs::read(&manifest).unwrap();
    fs::copy(
        Path::new(other["evidence"].as_str().unwrap()).join("record.json"),
        &manifest,
    )
    .unwrap();
    result(&mut p.check(&pin, &run), 2);
    fs::write(&manifest, original).unwrap();
    fs::rename(dir.join("complete"), dir.join("lost")).unwrap();
    result(&mut p.check(&pin, &run), 2);
    assert_eq!(p.calls(), 2);
}

#[test]
fn equal_length_change_invalidates_whole_tree_but_preserves_explicit_dependencies() {
    let mut p = Project::new();
    p.two_rows();
    fs::write(p.root.join("guide"), "old").unwrap();
    let pin = p.pin();
    let first = result(&mut p.run(&pin), 0);
    fs::write(p.root.join("guide"), "new").unwrap();

    let stale = result(&mut p.check(&pin, &first), 2);

    assert_eq!(stale["rows"][0]["status"], "PASS");
    assert_eq!(stale["rows"][1]["status"], "BLOCKED");
    assert_eq!(p.calls(), 2);
    let next = result(
        p.run(&pin).args([
            "--evidence",
            first["evidence"].as_str().unwrap(),
            "--reason",
            "guide outside dependencies",
        ]),
        0,
    );
    assert_eq!(p.calls(), 3);
    assert_eq!(next["rows"][0]["from"], first["run_id"]);
    result(&mut p.check(&pin, &next), 0);
    fs::write(
        Path::new(first["evidence"].as_str().unwrap()).join("0.stdout"),
        "lost",
    )
    .unwrap();
    result(&mut p.check(&pin, &next), 2);
}

#[test]
fn standalone_cannot_supply_acceptance_evidence() {
    let p = Project::new();
    let pin = p.pin();
    let run = result(p.cmd("run").args(["--check", "greet"]), 0);

    result(&mut p.check(&pin, &run), 2);

    assert_eq!(p.calls(), 1);
}

#[test]
fn a_confirmed_failure_survives_check_and_stops_following_rows() {
    let mut p = Project::new();
    p.two_rows();
    fs::write(p.root.join("verify"), "echo launch >> ../calls; exit 1").unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);
    let replay = result(&mut p.check(&pin, &run), 1);

    assert_eq!(replay["rows"][1]["status"], "SKIPPED");
    assert_eq!(p.calls(), 1);
}

#[test]
fn missing_saved_log_cannot_yield_pass_at_end_of_run() {
    let mut p = Project::new();
    p.two_rows();
    fs::write(p.root.join("verify"),"for f in ../state/*/0.stdout; do if test -f \"$f\"; then echo corrupted > \"$f\"; fi; done; echo hello").unwrap();
    let pin = p.pin();

    result(&mut p.run(&pin), 2);
}

#[test]
fn explicit_shared_dependency_dot_covers_the_entire_tree() {
    let mut p = Project::new();
    p.matrix["rows"][0]["dependencies"] = serde_json::json!(["."]);
    let pin = p.pin();
    let run = result(&mut p.run(&pin), 0);
    fs::write(p.root.join("input"), "updated").unwrap();

    result(&mut p.check(&pin, &run), 2);
}

#[test]
fn corrupted_ancestor_reports_the_original_row_and_stream() {
    let mut p = Project::new();
    p.two_rows();
    let pin = p.pin();
    let first = result(&mut p.run(&pin), 0);
    let mut latest = first.clone();
    for _ in 0..3 {
        latest = result(
            p.run(&pin).args([
                "--evidence",
                latest["evidence"].as_str().unwrap(),
                "--reason",
                "same tree",
            ]),
            0,
        );
    }
    result(&mut p.check(&pin, &latest), 0);
    let log = Path::new(first["evidence"].as_str().unwrap()).join("1.stderr");
    fs::write(&log, "wrong").unwrap();

    let damaged = result(&mut p.check(&pin, &latest), 2);
    fs::rename(&log, log.with_extension("lost")).unwrap();
    let missing = result(&mut p.check(&pin, &latest), 2);

    assert_eq!(damaged["reason"], "again: stderr mismatch");
    assert_eq!(missing["reason"], "again: stderr missing");
    assert_eq!(p.calls(), 2);
}

#[test]
fn failed_final_capture_preserves_known_failure_without_sealing_it() {
    let p = Project::new();
    fs::write(p.root.join("verify"), "ln -s .. escape; exit 1").unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);

    let dir = Path::new(run["evidence"].as_str().unwrap());
    let record: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("record.json")).unwrap()).unwrap();
    assert_eq!(record["rows"][0]["exit"], 1);
    assert_eq!(record["problem"], "final capture failed");
    assert!(record["after"].is_null());
    assert!(!dir.join("complete").exists());
}

#[test]
fn acceptance_never_takes_a_file_selector_or_a_limited_record() {
    let p = Project::new();
    let pin = p.pin();
    let original = result(&mut p.run(&pin), 0);
    let args = ["--file", "input"];

    result(p.matrix_cmd("prepare").args(args), 2);
    result(p.run(&pin).args(args), 2);
    result(p.check(&pin, &original).args(args), 2);
    let limited = result(p.cmd("run").args(["--check", "greet"]).args(args), 0);
    result(&mut p.check(&pin, &limited), 2);
    result(
        p.run(&pin).args([
            "--evidence",
            limited["evidence"].as_str().unwrap(),
            "--reason",
            "attempt reuse",
        ]),
        2,
    );

    assert_eq!(p.calls(), 2);
}
