//! Pure interpretation of captured observations.
use crate::contract::Check;
use serde::Serialize;

/// Exit status shared by row and aggregate reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Status {
    Pass,
    Fail,
    Blocked,
}

impl Status {
    pub fn code(self) -> u8 {
        match self {
            Self::Pass => 0,
            Self::Fail => 1,
            Self::Blocked => 2,
        }
    }
}

/// Match bytes before any display formatting or truncation.
fn classify(check: &Check, obs: &Observation) -> Status {
    let line = |s: &String| {
        obs.stdout
            .bytes
            .split(|b| *b == b'\n')
            .any(|l| l == s.as_bytes())
            || obs.masked_lines.contains(&crate::contract::digest(s))
    };
    let code = |n: u8| obs.exit == Some(n.into());
    if check.fail_if.exit.is_some_and(code) || check.fail_if.stdout_line.as_ref().is_some_and(line)
    {
        Status::Fail
    } else if check.expect.exit.is_some_and(code)
        && check.expect.stdout_line.as_ref().is_none_or(line)
    {
        Status::Pass
    } else {
        Status::Blocked
    }
}

use crate::{
    contract::Row,
    evidence::{Observation, Record, Runtime},
    target::{self, Snapshot},
};
use serde_json::{Value, json};
use std::path::Path;

/// Failure takes precedence even if later cleanup or persistence fails.
pub(crate) fn observed(check: &Check, obs: &Observation) -> Status {
    match classify(check, obs) {
        Status::Fail => Status::Fail,
        _ if obs.problem.is_some() => Status::Blocked,
        s => s,
    }
}

/// Changes invalidate the full tree unless a dependency set was agreed.
fn relevant(row: &Row, name: &str) -> bool {
    row.dependencies.is_empty()
        || row.dependencies.iter().any(|p| {
            let mut parts = Path::new(p).components();
            if parts.clone().next() == Some(std::path::Component::CurDir) {
                parts.next();
            }
            Path::new(name).starts_with(parts.as_path())
        })
}

/// Compute applicability once per boundary pair, independent of row count.
pub(crate) fn applicability(
    record: &Record,
    current: &Snapshot,
    runtime: &[Option<Runtime>],
    binary: &str,
    reuse: bool,
) -> Vec<Option<&'static str>> {
    let old = &record.before;
    let files = target::differences(&old.files, &current.files);
    let index = target::differences(&old.index, &current.index);
    let external_stale = reuse
        || !files.is_empty()
        || !index.is_empty()
        || old.head != current.head
        || old.target != current.target
        || old.inputs != current.inputs;
    record
        .contract
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            if record.binary != binary || record.tool != env!("CARGO_PKG_VERSION") {
                Some("tool changed")
            } else if old.base != current.base
                || old.target.split(':').next() != current.target.split(':').next()
            {
                Some("target changed")
            } else if old.config != current.config {
                Some("configuration changed")
            } else if runtime.get(i).is_none_or(Option::is_none)
                || runtime.get(i) != record.runtime.get(i)
            {
                Some("command or environment changed")
            } else if row
                .command
                .inputs
                .iter()
                .any(|p| old.inputs.get(p) != current.inputs.get(p))
            {
                Some("verification input changed")
            } else if row.history && (old.head != current.head || !index.is_empty()) {
                Some("history or index changed")
            } else if files.iter().any(|p| relevant(row, p))
                || (old.head == current.head && index.iter().any(|p| relevant(row, p)))
            {
                Some("source or index changed")
            } else if row.external_state && external_stale {
                Some("external state requires fresh execution")
            } else {
                None
            }
        })
        .collect()
}

/// Derive the report from the observations, ignoring any previous verdict.
pub(crate) fn assess(record: &Record, stale: &[Option<&str>], path: &Path) -> (u8, Value) {
    let delta = record
        .after
        .as_ref()
        .map(|s| target::compare(&record.before, s))
        .unwrap_or_default();
    let mut status = if !delta.changes.is_empty() {
        Status::Fail
    } else if record.problem.is_some() || record.after.is_none() || record.rows.is_empty() {
        Status::Blocked
    } else {
        Status::Pass
    };
    let mut rows = Vec::new();
    for (i, row) in record.contract.rows.iter().enumerate() {
        let Some(obs) = record.rows.get(i) else {
            if status == Status::Pass {
                status = Status::Blocked;
            }
            rows.push(json!({"id":row.id,"status":"SKIPPED","reason":"execution stopped"}));
            continue;
        };
        let result = if stale[i].is_some() {
            Status::Blocked
        } else {
            observed(&row.command, obs)
        };
        if result == Status::Fail || status == Status::Pass {
            status = result;
        }
        let reason = stale[i]
            .or(obs.problem.as_deref())
            .or_else(|| match result {
                Status::Blocked if obs.exit == row.command.expect.exit.map(i32::from) => {
                    Some("missing exact stdout line")
                }
                Status::Blocked => Some("unexpected exit or signal"),
                Status::Fail => Some("explicit violation"),
                Status::Pass => None,
            });
        rows.push(json!({"id":row.id,"status":result,"reason":reason,
            "exit":obs.exit,"signal":obs.signal,"elapsed_ms":obs.elapsed_ms,"from":obs.from,
            "stdout":obs.stdout,"stderr":obs.stderr,"expect":row.command.expect,"fail_if":row.command.fail_if}));
    }
    (
        status.code(),
        json!({"status":status,"conditions":record.contract.matrix.conditions,"rows":rows,"inputs":record.before.inputs,"pin":record.pin,
        "evidence":path,"run_id":record.id,"target":record.before.target,"selected_files":record.before.selected_files,"head":record.before.head,
        "changes":delta.changes,"artifacts":delta.artifacts,"reason":record.problem,"reuse_reason":record.reason}),
    )
}
