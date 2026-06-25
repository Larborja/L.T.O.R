use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::FingerprintRuntimePreferencesAdapter;

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(report.as_bytes()) {
                eprintln!("failed to write fingerprint runtime preferences report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build fingerprint runtime preferences report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let adapter = FingerprintRuntimePreferencesAdapter::from_wired_local_readiness()?;
    Ok(adapter.format_local_demo_report())
}
