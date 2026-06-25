use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativePolicyBridge, NativePolicySummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native policy summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native policy summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativePolicyBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativePolicySummary::write_json_file(&path)?;
    Ok(path)
}
