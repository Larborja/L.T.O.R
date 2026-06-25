use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{NativeActionGateBridge, NativeActionGateSummary};

fn main() -> ExitCode {
    match run() {
        Ok(path) => {
            eprintln!("wrote native action gate summary to {path}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to generate native action gate summary: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let path = env::args().nth(1).unwrap_or_else(|| {
        NativeActionGateBridge::default_summary_path()
            .to_string_lossy()
            .into_owned()
    });

    NativeActionGateSummary::write_json_file(&path)?;
    Ok(path)
}
