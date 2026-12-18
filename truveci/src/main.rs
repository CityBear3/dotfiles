//! TruveCI v1 command adapter.
mod contract;
mod evidence;
mod runner;
mod target;
mod verdict;
use clap::Parser;
use serde_json::{Value, json};
use std::{path::PathBuf, process::ExitCode};

/// Explicit local command, with mutually exclusive standalone and agreed inputs.
#[derive(Parser)]
#[command(version)]
struct Cli {
    operation: String,
    #[arg(long)]
    config: PathBuf,
    #[arg(long)]
    check: Option<String>,
    /// Standalone only. Repeat for each root-relative file to compare.
    #[arg(long = "file", value_name = "PATH")]
    files: Vec<String>,
    #[arg(long)]
    matrix: Option<PathBuf>,
    #[arg(long)]
    pin: Option<String>,
    #[arg(long)]
    target: Option<String>,
    #[arg(long)]
    evidence: Option<PathBuf>,
    #[arg(long)]
    reason: Option<String>,
    #[arg(long, default_value_t = 900)]
    max_seconds: u64,
    #[arg(long,default_value_t=8*1024*1024)]
    max_output: usize,
    #[arg(long,default_value_t=64*1024*1024)]
    max_evidence: usize,
    #[arg(long)]
    json: bool,
}

fn main() -> ExitCode {
    let args = Cli::parse();
    let (code, mut report) =
        execute(&args).unwrap_or_else(|reason| (2, json!({"status":"BLOCKED","reason":reason})));
    report["version"] = json!(1);
    report["operation"] = json!(args.operation);
    report["mode"] = json!(if args.check.is_some() {
        "standalone-only"
    } else {
        "acceptance"
    });
    if contract::contains_secret(&report) {
        // An unsafe diagnostic must never downgrade a known violation.
        let violation = code == 1;
        let safe = json!({"version":1,"mode":report["mode"],
            "operation":if contract::contains_secret(&report["operation"]) {"[redacted]"} else {&args.operation},
            "status":if violation {"FAIL"} else {"BLOCKED"},
            "reason":"sensitive report, evidence unavailable",
            "changes": report["changes"].as_array().into_iter().flatten().map(|v|
                if contract::contains_secret(v) {json!("[redacted]")} else {v.clone()}).collect::<Vec<_>>()});
        if args.json {
            println!("{safe}");
        } else {
            print_summary(&safe);
        }
        return ExitCode::from(if violation { 1 } else { 2 });
    }
    if args.json {
        println!("{report}");
    } else {
        print_summary(&report);
    }
    code.into()
}

fn execute(args: &Cli) -> Result<(u8, Value), String> {
    if !args.files.is_empty()
        && (args.operation != "run" || args.check.is_none() || args.matrix.is_some())
    {
        return Err("--file requires standalone run --check".into());
    }
    if contract::contains_secret(&json!([
        args.operation,
        args.reason,
        args.target,
        args.pin,
        args.files
    ])) {
        return Err("secret in request".into());
    }
    let source = target::ConfigSource::new(&args.config).map_err(|_| "config unavailable")?;
    let contract = contract::resolve(&source.path, args.check.as_deref(), args.matrix.as_deref())?;
    if !source.unchanged() {
        return Err("configuration changed during resolution".into());
    }
    let pin = contract.pin();
    match (
        args.operation.as_str(),
        args.evidence.is_some(),
        args.reason.as_deref(),
    ) {
        ("check", true, None) => (),
        ("run", true, Some(reason)) if args.matrix.is_some() && !reason.trim().is_empty() => (),
        ("run" | "prepare", false, None) => (),
        _ => return Err("invalid evidence or reuse reason".into()),
    }
    match args.operation.as_str() {
        "prepare" if args.check.is_none() && args.pin.is_none() && args.target.is_none() => {
            return Ok((
                0,
                json!({"status":"PREPARED","pin":pin,"contract":contract}),
            ));
        }
        "run" if args.check.is_some() && args.pin.is_none() && args.target.is_none() => (),
        "run" | "check" if args.matrix.is_some() => {
            let expected = args.pin.as_ref().ok_or("missing original --pin")?;
            if expected != &pin {
                return Ok((
                    2,
                    json!({"status":"BLOCKED","reason":format!(
                    "conditions changed: expected {expected}, observed {pin}. Compare contract with approved original"
                ),"contract":contract}),
                ));
            }
            if args.target.as_deref().and_then(|s| s.split(':').next())
                != Some(contract.matrix.scope.as_str())
            {
                return Err("target mismatch".into());
            }
        }
        _ => return Err("invalid operation or selection".into()),
    }
    if contract.rows.is_empty() {
        return Err("no mechanical rows".into());
    }
    runner::run(contract, args, &source)
}

/// JSON strings escape terminal controls, including untrusted filenames.
fn print_summary(report: &Value) {
    println!(
        "{}  {}  {}",
        report["status"].as_str().unwrap_or("BLOCKED"),
        report["mode"],
        report["operation"]
    );
    if let Some(rows) = report["rows"].as_array() {
        for row in rows {
            print!(
                "  {}  {}  exit={}  {} ms",
                row["status"].as_str().unwrap_or("SKIPPED"),
                row["id"],
                row["exit"],
                row["elapsed_ms"]
            );
            if !row["reason"].is_null() {
                print!("  {}", row["reason"]);
            }
            println!();
        }
    }
    if let Some(contract) = report.get("contract") {
        println!(
            "{}",
            serde_json::to_string_pretty(contract).expect("JSON value")
        );
    }
    for key in [
        "target",
        "selected_files",
        "reason",
        "changes",
        "current_head",
        "pin",
        "evidence",
    ] {
        if let Some(value) = report.get(key)
            && !value.is_null()
            && value != &json!([])
        {
            println!("{key}  {value}");
        }
    }
}
