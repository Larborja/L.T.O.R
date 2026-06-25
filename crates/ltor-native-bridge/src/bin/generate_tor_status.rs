use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativeTorStatusBridge, NativeTorStatusSummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native Tor status summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native Tor status summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativeTorStatusBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativeTorStatusSummary::write_json_file(&path)?;
    Ok(path)
}
