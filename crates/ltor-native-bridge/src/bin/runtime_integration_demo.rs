use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::RuntimeIntegrationSummary;

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(output.as_bytes()) {
                eprintln!("failed to write runtime integration report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build runtime integration report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let json_mode = env::args().any(|arg| arg == "--json");
    let summary = RuntimeIntegrationSummary::default_placeholder_summary()?;

    if json_mode {
        return Ok(summary.to_json_pretty()?);
    }

    Ok(summary.format_local_integration_report())
}
