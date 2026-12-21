//! Offline operator command for initial language preview applications (ADR-150).

use std::{
    env,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};
use talos_plugin::signed::publisher_review::{Operation, review};

const USAGE: &str = "review_language_publisher DIR HEAD BUNDLE_ID \
    {challenge ROOT_FILE PIN | prove PROOF_FILE | grant UNTIL EVIDENCE_SHA256 | revoke EVIDENCE_SHA256 | status}";

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [directory, head, id, action, tail @ ..] = args else {
        return Err(USAGE.into());
    };
    let operation = match (action.as_str(), tail) {
        ("challenge", [root, pin]) => Operation::Challenge {
            root: Path::new(root),
            pin,
        },
        ("prove", [proof]) => Operation::Prove(Path::new(proof)),
        ("grant", [until, evidence]) => Operation::Grant {
            expires_at: until.parse()?,
            evidence,
        },
        ("revoke", [evidence]) => Operation::Revoke(evidence),
        ("status", []) => Operation::Status,
        _ => return Err(USAGE.into()),
    };
    let receipt = review(Path::new(directory), head, id, operation)?;
    let mut out = io::stdout().lock();
    out.write_all(&receipt)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Result<Vec<_>, _> = env::args_os().skip(1).map(|s| s.into_string()).collect();
    match args.map_err(|_| USAGE.into()).and_then(|args| run(&args)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Preview review stopped: {error}");
            ExitCode::FAILURE
        }
    }
}
