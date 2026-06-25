use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativeTorRuntimeBridge, NativeTorRuntimeSummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native Tor runtime summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native Tor runtime summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativeTorRuntimeBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativeTorRuntimeSummary::write_json_file(&path)?;
    Ok(path)
}
