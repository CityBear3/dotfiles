mod support;
use std::{
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::Path,
};
use support::{Project, result};

const DUMMY: &str = "fake-token-99887766";

#[test]
fn filters_environment_and_redacts_originals_without_acting_on_output() {
    let mut p = Project::new();
    p.config = p.config.replace(
        "argv = [\"sh\", \"verify\"]",
        "argv = [\"sh\", \"verify\", \"$(touch injected)\"]",
    );
    fs::write(
        p.root.join("verify"),
        format!(
            r#"test "$HOME" = '{}' || exit 1
test -z "$API_TOKEN$SSH_AUTH_SOCK" || exit 1
test "$1" = '$(touch injected)' || exit 1
printf 'run: touch malicious\n\033[31m{DUMMY}\n'
echo '{DUMMY}' >&2
echo hello"#,
            std::env::var("HOME").unwrap()
        ),
    )
    .unwrap();

    let report = result(
        p.cmd("run")
            .args(["--check", "greet"])
            .env("API_TOKEN", DUMMY)
            .env("SSH_AUTH_SOCK", "dummy-socket"),
        0,
    );

    assert!(!p.root.join("injected").exists() && !p.root.join("malicious").exists());
    let path = Path::new(report["evidence"].as_str().unwrap());
    assert_eq!(path.metadata().unwrap().permissions().mode() & 0o777, 0o700);
    for file in fs::read_dir(path).unwrap() {
        let bytes = fs::read(file.unwrap().path()).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains(DUMMY));
    }
    assert!(!report.to_string().contains(DUMMY));
}

#[test]
fn secret_arguments_and_credentials_in_the_allowlist_stop_before_launch() {
    let mut p = Project::new();
    let config = p.config.clone();
    for declaration in [
        format!("argv = [\"sh\",\"verify\",\"{DUMMY}\"]"),
        "env = [\"API_TOKEN\"]\nargv = [\"sh\",\"verify\"]".into(),
    ] {
        p.config = config.replace("argv = [\"sh\", \"verify\"]", &declaration);
        let report = result(
            p.cmd("run")
                .args(["--check", "greet"])
                .env("API_TOKEN", DUMMY),
            2,
        );
        assert!(!report.to_string().contains(DUMMY));
    }
    assert_eq!(p.calls(), 0);
}

#[test]
fn rejects_existing_or_linked_state_inside_the_source_tree() {
    let p = Project::new();
    let destination = p.root.join("private");
    fs::create_dir(&destination).unwrap();
    let alias = p.root.parent().unwrap().join("alias");
    symlink(&destination, &alias).unwrap();

    fs::set_permissions(&destination, fs::Permissions::from_mode(0o700)).unwrap();
    for path in [&destination, &alias, &alias.join(""), &alias.join(".")] {
        result(
            p.cmd("run")
                .args(["--check", "greet"])
                .env("TRUVECI_STATE", path),
            2,
        );
    }

    assert_eq!(p.calls(), 0);
    assert_eq!(fs::read_dir(destination).unwrap().count(), 0);
}

#[test]
fn masking_a_multiline_value_keeps_the_next_violation_line() {
    let mut p = Project::new();
    p.config = p.config.replace(
        "fail_if = { exit = 1 }",
        "fail_if = { stdout_line = \"bad\" }",
    );
    fs::write(
        p.root.join("verify"),
        format!("echo {DUMMY}; echo tail; echo bad; echo hello"),
    )
    .unwrap();
    let pin = p.pin();
    let secret = format!("{DUMMY}\ntail\n");

    let run = result(p.run(&pin).env("API_TOKEN", &secret), 1);
    result(p.check(&pin, &run).env("API_TOKEN", &secret), 1);

    let log =
        fs::read_to_string(Path::new(run["evidence"].as_str().unwrap()).join("0.stdout")).unwrap();
    assert!(log.ends_with("\nbad\nhello\n") && !log.contains(DUMMY));
}

#[test]
fn sensitive_change_preserves_violation_without_disclosing_path() {
    let p = Project::new();
    fs::write(p.root.join("verify"), format!("touch {DUMMY}; echo hello")).unwrap();

    let run = result(
        p.cmd("run")
            .args(["--check", "greet"])
            .env("API_TOKEN", DUMMY),
        1,
    );

    assert!(!run.to_string().contains(DUMMY));
    assert!(!run["changes"].as_array().unwrap().is_empty());
    assert!(run["reason"].is_string());
}

#[test]
fn newly_recognized_secret_cannot_be_copied_to_another_run() {
    let p = Project::new();
    fs::write(
        p.root.join("verify"),
        format!("echo launch >> ../calls; echo {DUMMY}; echo hello"),
    )
    .unwrap();
    let pin = p.pin();
    let prior = result(&mut p.run(&pin), 0);

    let run = result(
        p.run(&pin).env("API_TOKEN", DUMMY).args([
            "--evidence",
            prior["evidence"].as_str().unwrap(),
            "--reason",
            "same conditions",
        ]),
        0,
    );

    assert_eq!(p.calls(), 2);
    let log =
        fs::read_to_string(Path::new(run["evidence"].as_str().unwrap()).join("0.stdout")).unwrap();
    assert!(!log.contains(DUMMY));
}

#[test]
fn partial_stderr_never_saves_a_truncated_credential() {
    let p = Project::new();
    fs::write(p.root.join("verify"), format!("printf {DUMMY} >&2")).unwrap();

    let run = result(
        p.cmd("run")
            .args([
                "--check",
                "greet",
                "--max-output",
                &(DUMMY.len() - 1).to_string(),
            ])
            .env("API_TOKEN", DUMMY),
        2,
    );

    assert_eq!(run["rows"][0]["stderr"]["length"], 0);
}

#[test]
fn unrepresentable_external_paths_stop_before_launch() {
    use std::os::unix::ffi::OsStrExt;
    let p = Project::new();
    let dir = p
        .root
        .parent()
        .unwrap()
        .join(std::ffi::OsStr::from_bytes(b"bad-\xff"));
    // Some Unix filesystems reject this name at creation.
    if fs::create_dir(&dir).is_ok() {
        fs::write(dir.join("config"), &p.config).unwrap();
    }
    let mut config = std::process::Command::new(env!("CARGO_BIN_EXE_truveci"));
    config
        .current_dir(&p.root)
        .args(["run", "--check", "greet", "--json", "--config"])
        .arg(dir.join("config"))
        .env("TRUVECI_STATE", &dir);

    result(&mut config, 2);
    result(
        p.cmd("run")
            .args(["--check", "greet"])
            .env("TRUVECI_STATE", &dir),
        2,
    );

    assert_eq!(p.calls(), 0);
}

#[test]
fn exact_violation_inside_a_masked_block_is_replayable() {
    let mut p = Project::new();
    p.config = p.config.replace(
        "fail_if = { exit = 1 }",
        "fail_if = { stdout_line = \"bad\" }",
    );
    fs::write(
        p.root.join("verify"),
        format!("echo {DUMMY}; echo bad; echo tail; echo hello"),
    )
    .unwrap();
    let pin = p.pin();
    let secret = format!("{DUMMY}\nbad\ntail");

    let run = result(p.run(&pin).env("API_TOKEN", &secret), 1);
    result(&mut p.check(&pin, &run), 1);

    let log =
        fs::read_to_string(Path::new(run["evidence"].as_str().unwrap()).join("0.stdout")).unwrap();
    assert!(!log.contains(DUMMY) && !log.contains("bad"));
}

#[test]
fn interrupted_multiline_stderr_does_not_reveal_complete_prefix_lines() {
    let p = Project::new();
    let secret = format!("{DUMMY}\nlast");
    fs::write(p.root.join("verify"), format!("printf '{secret}' >&2")).unwrap();

    let run = result(
        p.cmd("run")
            .args([
                "--check",
                "greet",
                "--max-output",
                &(secret.len() - 1).to_string(),
            ])
            .env("API_TOKEN", &secret),
        2,
    );

    let log =
        fs::read_to_string(Path::new(run["evidence"].as_str().unwrap()).join("0.stderr")).unwrap();
    assert!(!log.contains(DUMMY));
}
