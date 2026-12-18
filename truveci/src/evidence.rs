//! Append-only, user-private run directories. The final seal covers the
//! observations and both snapshots. Raw streams are bound by length and digest.
use crate::{
    contract::{Contract, digest},
    target::Snapshot,
};
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

/// Raw log contents are loaded only after verification.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Stream {
    pub length: usize,
    pub sha256: String,
    #[serde(skip)]
    pub bytes: Vec<u8>,
    #[serde(skip)]
    pub eof: bool,
}

impl Stream {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
            eof: false,
            length: bytes.len(),
            sha256: digest(&bytes),
            bytes,
        }
    }
}

/// A process attempt, independent of the final judgment.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Observation {
    pub id: String,
    pub exit: Option<i32>,
    pub signal: Option<i32>,
    pub elapsed_ms: u64,
    pub stdout: Stream,
    pub stderr: Stream,
    pub problem: Option<String>,
    pub from: Option<String>,
    /// Original line identities only when redaction obscures an agreed line.
    pub masked_lines: Vec<String>,
}

/// Tool identity and the digest of the effective child environment.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Runtime {
    pub program: String,
    pub environment: String,
}

/// Only executed observations form the prefix. The final report derives
/// skipped rows from the remaining ordered contract.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Record {
    pub version: u32,
    pub tool: String,
    pub binary: String,
    pub standalone: bool,
    pub id: String,
    pub pin: String,
    pub contract: Contract,
    pub before: Snapshot,
    pub after: Option<Snapshot>,
    pub runtime: Vec<Option<Runtime>>,
    pub rows: Vec<Observation>,
    pub reason: Option<String>,
    pub problem: Option<String>,
}

/// A run whose directory was atomically reserved by this invocation.
pub(crate) struct Store {
    pub path: PathBuf,
    pub remaining: usize,
    pub id: String,
}

fn invalid() -> io::Error {
    io::Error::other("invalid or incomplete evidence")
}

fn private(path: &Path, directory: bool) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    // SAFETY: geteuid has no preconditions.
    if meta.uid() != unsafe { libc::geteuid() }
        || meta.mode() & 0o077 != 0
        || (if directory {
            !meta.is_dir()
        } else {
            !meta.is_file() || meta.nlink() != 1
        })
    {
        return Err(invalid());
    }
    Ok(())
}

fn root(create: bool) -> io::Result<PathBuf> {
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    let supplied = match env::var_os("TRUVECI_STATE") {
        Some(path) => PathBuf::from(path),
        None => env::temp_dir()
            .canonicalize()?
            .join(format!("truveci-{uid}")),
    };
    // Inspect the final component itself even for "alias/" and "alias/.".
    let supplied: PathBuf = supplied.components().collect();
    if supplied.to_str().is_none()
        || !supplied.is_absolute()
        || supplied.parent().ok_or_else(invalid)?.canonicalize()? != supplied.parent().unwrap()
        || supplied.starts_with(env::current_dir()?)
    {
        return Err(invalid());
    }
    if create && !supplied.try_exists()? {
        match fs::DirBuilder::new().mode(0o700).create(&supplied) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (),
            other => other?,
        }
    }
    private(&supplied, true)?;
    let physical = supplied.canonicalize()?;
    if supplied != physical || physical.starts_with(env::current_dir()?) {
        return Err(invalid());
    }
    Ok(physical)
}

impl Store {
    pub fn reserve(remaining: usize) -> io::Result<Self> {
        let id = format!(
            "{}-{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| invalid())?
                .as_nanos(),
            std::process::id()
        );
        let path = root(true)?.join(&id);
        fs::DirBuilder::new().mode(0o700).create(&path)?;
        Ok(Self {
            path,
            id,
            remaining,
        })
    }

    fn reserve_bytes(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.remaining = self
            .remaining
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other("evidence capacity exceeded"))?;
        if self.path != root(false)?.join(&self.id) {
            return Err(invalid());
        }
        private(&self.path, true)
    }

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.reserve_bytes(bytes)?;
        write_file(&self.path.join(name), bytes, fs::File::sync_all)
    }

    pub fn save(&mut self, index: usize, obs: &Observation) -> io::Result<()> {
        self.write(&format!("{index}.stdout"), &obs.stdout.bytes)?;
        self.write(&format!("{index}.stderr"), &obs.stderr.bytes)
    }

    pub fn finish(&mut self, record: &Record, stopped: impl Fn() -> bool) -> io::Result<()> {
        for (i, row) in record.rows.iter().enumerate() {
            for (stream, suffix) in [(&row.stdout, "stdout"), (&row.stderr, "stderr")] {
                if read(&self.path.join(format!("{i}.{suffix}")))? != stream.bytes {
                    return Err(invalid());
                }
            }
        }
        let data = serde_json::to_vec(record)?;
        if crate::contract::contains_secret(&serde_json::from_slice(&data)?) {
            return Err(invalid());
        }
        self.write("record.json", &data)?;
        if record
            .after
            .as_ref()
            .is_none_or(|s| s.invalid_links || s.incomplete)
        {
            return Ok(());
        }
        let seal = digest(&data);
        self.reserve_bytes(seal.as_bytes())?;
        write_file(&self.path.join("complete"), seal.as_bytes(), |file| {
            file.sync_all()?;
            if stopped() {
                return Err(io::Error::other("interrupted before completion"));
            }
            Ok(())
        })
    }
}

fn write_file(
    path: &Path,
    bytes: &[u8],
    sync: impl FnOnce(&fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let mut pending = tempfile::NamedTempFile::new_in(path.parent().ok_or_else(invalid)?)?;
    pending.write_all(bytes)?;
    sync(pending.as_file())?;
    pending.persist_noclobber(path).map_err(|e| e.error)?;
    Ok(())
}

fn read(path: &Path) -> io::Result<Vec<u8>> {
    private(path, false)?;
    fs::read(path)
}

/// Follow the provenance of reused rows. Each source is loaded once per run.
pub(crate) fn open(path: &Path, pin: &str) -> io::Result<Record> {
    let base = root(false)?;
    if path.parent() != Some(&base) {
        return Err(invalid());
    }
    let record = load(path, pin)?;
    let mut ancestor = None;
    let mut seen = std::collections::BTreeSet::from([record.id.clone()]);
    loop {
        let current = ancestor.as_ref().unwrap_or(&record);
        let Some(id) = current.rows.iter().find_map(|r| r.from.clone()) else {
            break;
        };
        if !seen.insert(id.clone())
            || Path::new(&id).file_name() != Some(id.as_ref())
            || current.reason.as_ref().is_none_or(|s| s.trim().is_empty())
        {
            return Err(invalid());
        }
        let parent = load(&base.join(&id), pin)?;
        for (i, row) in current.rows.iter().enumerate() {
            if let Some(from) = &row.from {
                let source = parent.rows.get(i).ok_or_else(invalid)?;
                let mut copy = source.clone();
                copy.from = Some(id.clone());
                if from != &id || serde_json::to_vec(&copy)? != serde_json::to_vec(row)? {
                    return Err(invalid());
                }
            }
        }
        ancestor = Some(parent);
    }
    Ok(record)
}

fn load(path: &Path, pin: &str) -> io::Result<Record> {
    private(path, true)?;
    let data = read(&path.join("record.json"))?;
    if read(&path.join("complete"))? != digest(&data).as_bytes() {
        return Err(invalid());
    }
    let mut record: Record = serde_json::from_slice(&data)?;
    if record.version != 1
        || record.standalone
        || record.pin != pin
        || record.contract.pin() != pin
        || path.file_name() != Some(record.id.as_ref())
        || record
            .after
            .as_ref()
            .is_none_or(|s| s.invalid_links || s.incomplete)
        || record.runtime.len() != record.contract.rows.len()
        || record.rows.len() > record.contract.rows.len()
    {
        return Err(invalid());
    }
    for (i, row) in record.rows.iter_mut().enumerate() {
        if record.runtime[i].is_none() || row.id != record.contract.rows[i].id {
            return Err(invalid());
        }
        for (stream, suffix) in [(&mut row.stdout, "stdout"), (&mut row.stderr, "stderr")] {
            let diagnostic =
                |cause: &str| io::Error::other(format!("{}: {suffix} {cause}", row.id));
            let bytes = read(&path.join(format!("{i}.{suffix}"))).map_err(|e| {
                diagnostic(if e.kind() == io::ErrorKind::NotFound {
                    "missing"
                } else {
                    "unavailable"
                })
            })?;
            if stream.length != bytes.len() || stream.sha256 != digest(&bytes) {
                return Err(diagnostic("mismatch"));
            }
            stream.bytes = bytes;
        }
    }
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_sync_never_exposes_a_completion_marker() {
        let dir = tempfile::tempdir().unwrap();
        let marker = dir.path().join("complete");

        let result = write_file(&marker, b"digest", |_| Err(io::Error::other("sync failed")));

        assert!(result.is_err());
        assert!(!marker.exists());
    }
}
