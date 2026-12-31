#[cfg(target_os = "macos")]
mod model;
mod selection;
#[cfg(target_os = "macos")]
mod store;

#[cfg(target_os = "macos")]
pub(crate) use model::{Backup, BackupRequest, EnsureBackup};
#[cfg(target_os = "macos")]
pub(crate) use selection::BackupRoots;
pub(crate) use selection::latest_roots;
#[cfg(target_os = "macos")]
pub(crate) use store::BackupStore;

#[cfg(all(test, target_os = "macos"))]
#[path = "backup/backup_tests.rs"]
mod tests;
