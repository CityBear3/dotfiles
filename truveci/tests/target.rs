mod support;
use std::{fs, os::unix::fs::symlink};
use support::{Project, result};

#[test]
fn source_or_index_changes_fail_even_after_an_inconclusive_exit() {
    for (script, change, file, index) in [
        ("echo changed > input", "input", "changed\n", "initial"),
        (
            "echo changed > input; git add input; printf initial > input",
            "index:input",
            "initial",
            "changed\n",
        ),
        ("echo new > untracked", "untracked", "initial", "initial"),
    ] {
        let p = Project::new();
        fs::write(p.root.join("verify"), format!("{script}\nexit 37")).unwrap();

        let report = result(p.cmd("run").args(["--check", "greet"]), 1);

        assert_eq!(report["changes"], serde_json::json!([change]));
        assert_eq!(fs::read_to_string(p.root.join("input")).unwrap(), file);
        let staged = p.git_command().args(["show", ":input"]).output().unwrap();
        assert!(staged.status.success());
        assert_eq!(staged.stdout, index.as_bytes());
        if change == "untracked" {
            assert_eq!(fs::read_to_string(p.root.join(change)).unwrap(), "new\n");
        }
    }
}

#[test]
fn escapes_and_undeclared_artifacts_do_not_launch() {
    for path in ["../", "escape/", "tracked/", "ignored-check", "plain/"] {
        let mut p = Project::new();
        fs::write(
            p.root.join(".gitignore"),
            "safe/\ntracked/\nignored-check\n",
        )
        .unwrap();
        fs::copy(p.root.join("verify"), p.root.join("ignored-check")).unwrap();
        fs::create_dir(p.root.join("tracked")).unwrap();
        fs::write(p.root.join("tracked/data"), "tracked").unwrap();
        p.git(&["add", "-f", "tracked/data"]);
        let config = p.config.replace("\"verify\"", "\"ignored-check\"");
        p.config = config.replace("artifacts = []", "artifacts = [\"safe/\"]");
        result(&mut p.matrix_cmd("prepare"), 0);
        result(p.cmd("run").args(["--check", "greet"]), 0);
        assert_eq!(p.calls(), 1);
        if path == "escape/" {
            symlink("..", p.root.join("escape")).unwrap();
            p.config = config.replace("cwd = \".\"", "cwd = \"escape\"");
            result(&mut p.matrix_cmd("prepare"), 2);
        }
        p.config = config.replace("artifacts = []", &format!("artifacts = [\"{path}\"]"));
        result(&mut p.matrix_cmd("prepare"), 2);
        result(p.cmd("run").args(["--check", "greet"]), 2);
        assert_eq!(p.calls(), 1);
    }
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
    let sha = p
        .git_command()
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
        "mkdir out; echo data > out/log; git add -f out/log; mv input ../moved; echo hello",
    )
    .unwrap();
    p.config = p.config.replace("artifacts = []", "artifacts = [\"out/\"]");

    let report = result(p.cmd("run").args(["--check", "greet"]), 1);

    assert!(report["changes"].to_string().contains("index:out/log"));
    assert!(
        report["changes"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("input"))
    );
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
    let sha = p
        .git_command()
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

#[test]
fn fixture_git_leaves_callers_index_and_head_untouched() {
    let caller = Project::new();
    let index = caller.root.join(".git/index");
    let head = caller.root.join(".git/HEAD");
    let before = (fs::read(&index).unwrap(), fs::read(&head).unwrap());
    let outcome = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "preparation_cannot_read_an_escaped_verification_input",
        ])
        .env("GIT_INDEX_FILE", &index)
        .output()
        .unwrap();

    assert!(outcome.status.success(), "{outcome:?}");
    assert_eq!(before, (fs::read(index).unwrap(), fs::read(head).unwrap()));
}

#[test]
fn a_subdirectory_cannot_claim_a_worktree_or_bypass_its_lock() {
    let p = Project::new();
    let sub = p.root.join("sub");
    fs::create_dir(&sub).unwrap();
    fs::copy(p.root.join("verify"), sub.join("verify")).unwrap();
    fs::write(p.root.join("config"), &p.config).unwrap();
    fs::write(p.root.join("matrix"), p.matrix.to_string()).unwrap();
    let pin = p.pin();
    let lock = fs::File::open(&p.root).unwrap();
    lock.try_lock().unwrap();

    result(p.run(&pin).current_dir(&sub), 2);

    assert!(!p.root.join("calls").exists());
}

#[test]
fn missing_config_does_not_hide_other_changes() {
    let p = Project::new();
    fs::write(p.root.join("config"), &p.config).unwrap();
    p.git(&["add", "config"]);
    fs::write(
        p.root.join("verify"),
        "mv config ../moved; echo changed > input; git add input; echo hello",
    )
    .unwrap();
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"));
    cmd.current_dir(&p.root)
        .args(["run", "--config", "config", "--check", "greet", "--json"])
        .env("TRUVECI_STATE", p.root.parent().unwrap().join("state"));

    let report = result(&mut cmd, 1);

    for change in ["config", "input", "index:input"] {
        assert!(
            report["changes"]
                .as_array()
                .unwrap()
                .contains(&serde_json::json!(change))
        );
    }
}

fn with_output() -> Project {
    let mut p = Project::new();
    fs::write(p.root.join(".gitignore"), "out/\n").unwrap();
    p.config = p.config.replace("artifacts = []", "artifacts = [\"out/\"]");
    p
}

#[test]
fn artifact_hardlinks_must_be_confined_to_outputs() {
    for (origin, code) in [("input", 2), ("../external", 2), ("out/a", 0)] {
        let p = with_output();
        fs::create_dir(p.root.join("out")).unwrap();
        fs::write(p.root.join(origin), "data").unwrap();
        fs::hard_link(p.root.join(origin), p.root.join("out/b")).unwrap();

        result(p.cmd("run").args(["--check", "greet"]), code);
        assert_eq!(p.calls(), usize::from(code == 0));
    }
}

#[test]
fn a_redirected_artifact_blocks_subsequent_rows() {
    let mut p = with_output();
    p.two_rows();
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls; test -L out || ln -s .. out; echo hello",
    )
    .unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 2);

    assert_eq!(p.calls(), 1);
    assert_eq!(run["rows"][1]["status"], "SKIPPED");
}

#[test]
fn external_observations_allow_output_changes_only_within_this_run() {
    let mut p = with_output();
    p.two_rows();
    for row in p.matrix["rows"].as_array_mut().unwrap() {
        row["external_state"] = true.into();
    }
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls; mkdir -p out; echo data >> out/log; echo hello",
    )
    .unwrap();
    let pin = p.pin();
    let first = result(&mut p.run(&pin), 0);

    result(&mut p.check(&pin, &first), 0);
    result(
        p.run(&pin).args([
            "--evidence",
            first["evidence"].as_str().unwrap(),
            "--reason",
            "verify freshness",
        ]),
        0,
    );

    assert_eq!(p.calls(), 4);
}

#[test]
fn repeated_files_compare_and_record_only_the_selected_paths() {
    use serde_json::json;
    let p = Project::new();
    fs::write(p.root.join("a,b"), "original").unwrap();
    fs::write(
        p.root.join("verify"),
        "echo changed >> outside; git add outside; echo hello",
    )
    .unwrap();
    let full = result(p.cmd("run").args(["--check", "greet"]), 1);
    assert!(
        full["changes"]
            .as_array()
            .unwrap()
            .contains(&json!("outside"))
    );
    let args = ["--check", "greet", "--file", "a,b", "--file", "input"];

    let run = result(p.cmd("run").args(args), 0);

    assert_eq!(run["mode"], "standalone-only");
    assert_eq!(run["selected_files"], json!(["a,b", "input"]));
    let record: serde_json::Value = serde_json::from_slice(
        &fs::read(std::path::Path::new(run["evidence"].as_str().unwrap()).join("record.json"))
            .unwrap(),
    )
    .unwrap();
    assert_eq!(record["standalone"], true);
    assert_eq!(record["contract"]["matrix"]["authority"], "standalone-only");
    for boundary in ["before", "after"] {
        assert_eq!(record[boundary]["selected_files"], run["selected_files"]);
        assert_eq!(record[boundary]["files"].as_object().unwrap().len(), 2);
        assert!(record[boundary]["files"]["a,b"].is_string());
    }
    assert_eq!(
        fs::read_to_string(p.root.join("outside")).unwrap(),
        "changed\nchanged\n"
    );
    fs::create_dir_all(p.root.join("unrelated/.git")).unwrap();
    fs::write(
        p.root.join("verify"),
        "echo edited > a,b; mv input ../saved; echo hello",
    )
    .unwrap();
    let changed = result(p.cmd("run").args(args), 1);
    assert_eq!(changed["changes"], json!(["a,b", "input"]));
}

#[test]
fn selected_files_keep_mandatory_inputs_and_git_index_entries() {
    let p = Project::new();
    fs::write(p.root.join("verify"),"echo edit > input; git add input; printf initial > input; echo extra >> verify; echo hello").unwrap();

    let run = result(
        p.cmd("run").args(["--check", "greet", "--file", "./input"]),
        1,
    );

    for change in ["index:input", "input:verify"] {
        assert!(
            run["changes"]
                .as_array()
                .unwrap()
                .contains(&serde_json::json!(change))
        );
    }
}

#[test]
fn an_invalid_selection_does_not_launch_or_fall_back_to_full_scope() {
    let p = Project::new();
    symlink("../config", p.root.join("link")).unwrap();
    for bad in [
        "",
        ".",
        "../config",
        "/dev/null",
        "link",
        ".git/HEAD",
        "missing",
    ] {
        result(
            p.cmd("run")
                .args(["--check", "greet", "--file", "input", "--file", bad]),
            2,
        );
    }
    assert_eq!(p.calls(), 0);
}

#[test]
fn replacing_a_selected_file_is_a_violation_without_following_the_replacement() {
    for replacement in ["mkdir input", "ln -s ../config input"] {
        let p = Project::new();
        fs::write(
            p.root.join("verify"),
            format!("mv input ../old; {replacement}; echo hello"),
        )
        .unwrap();

        let run = result(
            p.cmd("run").args(["--check", "greet", "--file", "input"]),
            1,
        );

        assert_eq!(run["changes"], serde_json::json!(["input"]));
    }
}

#[test]
fn mandatory_config_detects_new_and_retargeted_links_even_outside_the_selection() {
    for initial_link in [false, true] {
        for limited in [true, false] {
            let p = Project::new();
            for name in ["a", "b"] {
                fs::write(p.root.join(name), &p.config).unwrap();
            }
            if initial_link {
                symlink("a", p.root.join("config")).unwrap();
            } else {
                fs::write(p.root.join("config"), &p.config).unwrap();
            }
            p.git(&["add", "config"]);
            fs::write(
                p.root.join("verify"),
                "mv config ../old; ln -s b config; echo hello",
            )
            .unwrap();
            let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"));
            cmd.current_dir(&p.root)
                .args(["run", "--check", "greet", "--config", "config", "--json"])
                .env("TRUVECI_STATE", p.root.parent().unwrap().join("state"));
            if limited {
                cmd.args(["--file", "input"]);
            }

            let run = result(&mut cmd, 1);

            assert!(
                run["changes"]
                    .as_array()
                    .unwrap()
                    .contains(&serde_json::json!("config"))
            );
        }
    }
}

#[test]
fn replacement_of_a_selected_verification_input_preserves_the_violation() {
    for replace in ["mkdir verify", "ln -s ../old verify"] {
        let p = Project::new();
        fs::write(
            p.root.join("verify"),
            format!("mv verify ../old; {replace}; echo hello"),
        )
        .unwrap();

        let run = result(
            p.cmd("run").args(["--check", "greet", "--file", "verify"]),
            1,
        );

        assert_eq!(
            run["changes"],
            serde_json::json!(["verify", "input:verify"])
        );
    }
}

#[test]
fn new_output_alias_keeps_source_delta_and_blocks_evidence_reuse() {
    let p = with_output();
    fs::write(
        p.root.join("verify"),
        "mkdir out; ln input out/log; echo change >> out/log; echo hello",
    )
    .unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);

    assert!(
        run["changes"]
            .as_array()
            .unwrap()
            .contains(&serde_json::json!("input"))
    );
    assert_eq!(
        fs::read_to_string(p.root.join("input")).unwrap(),
        "initialchange\n"
    );
    assert!(
        !std::path::Path::new(run["evidence"].as_str().unwrap())
            .join("complete")
            .exists()
    );
    fs::rename(p.root.join("out/log"), p.tmp.path().join("retained")).unwrap();
    result(&mut p.check(&pin, &run), 2);
}

#[test]
fn later_rows_only_write_through_links_confined_to_artifacts() {
    for (source, launches, code) in [("input", 1, 1), ("out/internal", 2, 0)] {
        let mut p = with_output();
        p.two_rows();
        fs::write(p.root.join("verify"),format!("echo launch >> ../calls; if test -f out/log; then echo change >> out/log; else mkdir out; touch out/internal; ln {source} out/log; fi; echo hello")).unwrap();
        let pin = p.pin();

        let run = result(&mut p.run(&pin), code);

        assert_eq!(p.calls(), launches);
        assert_eq!(fs::read_to_string(p.root.join("input")).unwrap(), "initial");
        if launches == 1 {
            assert_eq!(run["rows"][1]["status"], "SKIPPED");
        }
    }
}

#[test]
fn limited_capture_retains_known_changes_when_an_output_is_redirected() {
    for (script, change) in [
        ("echo changed >> out/log", "input"),
        ("mv ../config ../old", "config"),
    ] {
        let p = with_output();
        fs::write(
            p.root.join("verify"),
            format!("mkdir out; ln -s ../input out/log; {script}; echo hello"),
        )
        .unwrap();

        let run = result(
            p.cmd("run").args(["--check", "greet", "--file", "input"]),
            1,
        );

        assert_eq!(run["changes"], serde_json::json!([change]));
        let dir = std::path::Path::new(run["evidence"].as_str().unwrap());
        assert!(!dir.join("complete").exists());
        let record: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("record.json")).unwrap()).unwrap();
        assert_eq!(record["after"]["incomplete"], true);
    }
}

#[test]
fn moving_the_working_directory_keeps_observed_deletions() {
    let mut p = Project::new();
    fs::create_dir(p.root.join("work")).unwrap();
    fs::write(p.root.join("work/data"), "data").unwrap();
    p.git(&["add", "work/data"]);
    p.config = p
        .config
        .replace("cwd = \".\"", "cwd = \"work\"")
        .replace("\"sh\", \"verify\"", "\"sh\", \"../verify\"");
    fs::write(p.root.join("verify"), "cd ..; mv work ../moved; echo hello").unwrap();

    let run = result(p.cmd("run").args(["--check", "greet"]), 1);

    assert_eq!(run["changes"], serde_json::json!(["work/data"]));
    assert!(
        !std::path::Path::new(run["evidence"].as_str().unwrap())
            .join("complete")
            .exists()
    );
}

#[test]
fn case_aliases_do_not_count_as_separate_output_links() {
    let mut p = with_output();
    fs::create_dir_all(p.root.join("build/Logs")).unwrap();
    if !p.root.join("build/logs").exists() {
        return; // Distinct directories on a case-sensitive filesystem.
    }
    fs::write(p.root.join(".gitignore"), "build/\n").unwrap();
    p.config = p.config.replace("\"out/\"", "\"build/Logs/\"");
    p.config.push_str(
        &p.config
            .replace("checks.greet", "checks.lower")
            .replace("build/Logs", "build/logs")
            .replace("version = 1", ""),
    );
    p.two_rows();
    p.matrix["rows"][1]["check"] = "lower".into();
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls
         if test -f build/Logs/log; then
             echo change >> build/Logs/log
         else
             ln input build/Logs/log
         fi
         echo hello",
    )
    .unwrap();
    let pin = p.pin();

    let run = result(&mut p.run(&pin), 1);

    assert_eq!(p.calls(), 1);
    assert_eq!(fs::read_to_string(p.root.join("input")).unwrap(), "initial");
    assert_eq!(run["rows"][1]["status"], "SKIPPED");
}

#[test]
fn selected_mode_tracks_config_link_index_through_a_parent_alias() {
    for name in ["config", "CONFIG"] {
        let p = Project::new();
        for target in ["a", "b"] {
            fs::write(p.root.join(target), &p.config).unwrap();
        }
        symlink("a", p.root.join("config")).unwrap();
        if !p.root.join(name).exists() {
            continue;
        }
        p.git(&["add", "config"]);
        fs::rename(p.root.join("config"), p.tmp.path().join("old")).unwrap();
        symlink("b", p.root.join("config")).unwrap();
        let alias = p.tmp.path().join("alias");
        symlink(&p.root, &alias).unwrap();
        fs::write(p.root.join("verify"), "git add config; echo hello").unwrap();
        let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"));
        cmd.current_dir(&p.root)
            .args([
                "run", "--json", "--check", "greet", "--file", "input", "--config",
            ])
            .arg(alias.join(name))
            .env(
                "TRUVECI_STATE",
                p.tmp.path().canonicalize().unwrap().join("state"),
            );

        let run = result(&mut cmd, 1);

        assert_eq!(run["changes"], serde_json::json!(["index:config"]));
    }
}

#[test]
fn a_carried_row_cannot_bypass_the_next_launch_guard() {
    let mut p = with_output();
    p.two_rows();
    p.matrix["rows"][0]["external_state"] = true.into();
    p.matrix["rows"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"id":"last","check":"greet","external_state":true}));
    p.matrix["conditions"][0]["rows"] = serde_json::json!(["hello", "again", "last"]);
    fs::write(
        p.root.join("verify"),
        "echo launch >> ../calls
         if test -f ../trigger; then mkdir -p out; ln input out/log; fi
         echo hello",
    )
    .unwrap();
    let pin = p.pin();
    let first = result(&mut p.run(&pin), 0);
    fs::write(p.tmp.path().join("trigger"), "").unwrap();

    let run = result(
        p.run(&pin).args([
            "--evidence",
            first["evidence"].as_str().unwrap(),
            "--reason",
            "refresh external",
        ]),
        1,
    );

    assert_eq!(p.calls(), 4);
    assert_eq!(run["rows"][1]["status"], "PASS");
    assert_eq!(run["rows"][2]["status"], "SKIPPED");
}

#[test]
fn unreadable_files_do_not_erase_known_deltas_or_imply_deletion() {
    use serde_json::json;
    for (script, expected) in [
        ("echo changed >> input; chmod 000 z", json!(["input"])),
        ("mv ../config ../old; chmod 000 input", json!(["config"])),
        ("mv z ../old; chmod 000 input", json!(["z"])),
        ("echo changed >> input; chmod 000 verify", json!(["input"])),
        (
            "echo changed >> input; chmod 000 ../config",
            json!(["input"]),
        ),
        ("chmod 000 z", json!([])),
    ] {
        let p = Project::new();
        fs::write(p.root.join("z"), "data").unwrap();
        fs::write(p.root.join("verify"), format!("{script}; echo hello")).unwrap();
        let known = expected != json!([]);

        let run = result(
            p.cmd("run")
                .args(["--check", "greet", "--file", "input", "--file", "z"]),
            if known { 1 } else { 2 },
        );

        assert_eq!(run["changes"], expected, "{script}");
        assert_eq!(run["rows"][0]["status"], "PASS");
        let dir = std::path::Path::new(run["evidence"].as_str().unwrap());
        assert!(!dir.join("complete").exists());
        if known {
            let record: serde_json::Value =
                serde_json::from_slice(&fs::read(dir.join("record.json")).unwrap()).unwrap();
            assert_eq!(record["after"]["incomplete"], true);
        }
    }
}

#[test]
fn selected_comparison_keeps_the_physical_index_key_of_required_inputs() {
    let mut p = Project::new();
    if !p.root.join("VERIFY").exists() {
        return; // These are separate files on a case-sensitive volume.
    }
    p.config = p
        .config
        .replace("inputs = [\"verify\"]", "inputs = [\"VERIFY\"]");
    fs::write(p.root.join("verify"), "git add verify; echo hello").unwrap();

    let run = result(
        p.cmd("run").args(["--check", "greet", "--file", "input"]),
        1,
    );

    assert_eq!(run["changes"], serde_json::json!(["index:verify"]));
    assert_eq!(run["selected_files"], serde_json::json!(["input"]));
    assert!(run["inputs"]["VERIFY"].is_string());
}
