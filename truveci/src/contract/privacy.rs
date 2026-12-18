//! Keep known credentials out of commands, evidence and reports.
use serde_json::Value;
use std::{env, os::unix::ffi::OsStrExt};

pub(super) fn sensitive(key: &str) -> bool {
    let key = key.to_ascii_uppercase();
    [
        "TOKEN",
        "PASSWORD",
        "SECRET",
        "CREDENTIAL",
        "SSH_",
        "PRIVATE_KEY",
        "API_KEY",
        "APIKEY",
        "ACCESS_KEY",
        "AUTH",
        "COOKIE",
        "PASSPHRASE",
    ]
    .iter()
    .any(|word| key.contains(word))
}

fn secrets() -> impl Iterator<Item = Vec<u8>> {
    env::vars_os()
        .filter(|(k, v)| sensitive(&k.to_string_lossy()) && !v.is_empty())
        .map(|(_, v)| v.as_bytes().to_vec())
}

/// A NUL cannot occur in the configured match lines. Mask in place to
/// preserve byte counts, line boundaries and exact comparisons.
pub(crate) fn redact(bytes: &mut [u8], interrupted: bool) {
    let mut mask = vec![false; bytes.len()];
    for needle in secrets() {
        // An interrupted stream can end after the first complete lines
        // of a multiline secret. Cover its longest possible suffix too.
        if interrupted && needle.contains(&b'\n') {
            let start = bytes.len().saturating_sub(needle.len());
            if let Some(i) = (start..bytes.len()).find(|&i| needle.starts_with(&bytes[i..])) {
                mask[i..].fill(true);
            }
        }
        for (i, part) in bytes.windows(needle.len()).enumerate() {
            if part == needle {
                mask[i..i + needle.len()].fill(true);
            }
        }
    }
    for (byte, hidden) in bytes.iter_mut().zip(mask) {
        if hidden && *byte != b'\n' {
            *byte = 0;
        }
    }
}

pub(crate) fn safe_to_copy(bytes: &[u8]) -> bool {
    !secrets().any(|needle| bytes.windows(needle.len()).any(|part| part == needle))
}

/// Check decoded strings, including escaped JSON and TOML values.
pub(crate) fn contains_secret(value: &Value) -> bool {
    fn contains(value: &Value, secret: &str) -> bool {
        match value {
            Value::String(s) => s.contains(secret),
            Value::Array(a) => a.iter().any(|v| contains(v, secret)),
            Value::Object(m) => m
                .iter()
                .any(|(k, v)| k.contains(secret) || contains(v, secret)),
            _ => false,
        }
    }
    secrets()
        .filter_map(|s| String::from_utf8(s).ok())
        .any(|s| contains(value, &s))
}
