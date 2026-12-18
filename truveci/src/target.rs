//! Observe the actual filesystem and Git index. A capture belongs to an
//! execution boundary, never to an individual row.
use crate::contract::{Contract, digest, fingerprint};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Component, Path, PathBuf},
    process::Command,
};

type Files = BTreeMap<String, String>;

/// Content identity plus the Git identities that can vary on commit.
#[derive(Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub target: String,
    pub selected_files: BTreeSet<String>,
    pub base: Option<String>,
    pub head: String,
    pub index: Files,
    pub files: Files,
    pub inputs: Files,
    pub config: String,
    pub artifacts: Files,
}

/// Report exactly which paths changed, separating permitted outputs.
#[derive(Serialize, Default)]
pub(crate) struct Delta {
    pub changes: Vec<String>,
    pub artifacts: Vec<String>,
}

fn invalid(message: &'static str) -> io::Error {
    io::Error::other(message)
}

fn text(path: &Path) -> io::Result<&str> {
    path.to_str().ok_or_else(|| invalid("non UTF-8 path"))
}

fn git(root: &Path, args: &[&str]) -> io::Result<String> {
    let out = Command::new("git")
        .current_dir(root)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .args([
            "--no-optional-locks",
            "-c",
            "core.fsmonitor=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .output()?;
    if !out.status.success() {
        return Err(invalid("Git state unavailable"));
    }
    String::from_utf8(out.stdout).map_err(|_| invalid("invalid Git output"))
}

/// Keep every component beneath the selected root, including missing outputs.
pub(crate) fn bounded(root: &Path, name: &str) -> io::Result<PathBuf> {
    let mut path = root.to_owned();
    if name.is_empty() {
        return Err(invalid("empty path"));
    }
    for c in Path::new(name).components() {
        match c {
            Component::CurDir => continue,
            Component::Normal(s) if !s.eq_ignore_ascii_case(".git") => path.push(s),
            _ => return Err(invalid("path outside target")),
        }
        match path.symlink_metadata() {
            Ok(m) if m.is_symlink() => return Err(invalid("link in controlled path")),
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => (),
        }
    }
    Ok(path)
}

pub(crate) fn input(root: &Path, dir: &Path, name: &str) -> io::Result<PathBuf> {
    match name.strip_prefix("${config_dir}/") {
        Some(s) => bounded(dir, s),
        None => bounded(root, name),
    }
}

/// Require the Git root, and never allow the artifact exception to hide a
/// tracked file, configuration, verification input or dependency.
pub(crate) fn boundaries(contract: &Contract, config: &Path) -> io::Result<Vec<PathBuf>> {
    let root = std::env::current_dir()?;
    let dir = config.parent().ok_or_else(|| invalid("config directory"))?;
    let mut protected = vec![config.to_owned()];
    let mut artifacts = Vec::new();
    let mut verified = BTreeSet::new();
    for row in &contract.rows {
        let cwd = bounded(&root, &row.command.cwd)?;
        if !cwd.is_dir() {
            return Err(invalid("working directory missing"));
        }
        for name in &row.command.inputs {
            protected.push(input(&root, dir, name)?);
        }
        for name in &row.dependencies {
            protected.push(bounded(&root, name)?);
        }
        for name in &row.command.artifacts {
            let path = bounded(&root, name)?;
            if path == root || !root.join(".git").exists() {
                return Err(invalid("artifact requires Git ignore"));
            }
            let rel = text(path.strip_prefix(&root).unwrap())?;
            let query = if name.ends_with('/') {
                format!("{rel}/")
            } else {
                rel.to_owned()
            };
            if !verified.insert(query.clone()) {
                continue;
            }
            git(&root, &["check-ignore", "--", &query])?;
            if !git(&root, &["--literal-pathspecs", "ls-files", "-z", "--", rel])?.is_empty() {
                return Err(invalid("tracked artifact"));
            }
            if !artifacts.contains(&path) {
                artifacts.push(path);
            }
        }
    }
    for a in &artifacts {
        if protected
            .iter()
            .any(|p| p.starts_with(a) || a.starts_with(p))
        {
            return Err(invalid("artifact overlaps input"));
        }
    }
    Ok(artifacts)
}

fn read_index(root: &Path, paths: &BTreeSet<String>) -> io::Result<Files> {
    let list = |mode: &str| {
        let mut args = vec!["--literal-pathspecs", "ls-files", mode, "-z", "--"];
        args.extend(paths.iter().map(String::as_str));
        git(root, &args)
    };
    let mut index = Files::new();
    for item in list("--stage")?.split_terminator('\0') {
        let (entry, path) = item
            .split_once('\t')
            .ok_or_else(|| invalid("invalid index"))?;
        if !entry.ends_with(" 0") {
            return Err(invalid("unmerged index"));
        }
        index.insert(path.to_owned(), entry.to_owned());
    }
    for flag in list("-v")?.split_terminator('\0') {
        if !flag.starts_with("H ") {
            return Err(invalid("hidden or ambiguous index entry"));
        }
    }
    Ok(index)
}

/// Assemble immutable range context separately from the mutable worktree.
fn context(root: &Path, target: &str, head: &str) -> io::Result<Option<String>> {
    if target == "worktree" {
        return Ok(None);
    }
    let parts: Vec<_> = target.split(':').collect();
    let [kind, inputs, tip] = parts.as_slice() else {
        return Err(invalid("invalid target"));
    };
    if *tip != head
        || !git(
            root,
            &[
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--ignore-submodules=none",
            ],
        )?
        .is_empty()
    {
        return Err(invalid("target does not match clean checkout"));
    }
    let ids: Vec<_> = inputs.split(',').collect();
    if ids
        .iter()
        .any(|s| !matches!(s.len(), 40 | 64) || !s.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(invalid("full commit IDs required"));
    }
    match *kind {
        "range" if ids.len() == 1 => Ok(Some(format!(
            "{inputs}:{}",
            git(root, &["merge-base", inputs, head])?.trim()
        ))),
        "integration" => {
            let mut seen = BTreeSet::new();
            for id in ids {
                if !seen.insert(id) {
                    return Err(invalid("duplicate integration input"));
                }
                git(root, &["merge-base", "--is-ancestor", id, head])?;
            }
            Ok(Some(format!(
                "{inputs}:{}",
                git(root, &["rev-parse", "HEAD^{tree}"])?.trim()
            )))
        }
        _ => Err(invalid("unsupported target")),
    }
}

/// Count hard links inside the output set so Cargo can share artifacts
/// without allowing an alias into a source tree or external file.
type Links = BTreeMap<(u64, u64), (u64, u64)>;

fn walk(
    root: &Path,
    dir: &Path,
    allowed: &[PathBuf],
    snapshot: &mut Snapshot,
    links: &mut Links,
) -> io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        if item.file_name() == ".git" {
            continue;
        }
        let name = text(path.strip_prefix(root).unwrap())?.to_owned();
        let metadata = path.symlink_metadata()?;
        let generated = allowed.iter().any(|a| path.starts_with(a));
        if metadata.is_symlink() {
            let dest = path.canonicalize()?;
            if !dest.starts_with(root) || generated || allowed.iter().any(|a| dest.starts_with(a)) {
                return Err(invalid("link crosses boundary"));
            }
            snapshot
                .files
                .insert(name, format!("link:{}", text(&path.read_link()?)?));
        } else if metadata.is_dir() {
            if path.join(".git").try_exists()? {
                if generated
                    || !snapshot
                        .index
                        .get(&name)
                        .is_some_and(|e| e.starts_with("160000 "))
                {
                    return Err(invalid("unidentified nested repository"));
                }
                snapshot.files.insert(
                    name,
                    format!(
                        "submodule:{}:{}",
                        git(&path, &["rev-parse", "HEAD"])?.trim(),
                        digest(git(&path, &["ls-files", "--stage", "-z"])?)
                    ),
                );
            }
            walk(root, &path, allowed, snapshot, links)?;
        } else if !metadata.is_file() {
            return Err(invalid("non-regular input"));
        } else if generated {
            if metadata.nlink() > 1 {
                links
                    .entry((metadata.dev(), metadata.ino()))
                    .or_insert((metadata.nlink(), 0))
                    .1 += 1;
            }
            snapshot.artifacts.insert(
                name,
                format!(
                    "{}:{}:{}",
                    metadata.len(),
                    metadata.mtime(),
                    metadata.mtime_nsec()
                ),
            );
        } else {
            snapshot.files.insert(name, fingerprint(&path)?);
        }
    }
    Ok(())
}

/// Explicit paths narrow the source comparison, never command permissions.
pub(crate) fn selection(files: &[String]) -> io::Result<BTreeSet<String>> {
    let root = std::env::current_dir()?;
    let mut selected = BTreeSet::new();
    for file in files {
        let path = bounded(&root, file)?;
        if path == root || file.ends_with('/') || file.ends_with("/.") {
            return Err(invalid("expected a relative file"));
        }
        for parent in path.ancestors().skip(1).take_while(|p| *p != root) {
            if parent.join(".git").try_exists()? {
                return Err(invalid("file belongs to a nested repository"));
            }
        }
        let relative = path
            .strip_prefix(&root)
            .map_err(|_| invalid("outside target"))?;
        selected.insert(text(relative)?.to_owned());
    }
    Ok(selected)
}

/// Inspect components from the root, stopping at a missing entry or
/// replacement. Never traverse a new symlink to fingerprint its destination.
fn selected_file_replaced(root: &Path, name: &str) -> io::Result<bool> {
    let mut path = root.to_owned();
    let selected = root.join(name);
    for component in Path::new(name).components() {
        path.push(component);
        match path.symlink_metadata() {
            Ok(m) if path == selected => return Ok(!m.is_file()),
            Ok(m) if !m.is_dir() => return Ok(true),
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(true),
            Err(e) => return Err(e),
        }
    }
    Ok(false)
}

/// On final capture preserve a changed HEAD or dirty range as an observable
/// violation instead of rejecting the target before computing the delta.
pub(crate) fn capture(
    contract: &Contract,
    config: &Path,
    target: &str,
    files: &BTreeSet<String>,
    final_pass: bool,
) -> io::Result<Snapshot> {
    let root = std::env::current_dir()?;
    let git_root = root.join(".git").try_exists()?;
    if git_root {
        let top = git(&root, &["rev-parse", "--show-toplevel"])?;
        if Path::new(top.strip_suffix('\n').unwrap_or(&top)) != root {
            return Err(invalid("not at Git root"));
        }
    } else {
        for parent in root.ancestors().skip(1) {
            if parent.join(".git").try_exists()? {
                return Err(invalid("not at Git root"));
            }
        }
    }
    let mut index_paths = files.clone();
    if !files.is_empty() {
        let dir = config.parent().ok_or_else(|| invalid("config directory"))?;
        for path in std::iter::once(Ok(config.to_owned()))
            .chain(contract.inputs().map(|name| input(&root, dir, name)))
        {
            if let Ok(relative) = path?.strip_prefix(&root) {
                index_paths.insert(text(relative)?.to_owned());
            }
        }
    }
    let (head, index) = if git_root {
        (
            git(&root, &["rev-parse", "HEAD"])?.trim().to_owned(),
            read_index(&root, &index_paths)?,
        )
    } else {
        if target != "worktree" {
            return Err(invalid("Git target unavailable"));
        }
        ("files".into(), Files::new())
    };
    let base = if final_pass {
        None
    } else {
        context(&root, target, &head)?
    };
    // A new tracked output invalidates the exemption, but its index entry
    // still has to appear in the final delta.
    let allowed = match boundaries(contract, config) {
        Ok(paths) => paths,
        Err(_) if final_pass && files.is_empty() => Vec::new(),
        Err(e) => return Err(e),
    };
    let mut snapshot = Snapshot {
        head,
        index,
        base,
        target: if files.is_empty() {
            target.into()
        } else {
            "files".into()
        },
        selected_files: files.clone(),
        files: Files::new(),
        inputs: Files::new(),
        config: match fingerprint(config) {
            Ok(value) => value,
            Err(_) if final_pass && !config.try_exists()? => "missing".to_owned(),
            Err(e) => return Err(e),
        },
        artifacts: Files::new(),
    };
    let mut links = Links::new();
    if files.is_empty() {
        walk(&root, &root, &allowed, &mut snapshot, &mut links)?;
    } else {
        for name in &snapshot.selected_files {
            let path = root.join(name);
            if allowed.iter().any(|output| path.starts_with(output)) {
                return Err(invalid("selected file overlaps artifact"));
            }
            if final_pass && selected_file_replaced(&root, name)? {
                continue;
            }
            match fingerprint(&path) {
                Ok(value) => {
                    snapshot.files.insert(name.clone(), value);
                }
                Err(_) if final_pass && !path.try_exists()? => (),
                Err(e) => return Err(e),
            }
        }
        // Keep output alias checks even when the rest of the tree is omitted.
        for path in &allowed {
            if !path.try_exists()? || allowed.iter().any(|a| path != a && path.starts_with(a)) {
                continue;
            }
            if path.is_dir() {
                if path.join(".git").try_exists()? {
                    return Err(invalid("nested repository in artifact"));
                }
                walk(&root, path, &allowed, &mut snapshot, &mut links)?;
            } else {
                let meta = path.symlink_metadata()?;
                if !meta.is_file() || meta.nlink() != 1 {
                    return Err(invalid("invalid output file"));
                }
                snapshot.artifacts.insert(
                    text(path.strip_prefix(&root).unwrap())?.into(),
                    format!("{}:{}:{}", meta.len(), meta.mtime(), meta.mtime_nsec()),
                );
            }
        }
    }
    if links.values().any(|(total, inside)| total != inside) {
        return Err(invalid("artifact hard link crosses boundary"));
    }
    for name in contract.inputs() {
        let path = input(&root, config.parent().unwrap(), name)?;
        let hash = match fingerprint(&path) {
            Ok(value) => value,
            Err(_) if final_pass && !path.try_exists()? => "missing".to_owned(),
            Err(e) => return Err(e),
        };
        snapshot.inputs.insert(name.clone(), hash);
    }
    Ok(snapshot)
}

pub(crate) fn differences(a: &Files, b: &Files) -> Vec<String> {
    a.keys()
        .chain(b.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|p| a.get(*p) != b.get(*p))
        .cloned()
        .collect()
}

pub(crate) fn compare(a: &Snapshot, b: &Snapshot) -> Delta {
    let mut changes = differences(&a.files, &b.files);
    changes.extend(
        differences(&a.index, &b.index)
            .into_iter()
            .map(|s| format!("index:{s}")),
    );
    changes.extend(
        differences(&a.inputs, &b.inputs)
            .into_iter()
            .map(|s| format!("input:{s}")),
    );
    if a.head != b.head {
        changes.push("HEAD".into());
    }
    if a.config != b.config {
        changes.push("config".into());
    }
    Delta {
        changes,
        artifacts: differences(&a.artifacts, &b.artifacts),
    }
}
