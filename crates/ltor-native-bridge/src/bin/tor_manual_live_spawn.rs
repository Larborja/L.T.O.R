//! Private-alpha gated live Tor spawn harness (local-only, human-attended developer use).
//!
//! This is the smallest explicit local-only entrypoint that reaches the existing gated spawn
//! implementation `ltor_tor::attempt_private_alpha_live_spawn_execution_implementation`. It never
//! spawns Tor directly, never applies CEF proxy settings, never launches the CEF app, never probes
//! SOCKS, never queries the control port, never connects, and never unlocks browsing.
//!
//! Default mode is a CI-safe dry-run/plan that only prints gate readiness and never calls the
//! attempt function. The `--execute` mode is refused unless every explicit gate is satisfied and,
//! even then, only calls the already-gated implementation (which enforces its own gates and is
//! compiled out of test builds). It must only be run by a developer in an interactive local shell.

use std::env;
use std::path::Path;
use std::process::ExitCode;

use ltor_tor::{
    attempt_private_alpha_live_spawn_execution_implementation,
    PrivateAlphaLiveSpawnExecutionRequest,
};

const REQUIRED_SOCKS_HOST: &str = "127.0.0.1";
const REQUIRED_SOCKS_PORT: &str = "9050";
const REQUIRED_DATA_DIR_MARKER: &str = "ltor-tor-runtime";

/// Snapshot of the environment gates relevant to a gated live spawn attempt.
#[derive(Debug, Clone, Default)]
struct HarnessEnv {
    run_tor_runtime_tests: Option<String>,
    live_spawn_execute: Option<String>,
    manual_validation_ack: Option<String>,
    tor_binary: Option<String>,
    tor_data_dir: Option<String>,
    socks_host: Option<String>,
    socks_port: Option<String>,
    control_port: Option<String>,
    cef_proxy_apply_readiness: Option<String>,
}

impl HarnessEnv {
    fn from_process_env() -> Self {
        let read = |key: &str| env::var(key).ok().filter(|value| !value.is_empty());
        Self {
            run_tor_runtime_tests: read("LTOR_RUN_TOR_RUNTIME_TESTS"),
            live_spawn_execute: read("LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE"),
            manual_validation_ack: read("LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED"),
            tor_binary: read("LTOR_TOR_BINARY"),
            tor_data_dir: read("LTOR_TOR_DATA_DIR"),
            socks_host: read("LTOR_TOR_SOCKS_HOST"),
            socks_port: read("LTOR_TOR_SOCKS_PORT"),
            control_port: read("LTOR_TOR_CONTROL_PORT"),
            cef_proxy_apply_readiness: read("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct GateCheck {
    label: &'static str,
    ok: bool,
    detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Preflight {
    checks: Vec<GateCheck>,
}

impl Preflight {
    fn all_ready(&self) -> bool {
        self.checks.iter().all(|check| check.ok)
    }

    fn first_failure(&self) -> Option<&GateCheck> {
        self.checks.iter().find(|check| !check.ok)
    }
}

fn is_flag_one(value: &Option<String>) -> bool {
    matches!(value.as_deref(), Some("1"))
}

/// Evaluates all explicit gates without touching Tor, SOCKS, control port, CEF, or the network.
/// `binary_is_executable` is passed in so the pure logic is testable without real files.
fn evaluate_preflight(env: &HarnessEnv, binary_is_executable: bool) -> Preflight {
    let mut checks = Vec::new();

    checks.push(GateCheck {
        label: "LTOR_RUN_TOR_RUNTIME_TESTS=1",
        ok: is_flag_one(&env.run_tor_runtime_tests),
        detail: format!(
            "value={}",
            env.run_tor_runtime_tests.as_deref().unwrap_or("<unset>")
        ),
    });

    checks.push(GateCheck {
        label: "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1",
        ok: is_flag_one(&env.live_spawn_execute),
        detail: format!(
            "value={}",
            env.live_spawn_execute.as_deref().unwrap_or("<unset>")
        ),
    });

    checks.push(GateCheck {
        label: "LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1 (human-attended)",
        ok: is_flag_one(&env.manual_validation_ack),
        detail: format!(
            "value={}",
            env.manual_validation_ack.as_deref().unwrap_or("<unset>")
        ),
    });

    let binary_set = env
        .tor_binary
        .as_deref()
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);
    checks.push(GateCheck {
        label: "LTOR_TOR_BINARY set, existing, and executable",
        ok: binary_set && binary_is_executable,
        detail: if binary_set {
            format!(
                "set={} executable={}",
                redact_path(env.tor_binary.as_deref()),
                binary_is_executable
            )
        } else {
            "value=<unset>".to_string()
        },
    });

    let data_dir_ok = env
        .tor_data_dir
        .as_deref()
        .map(|value| value.contains(REQUIRED_DATA_DIR_MARKER))
        .unwrap_or(false);
    checks.push(GateCheck {
        label: "LTOR_TOR_DATA_DIR set to approved temp path containing ltor-tor-runtime",
        ok: data_dir_ok,
        detail: format!(
            "contains_marker={} set={}",
            data_dir_ok,
            env.tor_data_dir.as_deref().map(|_| "yes").unwrap_or("no")
        ),
    });

    checks.push(GateCheck {
        label: "LTOR_TOR_SOCKS_HOST=127.0.0.1",
        ok: env.socks_host.as_deref() == Some(REQUIRED_SOCKS_HOST),
        detail: format!("value={}", env.socks_host.as_deref().unwrap_or("<unset>")),
    });

    checks.push(GateCheck {
        label: "LTOR_TOR_SOCKS_PORT=9050",
        ok: env.socks_port.as_deref() == Some(REQUIRED_SOCKS_PORT),
        detail: format!("value={}", env.socks_port.as_deref().unwrap_or("<unset>")),
    });

    checks.push(GateCheck {
        label: "LTOR_TOR_CONTROL_PORT unset",
        ok: env.control_port.is_none(),
        detail: format!("value={}", env.control_port.as_deref().unwrap_or("<unset>")),
    });

    checks.push(GateCheck {
        label:
            "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS unset (CEF proxy apply NOT PERFORMED)",
        ok: env.cef_proxy_apply_readiness.is_none(),
        detail: format!(
            "value={}",
            env.cef_proxy_apply_readiness
                .as_deref()
                .unwrap_or("<unset>")
        ),
    });

    Preflight { checks }
}

/// Redacts a filesystem path to its basename to avoid exposing raw private paths in diagnostics.
fn redact_path(path: Option<&str>) -> String {
    match path {
        Some(value) => Path::new(value)
            .file_name()
            .map(|name| format!(".../{}", name.to_string_lossy()))
            .unwrap_or_else(|| "<path>".to_string()),
        None => "<unset>".to_string(),
    }
}

#[cfg(unix)]
fn binary_is_executable(path: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let path = Path::new(path);
    match std::fs::metadata(path) {
        Ok(meta) => meta.is_file() && (meta.permissions().mode() & 0o111 != 0),
        Err(_) => false,
    }
}

#[cfg(not(unix))]
fn binary_is_executable(path: &str) -> bool {
    Path::new(path).is_file()
}

fn print_intro(mode: &str) {
    println!("==> L.T.O.R private-alpha gated live Tor spawn harness");
    println!("Mode: {mode}");
    println!();
    println!(
        "WARNING: experimental private-alpha prototype. Local-only, human-attended developer use."
    );
    println!("WARNING: this harness is never for CI and is not part of check-all.sh.");
    println!("WARNING: it does not guarantee anonymity, is not production ready, and is not a public release.");
    println!("WARNING: it does not launch the CEF app, does not apply CEF proxy settings, and does not unlock browsing.");
    println!("WARNING: it does not connect to Tor, query the control port, probe SOCKS, or run DNS/IP/WebRTC/leak tests.");
    println!("WARNING: the only spawn performed (in --execute, if every gate passes) is a fixed `tor --version` via the");
    println!("         existing gated implementation; it does not start the Tor network daemon.");
    println!();
}

fn print_preflight(preflight: &Preflight) {
    println!("Explicit gate preflight (env values shown; paths redacted to basename):");
    for check in &preflight.checks {
        let status = if check.ok { "OK  " } else { "MISS" };
        println!("  [{status}] {} ({})", check.label, check.detail);
    }
    println!();
}

fn run_plan() -> ExitCode {
    print_intro("plan (dry-run, CI-safe; attempt function NOT called)");
    let env = HarnessEnv::from_process_env();
    let binary_exec = env
        .tor_binary
        .as_deref()
        .map(binary_is_executable)
        .unwrap_or(false);
    let preflight = evaluate_preflight(&env, binary_exec);
    print_preflight(&preflight);

    if preflight.all_ready() {
        println!("All explicit gates satisfied. To perform the human-attended attempt, re-run with --execute.");
    } else {
        println!("Not all gates satisfied. Live spawn remains BLOCKED. No attempt was made.");
    }
    println!();
    println!("live_tor_launch_performed: false");
    println!("tor_bootstrap_confirmed: false");
    println!("cef_app_launched: false");
    println!("cef_proxy_apply_performed: false");
    println!("external_browsing_unlocked: false");
    println!("public_release: BLOCKED");
    ExitCode::SUCCESS
}

fn run_execute() -> ExitCode {
    print_intro("execute (human-attended, local-only; requires ALL explicit gates)");
    let env = HarnessEnv::from_process_env();
    let binary_exec = env
        .tor_binary
        .as_deref()
        .map(binary_is_executable)
        .unwrap_or(false);
    let preflight = evaluate_preflight(&env, binary_exec);
    print_preflight(&preflight);

    if let Some(failure) = preflight.first_failure() {
        eprintln!(
            "error: refusing to execute — explicit gate not satisfied: {} ({})",
            failure.label, failure.detail
        );
        eprintln!("Live spawn remains BLOCKED. No attempt was made.");
        return ExitCode::FAILURE;
    }

    // All harness preflight gates satisfied. Delegate to the existing gated implementation, which
    // enforces its own gates again and is the ONLY permitted Command::spawn caller for Tor.
    let request = PrivateAlphaLiveSpawnExecutionRequest {
        explicit_opt_in: true,
        manual_validation_acknowledged: true,
        developer_supplied_binary_path: env.tor_binary.clone(),
    };

    let result = attempt_private_alpha_live_spawn_execution_implementation(&request);

    println!("==> Gated live spawn attempt result");
    println!("attempted: {}", result.attempted);
    println!("execution_allowed: {}", result.execution_allowed);
    println!("execution_blocked: {}", result.execution_blocked);
    println!("blocked_reason: {}", result.blocked_reason);
    println!("message: {}", result.user_safe_message);
    println!("binary_executed: {}", result.binary_executed);
    println!("process_spawned: {}", result.process_spawned);
    println!("process_id_assigned: {}", result.process_id_assigned);
    println!("stdout_streamed: {}", result.stdout_streamed);
    println!("stderr_streamed: {}", result.stderr_streamed);
    println!("control_port_used: {}", result.control_port_used);
    println!("control_port_queried: {}", result.control_port_queried);
    println!("socks_port_probed: {}", result.socks_port_probed);
    println!(
        "cef_proxy_apply_performed: {}",
        result.cef_proxy_apply_performed
    );
    println!(
        "external_browsing_unlocked: {}",
        result.external_browsing_unlocked
    );
    println!();
    // Even a successful spawn only validated `tor --version`. It is NOT bootstrap evidence.
    println!("tor_bootstrap_confirmed: false");
    println!("cef_app_launched: false");
    println!("public_release: BLOCKED");

    if result.execution_blocked {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn usage() {
    println!("Usage: ltor-tor-manual-live-spawn [--plan|--execute|--help]");
    println!();
    println!("  --plan     Dry-run: print gate preflight only; never calls the attempt (default, CI-safe)");
    println!("  --execute  Human-attended local-only: refuse unless ALL gates set, then call the");
    println!(
        "             existing gated spawn implementation (fixed `tor --version`, null stdio)"
    );
    println!("  --help     Show this help");
    println!();
    println!("Required gates for --execute:");
    println!("  LTOR_RUN_TOR_RUNTIME_TESTS=1");
    println!("  LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1");
    println!("  LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1");
    println!(
        "  LTOR_TOR_BINARY=/absolute/path/to/developer/tor (existing, executable, not bundled)"
    );
    println!("  LTOR_TOR_DATA_DIR=/approved/temp/path/ltor-tor-runtime");
    println!("  LTOR_TOR_SOCKS_HOST=127.0.0.1");
    println!("  LTOR_TOR_SOCKS_PORT=9050");
    println!("  LTOR_TOR_CONTROL_PORT must be unset");
    println!("  LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS must be unset");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("--plan") => run_plan(),
        Some("--execute") => run_execute(),
        Some("--help") | Some("-h") => {
            usage();
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprintln!("error: unknown argument: {other}");
            usage();
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_gates_env() -> HarnessEnv {
        HarnessEnv {
            run_tor_runtime_tests: Some("1".to_string()),
            live_spawn_execute: Some("1".to_string()),
            manual_validation_ack: Some("1".to_string()),
            tor_binary: Some("/opt/homebrew/bin/tor".to_string()),
            tor_data_dir: Some("/tmp/ltor-tor-runtime-XXXX".to_string()),
            socks_host: Some("127.0.0.1".to_string()),
            socks_port: Some("9050".to_string()),
            control_port: None,
            cef_proxy_apply_readiness: None,
        }
    }

    #[test]
    fn default_env_is_blocked() {
        let env = HarnessEnv::default();
        let preflight = evaluate_preflight(&env, false);
        assert!(!preflight.all_ready());
        // The "must be set" gates all fail by default; the two "must be unset" gates pass, so at
        // least the seven positive gates must be reported missing.
        assert!(preflight.checks.iter().filter(|c| !c.ok).count() >= 7);
    }

    #[test]
    fn all_gates_present_is_ready() {
        let env = all_gates_env();
        let preflight = evaluate_preflight(&env, true);
        assert!(
            preflight.all_ready(),
            "expected ready, got {:?}",
            preflight.first_failure()
        );
    }

    #[test]
    fn missing_manual_validation_ack_is_rejected() {
        let mut env = all_gates_env();
        env.manual_validation_ack = None;
        let preflight = evaluate_preflight(&env, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .first_failure()
            .unwrap()
            .label
            .contains("MANUAL_VALIDATION_ACKNOWLEDGED"));
    }

    #[test]
    fn control_port_set_is_rejected() {
        let mut env = all_gates_env();
        env.control_port = Some("9051".to_string());
        let preflight = evaluate_preflight(&env, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("CONTROL_PORT") && !c.ok));
    }

    #[test]
    fn cef_proxy_apply_readiness_set_is_rejected() {
        let mut env = all_gates_env();
        env.cef_proxy_apply_readiness = Some("1".to_string());
        let preflight = evaluate_preflight(&env, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("CEF_TOR_PROXY_APPLY") && !c.ok));
    }

    #[test]
    fn non_executable_binary_is_rejected() {
        let env = all_gates_env();
        let preflight = evaluate_preflight(&env, false);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("LTOR_TOR_BINARY") && !c.ok));
    }

    #[test]
    fn data_dir_without_marker_is_rejected() {
        let mut env = all_gates_env();
        env.tor_data_dir = Some("/tmp/some-other-dir".to_string());
        let preflight = evaluate_preflight(&env, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("LTOR_TOR_DATA_DIR") && !c.ok));
    }

    #[test]
    fn wrong_socks_host_is_rejected() {
        let mut env = all_gates_env();
        env.socks_host = Some("0.0.0.0".to_string());
        let preflight = evaluate_preflight(&env, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("SOCKS_HOST") && !c.ok));
    }

    #[test]
    fn paths_are_redacted_to_basename() {
        let redacted = redact_path(Some("/Users/dev/secret/tor"));
        assert_eq!(redacted, ".../tor");
        assert!(!redacted.contains("secret"));
    }
}
