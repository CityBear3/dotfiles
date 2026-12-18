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
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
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
}

impl Stream {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self {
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
    pub runtime: Vec<Runtime>,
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
    if !supplied.is_absolute()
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
    Ok(supplied)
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

    fn write(&mut self, name: &str, bytes: &[u8]) -> io::Result<()> {
        self.remaining = self
            .remaining
            .checked_sub(bytes.len())
            .ok_or_else(|| io::Error::other("evidence capacity exceeded"))?;
        if self.path != root(false)?.join(&self.id) {
            return Err(invalid());
        }
        private(&self.path, true)?;
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(self.path.join(name))?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    pub fn save(&mut self, index: usize, obs: &Observation) -> io::Result<()> {
        self.write(&format!("{index}.stdout"), &obs.stdout.bytes)?;
        self.write(&format!("{index}.stderr"), &obs.stderr.bytes)
    }

    pub fn finish(&mut self, record: &Record) -> io::Result<()> {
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
        self.write("complete", digest(&data).as_bytes())
    }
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
    let mut current = &record;
    let mut ancestors = Vec::new();
    let mut seen = std::collections::BTreeSet::from([record.id.clone()]);
    while let Some(id) = current.rows.iter().find_map(|r| r.from.clone()) {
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
        ancestors.push(parent);
        current = ancestors.last().unwrap();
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
        || record.after.is_none()
        || record.runtime.len() != record.contract.rows.len()
        || record.rows.len() > record.contract.rows.len()
    {
        return Err(invalid());
    }
    for (i, row) in record.rows.iter_mut().enumerate() {
        if row.id != record.contract.rows[i].id {
            return Err(invalid());
        }
        for (stream, suffix) in [(&mut row.stdout, "stdout"), (&mut row.stderr, "stderr")] {
            let bytes = read(&path.join(format!("{i}.{suffix}")))?;
            if stream.length != bytes.len() || stream.sha256 != digest(&bytes) {
                return Err(invalid());
            }
            stream.bytes = bytes;
        }
    }
    Ok(record)
}
