use std::env;
use std::process::ExitCode;

use ltor_native_bridge::{CefStartPagePlan, NativeBridgeError};

fn main() -> ExitCode {
    match run() {
        Ok(plan) => {
            println!("configured_start_page: {}", plan.configured_start_page);
            println!("resolved_target: {}", plan.resolved_target);
            println!("start_page_source: {}", plan.source.as_str());
            println!("start_page_load_mode: {}", plan.load_mode.as_str());
            println!("start_page_gate_decision: {}", plan.gate_decision);
            println!("action_gate_before_start_page: true");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to prepare CEF start page: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<CefStartPagePlan, NativeBridgeError> {
    let output_path = env::args()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| CefStartPagePlan::default_generated_output_path());

    CefStartPagePlan::prepare_generated_static_html(output_path)
}
