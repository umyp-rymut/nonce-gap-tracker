use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::ExitCode;

mod jsonl;
mod tracker;

use jsonl::parse_record;
use tracker::{Gap, NonceTracker};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (path, address) = match parse_args(&args) {
        Ok(values) => values,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    match run(&path, &address) {
        Ok(gaps) => {
            for gap in gaps {
                println!(
                    "gap address={} expected={} found={}",
                    gap.address, gap.expected, gap.found
                );
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

fn parse_args(args: &[String]) -> Result<(String, String), String> {
    let mut path = None;
    let mut address = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--address" => {
                index += 1;
                if index >= args.len() {
                    return Err("missing value for --address".to_string());
                }
                address = Some(args[index].clone());
            }
            "-h" | "--help" => {
                return Err("usage: nonces <txs.jsonl> --address <address>".to_string());
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if path.is_some() {
                    return Err("multiple input files".to_string());
                }
                path = Some(value.to_string());
            }
        }
        index += 1;
    }

    let path = path.ok_or_else(|| "usage: nonces <txs.jsonl> --address <address>".to_string())?;
    let address = address.ok_or_else(|| "missing --address".to_string())?;
    Ok((path, address))
}

fn run(path: &str, address: &str) -> Result<Vec<Gap>, String> {
    let file = File::open(path).map_err(|error| format!("cannot open {path}: {error}"))?;
    let reader = BufReader::new(file);
    let mut tracker = NonceTracker::new();

    for (index, line) in reader.lines().enumerate() {
        let line = line.map_err(|error| format!("read error at line {}: {error}", index + 1))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let record = parse_record(trimmed).map_err(|error| format!("line {}: {error}", index + 1))?;
        if record.address.eq_ignore_ascii_case(address) {
            tracker.observe(&record);
        }
    }

    Ok(tracker.gaps().to_vec())
}
