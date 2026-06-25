use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::CefTorProxyAdapter;

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(report.as_bytes()) {
                eprintln!("failed to write CEF Tor proxy settings report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build CEF Tor proxy settings report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let adapter = CefTorProxyAdapter::from_wired_local_readiness()?;
    Ok(adapter.format_local_demo_report())
}
