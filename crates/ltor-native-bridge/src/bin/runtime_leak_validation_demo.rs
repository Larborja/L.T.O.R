use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::{RuntimeLeakValidationAdapter, RuntimeLeakValidationSummary};

fn main() -> ExitCode {
    match run() {
        Ok(output) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(output.as_bytes()) {
                eprintln!("failed to write runtime leak validation report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build runtime leak validation report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let json_mode = args.iter().any(|arg| arg == "--json");
    let manual_plan = args.iter().any(|arg| arg == "--manual-plan");

    if manual_plan {
        return Ok(RuntimeLeakValidationAdapter::format_manual_runtime_plan()?);
    }

    let summary = RuntimeLeakValidationAdapter::default_placeholder_summary()?;
    RuntimeLeakValidationAdapter::run_static_validations(&summary)?;

    if json_mode {
        return Ok(serde_json::to_string_pretty(&summary)?);
    }

    Ok(RuntimeLeakValidationAdapter::format_summary_report(
        &summary,
    ))
}
