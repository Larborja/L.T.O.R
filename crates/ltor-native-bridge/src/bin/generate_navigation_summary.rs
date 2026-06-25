use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativeNavigationBridge, NativeNavigationDecisionSummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native navigation policy summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native navigation policy summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativeNavigationBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativeNavigationDecisionSummary::write_json_file(&path)?;
    Ok(path)
}
