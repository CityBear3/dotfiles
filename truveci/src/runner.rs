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
}

impl Invocation {
    fn new(check: &Check, dir: &Path) -> Self {
        let argv = check
            .argv
            .iter()
            .map(|a| contract::expand(a, dir))
            .collect();
        let env = [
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
        Self {
            argv,
            env,
            cwd: PathBuf::from(&check.cwd),
        }
    }

    fn runtime(&self) -> Runtime {
        let name = &self.argv[0];
        let program = if name.contains('/') {
            Some(self.cwd.join(name))
        } else {
            env::split_paths(&env::var_os("PATH").unwrap_or_default())
                .map(|p| self.cwd.join(p).join(name))
                .find(|p| p.is_file())
        };
        Runtime {
            program: program
                .and_then(|p| fingerprint(&p).ok())
                .unwrap_or_default(),
            environment: digest(serde_json::to_vec(&self.env).unwrap()),
        }
    }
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
                    verdict::observed(&record.contract.rows[i].command, obs) == Status::Pass
                })
        })
        .collect()
}

pub(crate) fn run(contract: Contract, args: &Cli) -> Result<(u8, Value), String> {
    let lock = std::fs::File::open(".").map_err(|_| "cannot open tree")?;
    lock.try_lock().map_err(|_| "worktree locked")?;
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(args.max_seconds))
        .ok_or("invalid time limit")?;
    process::monitor().map_err(|_| "signal handler unavailable")?;
    let config = args.config.canonicalize().map_err(|_| "missing config")?;
    let dir = config.parent().ok_or("missing directory")?;
    let scope = args.target.as_deref().unwrap_or("worktree");
    let before = target::capture(&contract, &config, scope, false).map_err(|e| e.to_string())?;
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
    let runtime: Vec<_> = commands.iter().map(Invocation::runtime).collect();
    let binary = fingerprint(&env::current_exe().map_err(|_| "missing executable")?)
        .map_err(|_| "binary unreadable")?;
    let prior = args
        .evidence
        .as_ref()
        .map(|path| evidence::open(path, &pin))
        .transpose()
        .map_err(|_| "missing, incomplete or incompatible evidence")?;
    if args.operation == "check" {
        let record = prior.ok_or("missing evidence")?;
        let stale = verdict::applicability(&record, &before, &runtime, &binary, false);
        let (code, mut report) = verdict::assess(&record, &stale, args.evidence.as_ref().unwrap());
        report["current_head"] = serde_json::json!(before.head);
        report["current_target"] = serde_json::json!(before.target);
        return Ok((code, report));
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
        if process::interrupted() || Instant::now() >= deadline {
            record.problem = Some("interrupted or out of time".into());
            break;
        }
        // Recheck controlled inputs, never the entire target, between rows.
        let unchanged = row.command.inputs.iter().all(|key| {
            let observed = target::input(&root, dir, key)
                .and_then(|p| fingerprint(&p))
                .ok();
            observed.as_ref() == record.before.inputs.get(key)
        });
        if !unchanged
            || target::bounded(&root, &row.command.cwd).is_err()
            || commands[i].runtime() != record.runtime[i]
            || fingerprint(&config).ok().as_ref() != Some(&record.before.config)
        {
            record.problem = Some("command or input changed before launch".into());
            break;
        }
        let row_end = Instant::now()
            .checked_add(Duration::from_secs(row.command.timeout_seconds))
            .unwrap_or(deadline)
            .min(deadline);
        let obs = match (&prior, &reusable) {
            (Some(p), Some(flags)) if flags[i] => {
                let mut obs = p.rows[i].clone();
                obs.from = Some(p.id.clone());
                obs
            }
            _ => process::launch(
                &commands[i],
                &row.id,
                row_end,
                args.max_output.min(store.remaining),
            ),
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
    record.after = target::capture(&record.contract, &config, scope, true).ok();
    if record.after.is_none() {
        record.problem = Some("final capture failed".into());
    } else {
        if process::interrupted() {
            record.problem = Some("interrupted".into());
        }
        if let Err(e) = store.finish(&record) {
            record.problem = Some(e.to_string());
        }
    }
    Ok(verdict::assess(
        &record,
        &vec![None; commands.len()],
        &store.path,
    ))
}
