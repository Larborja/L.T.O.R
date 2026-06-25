use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::NativeTorRuntimeSummary;

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(report.as_bytes()) {
                eprintln!("failed to write Tor runtime demo report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build Tor runtime demo report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let summary = NativeTorRuntimeSummary::from_current_env();
    Ok(summary.format_local_demo_report())
}
