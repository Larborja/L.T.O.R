use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativeEnforcementStateBridge, NativeEnforcementStateSummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native enforcement state summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native enforcement state summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativeEnforcementStateBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativeEnforcementStateSummary::write_json_file(&path)?;
    Ok(path)
}
