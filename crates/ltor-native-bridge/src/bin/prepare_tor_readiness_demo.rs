use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{
    default_local_readiness_demo_status_path, prepare_ready_status_file, TorReadinessResolver,
};

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to prepare Tor readiness demo status: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let output_path = env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(default_local_readiness_demo_status_path);

    let summary = prepare_ready_status_file(&output_path)?;
    let resolver = TorReadinessResolver::from_env()
        .with_use_status_file(true)
        .with_status_path(output_path.clone());
    let readiness = resolver.resolve();

    Ok(format!(
        "wrote Tor readiness demo status to {}\nreadiness_state: {}\ncan_browse: {}\nstatus_file_label: {}",
        output_path.display(),
        readiness.readiness_state,
        readiness.can_browse,
        readiness.status_file_label
    ))
}
