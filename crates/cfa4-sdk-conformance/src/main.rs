// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cfa4-sdk-conformance verdicts`, `negotiate`, `bench`.

use std::io::{self, Write};
use std::process::ExitCode;

use cfa4_ai_protocol::{VersionRange, negotiate};
use cfa4_sdk_conformance::{bench, check_line, read_case};

const USAGE: &str = "usage: cfa4-sdk-conformance verdicts < cases.jsonl
       cfa4-sdk-conformance negotiate <max-version>
       cfa4-sdk-conformance bench [--iterations N] [--samples N] [--rustc S] [--commit S]";

/// Keeps the negotiation table small.
const MAX_VERSION: u32 = 64;

fn verdicts(out: &mut impl Write) -> Result<(), String> {
    let mut input = io::stdin().lock();
    while let Some(line) = read_case(&mut input).map_err(|e| e.to_string())? {
        serde_json::to_writer(&mut *out, &check_line(&line)).map_err(|e| e.to_string())?;
        writeln!(out).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// One `[host_min, host_max, worker_min, worker_max, chosen]` row per line.
fn negotiations(out: &mut impl Write, max: &str) -> Result<(), String> {
    let max: u32 = max.parse().map_err(|_| USAGE.to_owned())?;
    if max > MAX_VERSION {
        return Err(format!("max-version is at most {MAX_VERSION}"));
    }
    for min in 0..=max {
        for host_max in 0..=max {
            for worker_min in 0..=max {
                for worker_max in 0..=max {
                    let host = VersionRange { min, max: host_max };
                    let row = (
                        min,
                        host_max,
                        worker_min,
                        worker_max,
                        negotiate(host, worker_min, worker_max),
                    );
                    serde_json::to_writer(&mut *out, &row).map_err(|e| e.to_string())?;
                    writeln!(out).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    Ok(())
}

fn benchmark(out: &mut impl Write, args: &[String]) -> Result<(), String> {
    let (mut iterations, mut samples) = (200, 5);
    let (mut rustc, mut commit) = ("unknown".to_owned(), "unknown".to_owned());
    for pair in args.chunks(2) {
        let [flag, value] = pair else {
            return Err(USAGE.to_owned());
        };
        match flag.as_str() {
            "--iterations" => iterations = value.parse().map_err(|_| USAGE.to_owned())?,
            "--samples" => samples = value.parse().map_err(|_| USAGE.to_owned())?,
            "--rustc" => rustc.clone_from(value),
            "--commit" => commit.clone_from(value),
            _ => return Err(USAGE.to_owned()),
        }
    }
    let report = bench::run(iterations, samples, rustc, commit).map_err(|e| e.to_string())?;
    serde_json::to_writer_pretty(&mut *out, &report).map_err(|e| e.to_string())?;
    writeln!(out).map_err(|e| e.to_string())
}

fn run(args: &[String]) -> Result<(), String> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    match args {
        [command] if command == "verdicts" => verdicts(&mut out)?,
        [command, max] if command == "negotiate" => negotiations(&mut out, max)?,
        [command, rest @ ..] if command == "bench" => benchmark(&mut out, rest)?,
        _ => return Err(USAGE.to_owned()),
    }
    out.flush().map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
