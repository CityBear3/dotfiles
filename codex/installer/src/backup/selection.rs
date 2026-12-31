//! Read the selected backup destinations during planning on every supported dry-run platform.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::InstallerError;
use crate::path::{Locator, RootId, normalize_directory};

pub(crate) const BACKUP_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct BackupRoots {
    pub(crate) codex_home: PathBuf,
    pub(crate) skills_home: PathBuf,
    pub(crate) state_dir: PathBuf,
}

impl BackupRoots {
    pub(crate) fn resolve(&self, locator: &Locator) -> PathBuf {
        let root = match locator.root {
            RootId::CodexHome => &self.codex_home,
            RootId::SkillsHome => &self.skills_home,
            RootId::StateDir => &self.state_dir,
        };
        root.join(&locator.relative)
    }
}

pub(super) const JOURNAL_NAME: &str = "journal-v1.json";
pub(super) const LATEST_NAME: &str = "latest";
pub(super) const LATEST_TEMP_NAME: &str = "latest.tmp";
pub(super) const PUBLICATION_TEMP_NAME: &str = ".publication.tmp";

#[derive(Deserialize)]
struct BackupJournalHeader {
    version: u32,
    backup_id: String,
    roots: BackupRoots,
}

pub(super) fn latest_backup_id(backups: &Path) -> Result<Option<String>, InstallerError> {
    match entry_type(backups)? {
        None => return Ok(None),
        Some(kind) if kind.is_dir() => {}
        Some(_) => {
            return Err(invalid_backup(format!(
                "backups path is not an ordinary directory: {}",
                backups.display()
            )));
        }
    }
    let marker = backups.join(LATEST_NAME);
    match entry_type(&marker)? {
        None => Ok(None),
        Some(kind) if kind.is_file() => {
            let bytes = fs::read(&marker)
                .map_err(|error| filesystem_error("read latest marker", &marker, error))?;
            Ok(Some(parse_latest_marker(&bytes)?.to_owned()))
        }
        Some(_) => Err(invalid_backup("latest marker is not an ordinary file")),
    }
}

pub(crate) fn latest_roots(state_dir: &Path) -> Result<Option<BackupRoots>, InstallerError> {
    let backups = state_dir.join("backups");
    let Some(backup_id) = latest_backup_id(&backups)? else {
        return Ok(None);
    };
    let directory = backups.join(&backup_id);
    if !entry_type(&directory)?.is_some_and(|kind| kind.is_dir()) {
        return Err(invalid_backup(format!(
            "selected backup is not an ordinary directory: {}",
            directory.display()
        )));
    }
    let journal_path = directory.join(JOURNAL_NAME);
    let journal_bytes = read_journal(&journal_path)?;
    let header: BackupJournalHeader = serde_json::from_slice(&journal_bytes)
        .map_err(|error| invalid_backup(format!("invalid backup journal: {error}")))?;
    if header.version != BACKUP_VERSION {
        return Err(invalid_backup(format!(
            "unsupported backup journal version: {}",
            header.version
        )));
    }
    validate_backup_id(&header.backup_id).map_err(|_| invalid_backup("unsafe backup ID"))?;
    if header.backup_id != backup_id {
        return Err(invalid_backup(
            "backup journal ID does not match its directory",
        ));
    }
    validate_roots(state_dir, &header.roots)?;
    Ok(Some(header.roots))
}

pub(super) fn read_journal(path: &Path) -> Result<Vec<u8>, InstallerError> {
    if !entry_type(path)?.is_some_and(|kind| kind.is_file()) {
        return Err(invalid_backup("backup journal is not an ordinary file"));
    }
    fs::read(path).map_err(|error| filesystem_error("read backup file", path, error))
}

fn entry_type(path: &Path) -> Result<Option<fs::FileType>, InstallerError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata.file_type())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(filesystem_error("inspect backup entry", path, error)),
    }
}

pub(super) fn validate_roots(state_dir: &Path, roots: &BackupRoots) -> Result<(), InstallerError> {
    if roots.state_dir != state_dir {
        return Err(invalid_backup(
            "backup state root does not match backup store",
        ));
    }
    for root in [&roots.codex_home, &roots.skills_home, &roots.state_dir] {
        if !root.is_absolute() || root.to_str().is_none() {
            return Err(invalid_backup("backup roots must be absolute UTF-8 paths"));
        }
    }
    validate_normalized_root(&roots.codex_home, "codex home", true)?;
    validate_normalized_root(&roots.skills_home, "skills home", false)?;
    validate_normalized_root(&roots.state_dir, "state", true)?;
    for (first, second) in [
        (&roots.codex_home, &roots.skills_home),
        (&roots.codex_home, &roots.state_dir),
        (&roots.skills_home, &roots.state_dir),
    ] {
        if first.starts_with(second) || second.starts_with(first) {
            return Err(invalid_backup("backup roots must not overlap"));
        }
    }
    Ok(())
}

fn validate_normalized_root(
    root: &Path,
    label: &str,
    must_exist: bool,
) -> Result<(), InstallerError> {
    let normalized = normalize_directory(root, must_exist)
        .map_err(|_| invalid_backup(format!("backup {label} root is not normalized and safe")))?;
    if normalized.as_os_str() != root.as_os_str() {
        return Err(invalid_backup(format!(
            "backup {label} root is not normalized and safe"
        )));
    }
    Ok(())
}

fn parse_latest_marker(bytes: &[u8]) -> Result<&str, InstallerError> {
    let text =
        std::str::from_utf8(bytes).map_err(|_| invalid_backup("latest marker is not UTF-8"))?;
    let backup_id = text
        .strip_suffix('\n')
        .filter(|id| !id.contains(['\n', '\r']))
        .ok_or_else(|| invalid_backup("latest marker must contain one backup ID and newline"))?;
    validate_backup_id(backup_id)
        .map_err(|_| invalid_backup("unsafe backup ID in latest marker"))?;
    Ok(backup_id)
}

pub(super) fn validate_backup_id(backup_id: &str) -> Result<(), ()> {
    if backup_id.is_empty()
        || matches!(
            backup_id,
            "." | ".." | LATEST_NAME | LATEST_TEMP_NAME | PUBLICATION_TEMP_NAME
        )
        || !backup_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(());
    }
    Ok(())
}

pub(super) fn invalid_backup(message: impl Into<String>) -> InstallerError {
    InstallerError::InvalidBackup {
        message: message.into(),
    }
}

pub(super) fn filesystem_error(operation: &str, path: &Path, error: io::Error) -> InstallerError {
    InstallerError::Filesystem {
        message: format!("{operation} {}: {error}", path.display()),
    }
}
