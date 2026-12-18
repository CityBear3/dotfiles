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
pub(crate) fn redact(bytes: &mut [u8]) {
    for needle in secrets() {
        let mut offset = 0;
        while offset + needle.len() <= bytes.len() {
            if bytes[offset..].starts_with(&needle) {
                bytes[offset..offset + needle.len()].fill(0);
                offset += needle.len();
            } else {
                offset += 1;
            }
        }
    }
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
