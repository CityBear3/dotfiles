mod support;
use serde_json::json;
use std::fs;
use support::{Project, result};

#[test]
fn the_original_pin_is_required_before_any_launch() {
    let mut p = Project::new();
    p.two_rows();
    let pin = p.pin();
    assert_eq!(p.calls(), 0);
    let original = p.matrix.clone();
    for rows in [
        json!([]),
        json!([original["rows"][0], original["rows"][0]]),
        json!([original["rows"][1], original["rows"][0]]),
    ] {
        p.matrix["rows"] = rows;
        result(&mut p.run(&pin), 2);
    }
    p.matrix = original.clone();
    p.matrix["version"] = json!(2);
    result(&mut p.run(&pin), 2);
    p.matrix = original;
    result(p.matrix_cmd("run").args(["--target", "worktree"]), 2);
    let config = p.config.clone();
    for changed in [
        config.replace("hello", "other"),
        config.replace("= 5", "= 4"),
        config.replace("sh\"", "sh\",\"-e\""),
    ] {
        p.config = changed;
        result(&mut p.run(&pin), 2);
    }
    p.config = config;
    fs::write(p.root.join("verify"), "echo changed >> ../calls").unwrap();
    result(&mut p.run(&pin), 2);
    assert_eq!(p.calls(), 0);
}

#[test]
fn planned_test_records_both_fixed_examples() {
    let mut p = Project::new();
    p.two_rows();
    p.matrix["planned"] = json!([{"path":"new.sh","purpose":"distinguish greetings","allowed":"hello","violation":"again"}]);
    for (i, example) in ["hello", "bad"].into_iter().enumerate() {
        p.matrix["rows"][i] = json!({"id":(["hello","again"][i]),"inline":{"cwd":".","argv":["sh","new.sh",example],"inputs":["new.sh"],"artifacts":[],"timeout_seconds":5,"expect":{"exit":0,"stdout_line":example},"fail_if":{"exit":1}}});
    }
    let pin = p.pin();
    fs::write(p.root.join("new.sh"), "echo \"$1\"").unwrap();

    let report = result(&mut p.run(&pin), 0);

    assert_eq!(report["rows"].as_array().unwrap().len(), 2);
    assert!(report["inputs"]["new.sh"].is_string());
    assert_eq!(report["rows"][1]["id"], "again");
    let dir = std::path::Path::new(report["evidence"].as_str().unwrap());
    for (i, expected) in ["hello\n", "bad\n"].iter().enumerate() {
        let bytes = fs::read(dir.join(format!("{i}.stdout"))).unwrap();
        assert_eq!(bytes, expected.as_bytes());
        use sha2::Digest;
        assert_eq!(
            report["rows"][i]["stdout"]["sha256"],
            format!("{:x}", sha2::Sha256::digest(bytes))
        );
    }
    let replay = result(&mut p.check(&pin, &report), 0);
    assert_eq!(replay["inputs"], report["inputs"]);
    assert_eq!(replay["rows"], report["rows"]);
    fs::write(p.root.join("new.sh"), "echo hello").unwrap();
    let stale = result(&mut p.check(&pin, &report), 2);
    assert!(
        stale["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["reason"] == "verification input changed")
    );
}

#[test]
fn shared_required_row_runs_once() {
    let mut p = Project::new();
    p.matrix["conditions"]
        .as_array_mut()
        .unwrap()
        .push(json!({"id":"second","rows":["hello"]}));
    let pin = p.pin();

    result(&mut p.run(&pin), 0);

    assert_eq!(p.calls(), 1);
}

#[test]
fn drift_exposes_resolved_conditions_and_missing_row_identity() {
    let mut p = Project::new();
    let pin = p.pin();
    p.config = p.config.replace("hello", "changed");
    let mismatch = result(&mut p.run(&pin), 2);
    p.matrix["rows"] = json!([]);
    let missing = result(&mut p.run(&pin), 2);

    assert_eq!(
        mismatch["contract"]["rows"][0]["command"]["expect"]["stdout_line"],
        "changed"
    );
    assert!(missing["reason"].as_str().unwrap().contains("hello"));
    assert_eq!(p.calls(), 0);
}

#[test]
fn changing_the_external_argument_parent_requires_approval() {
    let mut p = Project::new();
    p.config = p.config.replace(
        "\"sh\", \"verify\"",
        "\"sh\", \"verify\", \"${config_dir}\"",
    );
    let pin = p.pin();
    let other = p.tmp.path().join("other");
    fs::create_dir(&other).unwrap();
    fs::write(other.join("config"), &p.config).unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"));
    cmd.current_dir(&p.root)
        .args([
            "run",
            "--json",
            "--config",
            "../other/config",
            "--matrix",
            "../matrix",
            "--pin",
            &pin,
            "--target",
            "worktree",
        ])
        .env("TRUVECI_STATE", p.root.parent().unwrap().join("state"));

    result(&mut cmd, 2);
    assert_eq!(p.calls(), 0);
}
