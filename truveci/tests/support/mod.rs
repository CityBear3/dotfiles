#![allow(dead_code)]
use serde_json::{Value, json};
use std::{fs, path::PathBuf, process::Command};

pub struct Project {
    pub tmp: tempfile::TempDir,
    pub root: PathBuf,
    pub matrix: Value,
    pub config: String,
}

impl Project {
    pub fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap().join("project");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("input"), "initial").unwrap();
        fs::write(root.join("verify"), "echo launch >> ../calls\necho hello\n").unwrap();
        let config =
            include_str!("../sample/config.toml").replace("${config_dir}/greet.sh", "verify");
        let matrix = serde_json::from_str(include_str!("../sample/matrix.json")).unwrap();
        let p = Self {
            tmp,
            root,
            matrix,
            config,
        };
        p.git(&["init", "-q"]);
        p.git(&["add", "."]);
        p.git(&["commit", "-qm", "initial"]);
        p
    }

    pub fn git_command(&self) -> Command {
        let mut cmd = Command::new("git");
        cmd.env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap())
            .current_dir(&self.root);
        cmd
    }

    pub fn git(&self, args: &[&str]) {
        assert!(
            self.git_command()
                .args([
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.invalid",
                    "-c",
                    "commit.gpgSign=false",
                    "-c",
                    "core.hooksPath=/dev/null"
                ])
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }

    pub fn cmd(&self, op: &str) -> Command {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_truveci"));
        fs::write(self.tmp.path().join("config"), &self.config).unwrap();
        fs::write(self.tmp.path().join("matrix"), self.matrix.to_string()).unwrap();
        cmd.current_dir(&self.root)
            .env(
                "TRUVECI_STATE",
                self.tmp.path().canonicalize().unwrap().join("state"),
            )
            .args([op, "--json", "--config", "../config"]);
        cmd
    }

    pub fn matrix_cmd(&self, op: &str) -> Command {
        let mut cmd = self.cmd(op);
        cmd.args(["--matrix", "../matrix"]);
        cmd
    }

    pub fn pin(&self) -> String {
        result(&mut self.matrix_cmd("prepare"), 0)["pin"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    pub fn run(&self, pin: &str) -> Command {
        let mut cmd = self.matrix_cmd("run");
        cmd.args(["--target", "worktree", "--pin", pin]);
        cmd
    }

    pub fn check(&self, pin: &str, run: &Value) -> Command {
        let mut cmd = self.matrix_cmd("check");
        cmd.args([
            "--target",
            "worktree",
            "--pin",
            pin,
            "--evidence",
            run["evidence"].as_str().unwrap(),
        ]);
        cmd
    }

    pub fn calls(&self) -> usize {
        fs::read_to_string(self.tmp.path().join("calls"))
            .unwrap_or_default()
            .lines()
            .count()
    }

    pub fn two_rows(&mut self) {
        self.matrix["rows"][0]["dependencies"] = json!(["input"]);
        self.matrix["rows"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":"again","check":"greet"}));
        self.matrix["conditions"][0]["rows"] = json!(["hello", "again"]);
    }
}

pub fn result(cmd: &mut Command, code: i32) -> Value {
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("{out:?}"));
    assert_eq!(value["version"], 1);
    if value["operation"] != "prepare" || code != 0 {
        assert_eq!(
            value["status"],
            ["PASS", "FAIL", "BLOCKED"][code as usize],
            "{value}"
        );
    }
    value
}
