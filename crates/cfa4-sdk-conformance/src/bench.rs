// SPDX-License-Identifier: MIT OR Apache-2.0
//! The CPU reference benchmark: decode and encode every example message.
//!
//! The inputs are compiled in and the iteration count is fixed, so the output
//! checksum is the same on every machine; only the timings differ. The report
//! follows `schemas/benchmark.schema.json`.

use std::fs;
use std::hint::black_box;
use std::thread;
use std::time::Instant;

use cfa4_ai_protocol::{PROTOCOL_VERSION, ProtocolError, decode, encode};
use serde::Serialize;

const SESSION: &str = include_str!("../../../examples/messages/session.jsonl");
const FULL: &str = include_str!("../../../examples/messages/full.jsonl");

/// Bounds of one run, so that an argument cannot make it unbounded.
pub const MAX_ITERATIONS: u32 = 100_000;
pub const MAX_SAMPLES: u32 = 100;

#[derive(Debug, Serialize)]
pub struct Environment {
    pub os: String,
    pub arch: &'static str,
    pub cpu: String,
    pub logical_cpus: usize,
    pub build: &'static str,
    pub rustc: String,
    pub commit: String,
}

#[derive(Debug, Serialize)]
pub struct Timing {
    pub min: u64,
    pub median: u64,
    pub max: u64,
}

#[derive(Debug, Serialize)]
pub struct Path {
    pub backend: &'static str,
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub benchmark_version: u32,
    pub name: &'static str,
    pub protocol_version: u32,
    pub environment: Environment,
    pub messages: usize,
    pub iterations: u32,
    pub samples: u32,
    pub ns_per_message: Timing,
    /// FNV-1a 64 of the encoded messages.
    pub output_checksum: String,
    pub paths: Vec<Path>,
}

fn fnv1a(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn first_value(path: &str, key: &str, separator: char) -> String {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (name, value) = line.split_once(separator)?;
                (name.trim() == key).then(|| value.trim().trim_matches('"').to_owned())
            })
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Runs the benchmark. `rustc` and `commit` are recorded as given.
pub fn run(
    iterations: u32,
    samples: u32,
    rustc: String,
    commit: String,
) -> Result<Report, ProtocolError> {
    let iterations = iterations.clamp(1, MAX_ITERATIONS);
    let samples = samples.clamp(1, MAX_SAMPLES);
    let lines: Vec<&[u8]> = SESSION
        .lines()
        .chain(FULL.lines())
        .filter(|line| !line.trim().is_empty())
        .map(str::as_bytes)
        .collect();

    let mut checksum = 0xcbf2_9ce4_8422_2325_u64;
    for line in &lines {
        checksum = fnv1a(checksum, &encode(&decode(line)?)?);
    }

    let per_sample = u64::from(iterations)
        .saturating_mul(u64::try_from(lines.len()).unwrap_or(u64::MAX))
        .max(1);
    let mut timings = Vec::new();
    for _ in 0..samples {
        let start = Instant::now();
        for _ in 0..iterations {
            for line in &lines {
                black_box(encode(&decode(black_box(line))?)?);
            }
        }
        let nanos = u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
        timings.push(nanos.checked_div(per_sample).unwrap_or(0));
    }
    timings.sort_unstable();
    let at = |index: usize| timings.get(index).copied().unwrap_or(0);

    let gpu = |backend| Path {
        backend,
        status: "NOT_RUN",
    };
    Ok(Report {
        benchmark_version: 1,
        name: "protocol-decode-encode",
        protocol_version: PROTOCOL_VERSION,
        environment: Environment {
            os: first_value("/etc/os-release", "PRETTY_NAME", '='),
            arch: std::env::consts::ARCH,
            cpu: first_value("/proc/cpuinfo", "model name", ':'),
            logical_cpus: thread::available_parallelism().map_or(1, usize::from),
            build: if cfg!(debug_assertions) {
                "debug"
            } else {
                "release"
            },
            rustc,
            commit,
        },
        messages: lines.len(),
        iterations,
        samples,
        ns_per_message: Timing {
            min: at(0),
            median: at(timings.len() / 2),
            max: at(timings.len().saturating_sub(1)),
        },
        output_checksum: format!("{checksum:016x}"),
        paths: vec![
            Path {
                backend: "cpu",
                status: "RUN",
            },
            gpu("cuda"),
            gpu("rocm"),
            gpu("vulkan"),
        ],
    })
}
