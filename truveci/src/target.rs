//! Observe the actual filesystem and Git index. A capture belongs to an
//! execution boundary, never to an individual row.
use crate::contract::{Contract, digest, fingerprint};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    os::unix::fs::{DirEntryExt, MetadataExt},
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
    pub invalid_links: bool,
    pub incomplete: bool,
    source_scan_stopped: bool,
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
    // Resolve on-disk spelling after excluding symlinks. On macOS two
    // spellings of the same directory must count as one output tree.
    if path.try_exists()? {
        let physical = path.canonicalize()?;
        if !physical.starts_with(root) {
            return Err(invalid("path outside target"));
        }
        Ok(physical)
    } else {
        Ok(path)
    }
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

fn record_links(metadata: &fs::Metadata, links: &mut Links) {
    if metadata.nlink() > 1 {
        links
            .entry((metadata.dev(), metadata.ino()))
            .or_insert((metadata.nlink(), 0))
            .1 += 1;
    }
}

/// Check only declared output trees between launches. A link count larger
/// than the number of names there implies an alias outside the output set.
fn inspect_output(
    path: &Path,
    links: &mut Links,
    visit: &mut impl FnMut(&Path, &fs::Metadata) -> io::Result<()>,
) -> io::Result<()> {
    let metadata = path.symlink_metadata()?;
    if metadata.is_file() {
        record_links(&metadata, links);
        visit(path, &metadata)?;
    } else if metadata.is_dir() {
        for item in fs::read_dir(path)? {
            let item = item?;
            if item.file_name() == ".git" {
                return Err(invalid("repository in output"));
            }
            inspect_output(&item.path(), links, visit)?;
        }
    } else {
        return Err(invalid("invalid output"));
    }
    Ok(())
}

fn confined<'a>(root: &Path, names: impl Iterator<Item = &'a String>) -> io::Result<bool> {
    let paths: BTreeSet<_> = names
        .map(|name| bounded(root, name))
        .collect::<io::Result<_>>()?;
    let mut links = Links::new();
    for path in &paths {
        if path.try_exists()? && !path.ancestors().skip(1).any(|p| paths.contains(p)) {
            inspect_output(path, &mut links, &mut |_, _| Ok(()))?;
        }
    }
    Ok(links.values().all(|(total, inside)| total == inside))
}

pub(crate) fn validate_outputs(
    root: &Path,
    names: &[String],
    contract: &Contract,
) -> io::Result<()> {
    // Only consult other declarations if a multiply linked file might be
    // shared between output directories. Never rehash the source tree here.
    if confined(root, names.iter())?
        || confined(
            root,
            contract.rows.iter().flat_map(|r| &r.command.artifacts),
        )?
    {
        return Ok(());
    }
    Err(invalid("artifact hard link crosses boundary"))
}

fn walk(root: &Path, dir: &Path, allowed: &[PathBuf], snapshot: &mut Snapshot) -> io::Result<()> {
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        if item.file_name() == ".git" {
            continue;
        }
        let name = text(path.strip_prefix(root).unwrap())?.to_owned();
        if allowed.contains(&path) {
            continue;
        }
        let metadata = path.symlink_metadata()?;
        if metadata.is_symlink() {
            let dest = path.canonicalize()?;
            if !dest.starts_with(root) || allowed.iter().any(|a| dest.starts_with(a)) {
                return Err(invalid("link crosses boundary"));
            }
            snapshot
                .files
                .insert(name, format!("link:{}", text(&path.read_link()?)?));
        } else if metadata.is_dir() {
            if path.join(".git").try_exists()? {
                if !snapshot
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
            walk(root, &path, allowed, snapshot)?;
        } else if !metadata.is_file() {
            return Err(invalid("non-regular input"));
        } else {
            snapshot.files.insert(name, fingerprint(&path)?);
        }
    }
    Ok(())
}

/// Preserve the symlink's own index key through aliases of its parent or
/// its spelling. Canonicalizing the whole path would lose the final link.
fn config_entry(requested: &Path) -> io::Result<PathBuf> {
    let absolute = std::path::absolute(requested)?;
    let parent = absolute
        .parent()
        .ok_or_else(|| invalid("config directory"))?
        .canonicalize()?;
    let name = absolute.file_name().ok_or_else(|| invalid("config file"))?;
    if !parent.starts_with(std::env::current_dir()?) {
        return Ok(parent.join(name));
    }
    let metadata = requested.symlink_metadata()?;
    for item in fs::read_dir(parent)? {
        let item = item?;
        if item.ino() == metadata.ino() && (metadata.nlink() == 1 || item.file_name() == name) {
            return Ok(item.path());
        }
    }
    Err(invalid("ambiguous configuration link"))
}

/// Keep the physical expansion base used to resolve the approved command.
/// A caller may name a symlink. Check its binding without opening a replacement.
pub(crate) struct ConfigSource<'a> {
    pub path: PathBuf,
    requested: &'a Path,
    entry: PathBuf,
    link: Option<PathBuf>,
    initial: String,
}

impl<'a> ConfigSource<'a> {
    pub fn new(requested: &'a Path) -> io::Result<Self> {
        let path = requested.canonicalize()?;
        let initial = fingerprint(&path)?;
        let link = requested.read_link().ok();
        let entry = if link.is_some() {
            config_entry(requested)?
        } else {
            path.clone()
        };
        Ok(Self {
            path,
            requested,
            entry,
            link,
            initial,
        })
    }

    fn observe(&self) -> io::Result<String> {
        if replaced(&self.path)?
            || self.requested.read_link().ok() != self.link
            || self.requested.canonicalize().ok().as_ref() != Some(&self.path)
        {
            return Ok("replaced".into());
        }
        fingerprint(&self.path)
    }

    pub fn unchanged(&self) -> bool {
        self.observe().is_ok_and(|value| value == self.initial)
    }
}

/// Keep the same Git pathspecs even if a child moves or replaces an input.
pub(crate) struct Selection {
    files: BTreeSet<String>,
    index_paths: BTreeSet<String>,
}

/// Explicit paths narrow the source comparison, never command permissions.
pub(crate) fn selection(
    files: &[String],
    contract: &Contract,
    source: &ConfigSource,
) -> io::Result<Selection> {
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
    let mut index_paths = selected.clone();
    if !files.is_empty() {
        let config = &source.path;
        let dir = config.parent().ok_or_else(|| invalid("config directory"))?;
        let requested = std::path::absolute(source.requested)?;
        if let Ok(relative) = requested.strip_prefix(&root)
            && relative
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        {
            index_paths.insert(text(relative)?.to_owned());
        }
        // Preserve both the declared and the on-disk spelling. Git's
        // literal pathspec matching can be case-sensitive even on APFS.
        let mut paths = vec![config.clone(), source.entry.clone()];
        for name in contract.inputs() {
            paths.push(input(&root, dir, name)?);
            paths.push(input_path(&root, dir, name));
        }
        for path in paths {
            if let Ok(relative) = path.strip_prefix(&root) {
                index_paths.insert(text(relative)?.to_owned());
            }
        }
    }
    Ok(Selection {
        files: selected,
        index_paths,
    })
}

fn input_path(root: &Path, dir: &Path, name: &str) -> PathBuf {
    match name.strip_prefix("${config_dir}/") {
        Some(relative) => dir.join(relative),
        None => root.join(name),
    }
}

/// Inspect components from the root, stopping at a missing entry or
/// replacement. Never traverse a new symlink to fingerprint its destination.
fn replaced(selected: &Path) -> io::Result<bool> {
    let mut path = PathBuf::new();
    for component in selected.components() {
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

// An unreadable entry is neither a fingerprint nor proof of deletion.
// The marker is only written to an incomplete, unsealed final observation.
const UNREADABLE: &str = "unreadable";

fn observation(
    result: io::Result<String>,
    final_pass: bool,
    incomplete: &mut bool,
) -> io::Result<String> {
    match result {
        Err(_) if final_pass => {
            *incomplete = true;
            Ok(UNREADABLE.into())
        }
        other => other,
    }
}

fn observe_file(path: &Path, final_pass: bool) -> io::Result<String> {
    if final_pass && replaced(path)? {
        return Ok("replaced".into());
    }
    fingerprint(path)
}

/// On final capture preserve a changed HEAD or dirty range as an observable
/// violation instead of rejecting the target before computing the delta.
pub(crate) fn capture(
    contract: &Contract,
    source: &ConfigSource,
    target: &str,
    selection: &Selection,
    final_pass: bool,
) -> io::Result<Snapshot> {
    let files = &selection.files;
    let root = std::env::current_dir()?;
    let config = &source.path;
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
    // Paths were validated before any command could modify their components.
    let dir = config.parent().ok_or_else(|| invalid("config directory"))?;
    let (head, index) = if git_root {
        (
            git(&root, &["rev-parse", "HEAD"])?.trim().to_owned(),
            read_index(&root, &selection.index_paths)?,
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
    let mut incomplete = false;
    let allowed = match boundaries(contract, config) {
        Ok(paths) => paths,
        Err(_) if final_pass => {
            incomplete = true;
            Vec::new()
        }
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
        config: observation(source.observe(), final_pass, &mut incomplete)?,
        artifacts: Files::new(),
        invalid_links: false,
        incomplete,
        source_scan_stopped: false,
    };
    for name in contract.inputs().collect::<BTreeSet<_>>() {
        let path = input_path(&root, dir, name);
        let hash = observation(
            observe_file(&path, final_pass),
            final_pass,
            &mut snapshot.incomplete,
        )?;
        snapshot.inputs.insert(name.clone(), hash);
    }
    if files.is_empty() {
        if let Err(e) = walk(&root, &root, &allowed, &mut snapshot) {
            if !final_pass {
                return Err(e);
            }
            // Only retain positively observed deltas when a traversal stops.
            snapshot.incomplete = true;
            snapshot.source_scan_stopped = true;
            return Ok(snapshot);
        }
    } else {
        for name in &snapshot.selected_files {
            let path = root.join(name);
            if allowed.iter().any(|output| path.starts_with(output)) {
                return Err(invalid("selected file overlaps artifact"));
            }
            let hash = observation(
                observe_file(&path, final_pass),
                final_pass,
                &mut snapshot.incomplete,
            )?;
            if hash != "replaced" {
                snapshot.files.insert(name.clone(), hash);
            }
        }
    }
    // Complete the source comparison first. A broken output cannot erase
    // observations or turn an unvisited source into a reported deletion.
    let mut links = Links::new();
    for path in &allowed {
        if allowed.iter().any(|a| path != a && path.starts_with(a)) {
            continue;
        }
        let result = path.try_exists().and_then(|exists| {
            if !exists {
                return Ok(());
            }
            inspect_output(path, &mut links, &mut |file, meta| {
                snapshot.artifacts.insert(
                    text(file.strip_prefix(&root).unwrap())?.into(),
                    format!("{}:{}:{}", meta.len(), meta.mtime(), meta.mtime_nsec()),
                );
                Ok(())
            })
        });
        if let Err(e) = result {
            if !final_pass {
                return Err(e);
            }
            snapshot.incomplete = true;
            return Ok(snapshot);
        }
    }
    if links.values().any(|(total, inside)| total != inside) {
        if !final_pass {
            return Err(invalid("artifact hard link crosses boundary"));
        }
        snapshot.invalid_links = true;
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
    changes.retain(|path| b.files.get(path).is_none_or(|value| value != UNREADABLE));
    if b.source_scan_stopped {
        changes.retain(|path| b.files.contains_key(path));
    }
    changes.extend(
        differences(&a.index, &b.index)
            .into_iter()
            .map(|s| format!("index:{s}")),
    );
    changes.extend(
        differences(&a.inputs, &b.inputs)
            .into_iter()
            .filter(|path| b.inputs.get(path).is_none_or(|value| value != UNREADABLE))
            .map(|s| format!("input:{s}")),
    );
    if b.invalid_links {
        changes.push("artifact hard link crosses boundary".into());
    }
    if a.head != b.head {
        changes.push("HEAD".into());
    }
    if a.config != b.config && b.config != UNREADABLE {
        changes.push("config".into());
    }
    Delta {
        changes,
        artifacts: if b.incomplete {
            vec![]
        } else {
            differences(&a.artifacts, &b.artifacts)
        },
    }
}
