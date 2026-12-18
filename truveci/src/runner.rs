//! Own sequencing and process effects. Always attempt the final capture.
mod process;
use crate::{
    Cli,
    contract::{self, Check, Contract, digest, fingerprint},
    evidence::{self, Record, Runtime, Store},
    target,
    verdict::{self, Status},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// Runtime argument expansion and environment shared by execution and check.
struct Invocation {
    argv: Vec<String>,
    env: BTreeMap<String, String>,
    cwd: PathBuf,
    program: PathBuf,
}

impl Invocation {
    fn new(check: &Check, dir: &Path) -> Result<Self, String> {
        let argv: Vec<String> = check
            .argv
            .iter()
            .map(|a| contract::expand(a, dir))
            .collect();
        let env: BTreeMap<String, String> = [
            "HOME",
            "PATH",
            "TMPDIR",
            "LANG",
            "LC_ALL",
            "CARGO_HOME",
            "RUSTUP_HOME",
        ]
        .into_iter()
        .chain(check.env.iter().map(String::as_str))
        .filter_map(|k| Some((k.to_owned(), env::var(k).ok()?)))
        .collect();
        let cwd = env::current_dir()
            .map_err(|_| "missing root")?
            .join(&check.cwd);
        let program = resolve_program(&argv[0], &cwd, &env)?;
        Ok(Self {
            argv,
            env,
            cwd,
            program,
        })
    }

    fn runtime(&self) -> Result<Runtime, String> {
        let program = resolve_program(&self.argv[0], &self.cwd, &self.env)?;
        if program != self.program {
            return Err("executable selection changed".into());
        }
        let identity = fingerprint(&program).map_err(|_| "executable unreadable")?;
        Ok(Runtime {
            program: digest(
                serde_json::to_vec(&(program.to_str().ok_or("invalid executable path")?, identity))
                    .unwrap(),
            ),
            environment: digest(serde_json::to_vec(&self.env).unwrap()),
        })
    }
}

/// Resolve relative PATH entries from the child cwd. Preserve the final
/// symlink name for multi-call tools such as rustup.
fn resolve_program(
    name: &str,
    cwd: &Path,
    environment: &BTreeMap<String, String>,
) -> Result<PathBuf, String> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let executable = |path: &PathBuf| {
        let Ok(c_path) = CString::new(path.as_os_str().as_bytes()) else {
            return false;
        };
        // SAFETY: c_path is NUL terminated and lives through this query.
        path.is_file() && unsafe { libc::access(c_path.as_ptr(), libc::X_OK) == 0 }
    };
    if name.contains('/') {
        Some(cwd.join(name)).filter(executable)
    } else {
        env::split_paths(environment.get("PATH").ok_or("PATH unavailable")?)
            .map(|p| cwd.join(p).join(name))
            .find(executable)
    }
    .ok_or_else(|| "command unavailable".into())
}

/// Compare a prior run before carrying any row. A failed or incomplete
/// execution can never donate an observation hiding a source mutation.
fn reuse(record: &Record, prior: &Record) -> Vec<bool> {
    let clean = prior
        .after
        .as_ref()
        .is_some_and(|a| target::compare(&prior.before, a).changes.is_empty())
        && prior.problem.is_none();
    verdict::applicability(prior, &record.before, &record.runtime, &record.binary, true)
        .into_iter()
        .enumerate()
        .map(|(i, reason)| {
            clean
                && reason.is_none()
                && prior.rows.get(i).is_some_and(|obs| {
                    contract::safe_to_copy(&obs.stdout.bytes)
                        && contract::safe_to_copy(&obs.stderr.bytes)
                        && verdict::observed(&record.contract.rows[i].command, obs) == Status::Pass
                })
        })
        .collect()
}

pub(crate) fn run(
    contract: Contract,
    args: &Cli,
    source: &target::ConfigSource,
) -> Result<(u8, Value), String> {
    let lock = std::fs::File::open(".").map_err(|_| "cannot open tree")?;
    lock.try_lock().map_err(|_| "worktree locked")?;
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(args.max_seconds))
        .ok_or("invalid time limit")?;
    process::monitor().map_err(|_| "signal handler unavailable")?;
    let stopped = || process::interrupted() || Instant::now() >= deadline;
    let respond = |(code, mut report): (u8, Value)| {
        if stopped() && code != 1 {
            report["reason"] = "interrupted or out of time".into();
            report["status"] = "BLOCKED".into();
            return (2, report);
        }
        (code, report)
    };
    let config = &source.path;
    let dir = config.parent().ok_or("missing directory")?;
    let scope = args.target.as_deref().unwrap_or("worktree");
    let selection = target::selection(&args.files, &contract, source).map_err(|e| e.to_string())?;
    let before =
        target::capture(&contract, source, scope, &selection, false).map_err(|e| e.to_string())?;
    if !source.unchanged() {
        return Err("configuration changed during capture".into());
    }
    if contract
        .fixed
        .iter()
        .any(|(k, v)| before.inputs.get(k) != Some(v))
    {
        return Err("input drift".into());
    }
    let pin = contract.pin();
    let commands: Vec<_> = contract
        .rows
        .iter()
        .map(|r| Invocation::new(&r.command, dir))
        .collect();
    let runtime: Vec<_> = commands
        .iter()
        .map(|c| c.as_ref().ok()?.runtime().ok())
        .collect();
    let binary = fingerprint(&env::current_exe().map_err(|_| "missing executable")?)
        .map_err(|_| "binary unreadable")?;
    let prior = args
        .evidence
        .as_ref()
        .map(|path| evidence::open(path, &pin))
        .transpose()
        .map_err(|error| error.to_string())?;
    if args.operation == "check" {
        let record = prior.ok_or("missing evidence")?;
        let stale = verdict::applicability(&record, &before, &runtime, &binary, false);
        let (code, mut report) = verdict::assess(&record, &stale, args.evidence.as_ref().unwrap());
        report["current_head"] = serde_json::json!(before.head);
        report["current_target"] = serde_json::json!(before.target);
        return Ok(respond((code, report)));
    }
    let root = env::current_dir().map_err(|_| "missing root")?;
    let mut store = Store::reserve(args.max_evidence).map_err(|_| "private storage unavailable")?;
    let mut record = Record {
        version: 1,
        tool: env!("CARGO_PKG_VERSION").into(),
        binary,
        standalone: args.check.is_some(),
        id: store.id.clone(),
        pin,
        contract,
        before,
        after: None,
        runtime,
        rows: Vec::new(),
        reason: args.reason.clone(),
        problem: None,
    };
    let reusable = prior.as_ref().map(|p| reuse(&record, p));
    for (i, row) in record.contract.rows.iter().enumerate() {
        if stopped() {
            record.problem = Some("interrupted or out of time".into());
            break;
        }
        let (Ok(command), Some(identity)) = (&commands[i], &record.runtime[i]) else {
            record.problem = Some(format!("{}: command unavailable or unreadable", row.id));
            break;
        };
        let carry = prior
            .as_ref()
            .filter(|_| reusable.as_ref().is_some_and(|flags| flags[i]));
        // Recheck controlled inputs, never the entire target, between rows.
        let unchanged = row.command.inputs.iter().all(|key| {
            let observed = target::input(&root, dir, key)
                .and_then(|p| fingerprint(&p))
                .ok();
            observed.as_ref() == record.before.inputs.get(key)
        });
        if !unchanged
            || target::bounded(&root, &row.command.cwd).is_err()
            || (i > 0
                && carry.is_none()
                && !row.command.artifacts.is_empty()
                && target::validate_outputs(&root, &row.command.artifacts, &record.contract)
                    .is_err())
            || command.runtime().as_ref().ok() != Some(identity)
            || !source.unchanged()
        {
            record.problem = Some("command or input changed before launch".into());
            break;
        }
        let row_end = Instant::now()
            .checked_add(Duration::from_secs(row.command.timeout_seconds))
            .unwrap_or(deadline)
            .min(deadline);
        let obs = match carry {
            Some(p) => {
                let mut obs = p.rows[i].clone();
                obs.from = Some(p.id.clone());
                obs
            }
            None => process::launch(command, row, row_end, args.max_output.min(store.remaining)),
        };
        let status = verdict::observed(&row.command, &obs);
        if let Err(e) = store.save(i, &obs) {
            record.problem = Some(e.to_string());
        }
        record.rows.push(obs);
        if status != Status::Pass || record.problem.is_some() {
            break;
        }
    }
    record.after = target::capture(&record.contract, source, scope, &selection, true).ok();
    if record.after.as_ref().is_none_or(|s| s.incomplete) {
        if record
            .after
            .as_ref()
            .is_some_and(|s| target::compare(&record.before, s).changes.is_empty())
        {
            record.after = None;
        }
        record.problem = Some("final capture failed".into());
    } else if record.after.as_ref().is_some_and(|s| s.invalid_links) {
        record.problem = Some("artifact hard link crosses boundary".into());
    } else if stopped() {
        record.problem = Some("interrupted or out of time".into());
    }
    if let Err(e) = store.finish(&record, stopped) {
        record.problem = Some(e.to_string());
    }
    Ok(respond(verdict::assess(
        &record,
        &vec![None; commands.len()],
        &store.path,
    )))
}
