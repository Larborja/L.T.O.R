use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::CefNavigationGateAdapter;

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(report.as_bytes()) {
                eprintln!("failed to write CEF navigation gate report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build CEF navigation gate report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let adapter = CefNavigationGateAdapter::from_wired_local_readiness()?;
    Ok(adapter.format_local_demo_report())
}
