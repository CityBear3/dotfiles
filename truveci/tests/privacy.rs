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

    for path in [&destination, &alias] {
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
