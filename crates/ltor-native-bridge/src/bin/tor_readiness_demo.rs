use std::io::{self, Write};
use std::process::ExitCode;

use ltor_native_bridge::{wire_local_tor_readiness, NativeTorRuntimeSummary};

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            let mut stdout = io::stdout().lock();
            if let Err(error) = stdout.write_all(report.as_bytes()) {
                eprintln!("failed to write Tor readiness report: {error}");
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to build Tor readiness report: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<String, Box<dyn std::error::Error>> {
    let (readiness, tor_status) = wire_local_tor_readiness()?;
    let runtime = NativeTorRuntimeSummary::from_current_env();

    let mut output = String::new();
    output.push_str("L.T.O.R local Tor readiness wiring report\n");
    output.push_str("Experimental prototype — does not guarantee anonymity.\n\n");
    output.push_str("== Readiness ==\n");
    output.push_str(&format!(
        "  readiness_state: {}\n",
        readiness.readiness_state
    ));
    output.push_str(&format!("  can_browse: {}\n", readiness.can_browse));
    output.push_str(&format!(
        "  browsing_locked: {}\n",
        readiness.browsing_locked
    ));
    output.push_str(&format!(
        "  status_file_present: {}\n",
        readiness.status_file_present
    ));
    output.push_str(&format!(
        "  status_file_label: {}\n",
        readiness.status_file_label
    ));
    output.push_str(&format!(
        "  readiness_source: {}\n",
        readiness.readiness_source
    ));
    output.push_str(&format!("  tor_spawned: {}\n\n", readiness.tor_spawned));
    output.push_str("== Tor status ==\n");
    output.push_str(&format!("  tor_status: {}\n", tor_status.tor_status));
    output.push_str(&format!("  tor_can_browse: {}\n", tor_status.can_browse));
    output.push_str(&format!(
        "  user_safe_message: {}\n\n",
        tor_status.user_safe_message
    ));
    output.push_str("== Runtime planning ==\n");
    output.push_str(&format!("  launch_phase: {}\n", runtime.launch_phase));
    output.push_str(&format!(
        "  internal_reason_code: {}\n",
        runtime.internal_reason_code
    ));
    output.push_str(&format!(
        "  tor_binary_configured: {}\n",
        runtime.tor_binary_configured
    ));
    output.push_str("  note: Tor is never spawned by this scaffold\n");

    Ok(output)
}
