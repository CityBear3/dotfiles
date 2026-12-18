//! Decode explicit v1 checks without implicit discovery.
mod privacy;
pub(crate) use privacy::{contains_secret, redact, safe_to_copy};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One explicitly selected repository or external configuration.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    pub version: u32,
    pub checks: BTreeMap<String, Check>,
}

/// Positive observations must all match. Any explicit violation suffices.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Rule {
    pub exit: Option<u8>,
    pub stdout_line: Option<String>,
}

/// The command and its observation boundary.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Check {
    pub cwd: String,
    pub argv: Vec<String>,
    pub inputs: Vec<String>,
    #[serde(default)]
    pub env: Vec<String>,
    pub artifacts: Vec<String>,
    pub timeout_seconds: u64,
    pub expect: Rule,
    pub fail_if: Rule,
}

use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::{self, Read},
    path::Path,
};

/// Validation errors are safe to show. Never echo raw parser diagnostics.
pub(crate) type Invalid = &'static str;

/// Complete approval mapping in execution order.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Matrix {
    version: u32,
    authority: String,
    revision: String,
    pub scope: String,
    pub conditions: Vec<Condition>,
    rows: Vec<Selection>,
    #[serde(default)]
    planned: Vec<Planned>,
}

/// Mechanical and judgment obligations may coexist.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Condition {
    id: String,
    #[serde(default)]
    rows: Vec<String>,
    #[serde(default)]
    reviews: Vec<String>,
}

/// Select exactly one named or inline check.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    id: String,
    check: Option<String>,
    inline: Option<Check>,
    #[serde(default)]
    dependencies: Vec<String>,
    #[serde(default)]
    history: bool,
    #[serde(default)]
    external_state: bool,
}

/// Two distinct observations required for a planned test edit.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Planned {
    path: String,
    purpose: String,
    allowed: String,
    violation: String,
}

/// Portable pre-implementation conditions. Only declared test inputs are pinned.
#[derive(Serialize, Deserialize)]
pub(crate) struct Contract {
    rules: u32,
    argument_base: Option<String>,
    pub matrix: Matrix,
    pub rows: Vec<Row>,
    pub fixed: BTreeMap<String, String>,
}

/// Resolved row with stable identity and optional narrower dependency scope.
#[derive(Serialize, Deserialize)]
pub(crate) struct Row {
    pub id: String,
    pub command: Check,
    pub dependencies: Vec<String>,
    pub history: bool,
    pub external_state: bool,
}

pub(crate) fn digest(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Hash a regular file without retaining its contents.
pub(crate) fn fingerprint(path: &Path) -> io::Result<String> {
    use std::os::unix::fs::PermissionsExt;
    if !path.is_file() {
        return Err(io::Error::other("expected regular file"));
    }
    let mut f = fs::File::open(path)?;
    let mut hash = Sha256::new();
    io::copy(&mut f, &mut hash)?;
    Ok(format!(
        "{:o}:{:x}",
        f.metadata()?.permissions().mode() & 0o111,
        hash.finalize()
    ))
}

fn distinct(names: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    names.iter().all(|n| !n.trim().is_empty() && seen.insert(n))
}

impl Matrix {
    fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || self.authority.trim().is_empty()
            || self.revision.trim().is_empty()
            || !matches!(self.scope.as_str(), "worktree" | "range" | "integration")
            || self.conditions.is_empty()
        {
            return Err("invalid matrix version, approval or scope".into());
        }
        let mut required = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for c in &self.conditions {
            if c.id.trim().is_empty()
                || !ids.insert(&c.id)
                || (c.rows.is_empty() && c.reviews.is_empty())
                || !distinct(&c.rows)
                || !distinct(&c.reviews)
            {
                return Err("duplicate or unmapped condition".into());
            }
            required.extend(&c.rows);
        }
        for r in &self.rows {
            if !required.remove(&r.id)
                || !distinct(&r.dependencies)
                || r.check.is_some() == r.inline.is_some()
            {
                return Err("duplicate, unreferenced or ambiguous row".into());
            }
        }
        if !required.is_empty() {
            return Err(format!("required row missing: {required:?}"));
        }
        Ok(())
    }
}

impl Contract {
    pub fn pin(&self) -> String {
        digest(serde_json::to_vec(self).expect("contract has only string map keys"))
    }

    pub fn inputs(&self) -> impl Iterator<Item = &String> {
        self.rows.iter().flat_map(|r| r.command.inputs.iter())
    }
}

impl Check {
    fn validate(&self) -> Result<(), Invalid> {
        if self
            .env
            .iter()
            .any(|k| privacy::sensitive(k) || k.contains(['=', '\0']) || std::env::var(k).is_err())
        {
            return Err("unsafe or missing environment key");
        }
        if self.argv.iter().any(|s| s.contains('\0'))
            || self.argv.first().is_none_or(|a| a.trim().is_empty())
            || self.cwd.is_empty()
            || self.timeout_seconds == 0
            || self.expect.exit.is_none()
            || self.fail_if.exit == self.expect.exit
            || (self.fail_if.exit.is_none() && self.fail_if.stdout_line.is_none())
            || (self.expect.stdout_line.is_none() && self.fail_if.exit.is_none())
            || [
                self.expect.stdout_line.as_ref(),
                self.fail_if.stdout_line.as_ref(),
            ]
            .into_iter()
            .flatten()
            .any(|s| s.is_empty() || s.contains(['\r', '\n', '\0']))
            || (self.expect.stdout_line.is_some()
                && self.expect.stdout_line == self.fail_if.stdout_line)
            || !distinct(&self.inputs)
            || !distinct(&self.artifacts)
            || !distinct(&self.env)
        {
            return Err("invalid command, limits, inputs or rules");
        }
        Ok(())
    }
}

pub(crate) fn expand(value: &str, dir: &Path) -> String {
    value.replace("${config_dir}", &dir.to_string_lossy())
}

/// Resolve only the selected checks, keeping root-relative names portable.
pub(crate) fn resolve(
    config: &Path,
    selection: Option<&str>,
    matrix: Option<&Path>,
) -> Result<Contract, String> {
    let config = config.canonicalize().map_err(|_| "config unavailable")?;
    config.to_str().ok_or("non UTF-8 configuration path")?;
    let dir = config.parent().ok_or("invalid config path")?;
    let cfg: Config =
        toml::from_str(&fs::read_to_string(&config).map_err(|_| "cannot read config")?)
            .map_err(|_| "invalid TOML config")?;
    if cfg.version != 1 {
        return Err("unknown config version".into());
    }
    let matrix: Matrix = match (selection, matrix) {
        (Some(name), None) => Matrix {
            version: 1,
            authority: "standalone-only".into(),
            revision: "1".into(),
            scope: "worktree".into(),
            conditions: vec![Condition {
                id: name.into(),
                rows: vec![name.into()],
                reviews: vec![],
            }],
            rows: vec![Selection {
                id: name.into(),
                check: Some(name.into()),
                inline: None,
                dependencies: vec![],
                history: false,
                external_state: false,
            }],
            planned: vec![],
        },
        (None, Some(path)) => {
            let mut bytes = Vec::new();
            if path == Path::new("-") {
                io::stdin()
                    .read_to_end(&mut bytes)
                    .map_err(|_| "cannot read matrix")?;
            } else {
                bytes = fs::read(path).map_err(|_| "cannot read matrix")?;
            }
            serde_json::from_slice(&bytes).map_err(|_| "invalid matrix JSON")?
        }
        _ => return Err("select either --check or --matrix".into()),
    };
    matrix.validate()?;
    let mut rows = Vec::new();
    for r in &matrix.rows {
        let command = r
            .inline
            .as_ref()
            .or_else(|| cfg.checks.get(r.check.as_ref()?))
            .ok_or("unknown check")?
            .clone();
        command.validate()?;
        rows.push(Row {
            id: r.id.clone(),
            command,
            dependencies: r.dependencies.clone(),
            history: r.history,
            external_state: r.external_state,
        });
    }
    let mut planned = BTreeSet::new();
    for p in &matrix.planned {
        let covers = |id: &String| {
            rows.iter()
                .any(|r| &r.id == id && r.command.inputs.contains(&p.path))
        };
        if p.purpose.trim().is_empty()
            || !planned.insert(&p.path)
            || p.allowed == p.violation
            || !covers(&p.allowed)
            || !covers(&p.violation)
        {
            return Err("planned input needs purpose and both example rows".into());
        }
    }
    let root = std::env::current_dir().map_err(|_| "target unavailable")?;
    let mut fixed = BTreeMap::new();
    for path in rows.iter().flat_map(|r| &r.command.inputs) {
        if !planned.contains(path) {
            fixed.insert(
                path.clone(),
                fingerprint(
                    &crate::target::input(&root, dir, path)
                        .map_err(|_| "input escapes boundary")?,
                )
                .map_err(|_| "verification input unavailable")?,
            );
        }
    }
    let contract = Contract {
        rules: 1,
        argument_base: rows
            .iter()
            .any(|r| {
                r.command
                    .argv
                    .iter()
                    .chain(&r.command.inputs)
                    .any(|s| s.contains("${config_dir}"))
            })
            .then(|| match dir.strip_prefix(&root) {
                Ok(rel) => format!("root:{}", rel.display()),
                Err(_) => format!("external:{}", dir.display()),
            }),
        matrix,
        rows,
        fixed,
    };
    crate::target::boundaries(&contract, &config)
        .map_err(|_| "invalid path or artifact boundary")?;
    if contains_secret(&serde_json::json!([contract, dir])) {
        return Err("secret in contract".into());
    }
    Ok(contract)
}
