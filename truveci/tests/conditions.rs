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
