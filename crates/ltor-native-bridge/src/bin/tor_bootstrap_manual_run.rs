//! Private-alpha gated Tor bootstrap daemon live-run command harness (local-only).
//!
//! Repo-supported entrypoint for a human-attended Tor **network daemon** bootstrap run.
//! Plan mode never spawns Tor. Execute mode delegates to the gated live-run execution scaffold
//! (compiled out of test builds; unreachable without every gate). This binary never applies CEF
//! proxy settings, never launches the CEF app, never probes SOCKS, never queries the control port,
//! never connects, and never unlocks browsing.
//!
//! `--plan` evaluates gates and the fixed daemon argv shape without live execution (CI-safe).
//! `--execute` refuses in CI and when gates are missing; when all gates pass in a non-test local
//! build it may start the fixed Tor daemon argv behind bounded observation/shutdown/cleanup.

use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ltor_tor::{
    attempt_private_alpha_tor_bootstrap_live_run_command_execute,
    data_dir_contains_approved_marker, evaluate_private_alpha_tor_bootstrap_live_run_command_plan,
    socks_host_is_required_loopback, socks_port_is_required,
    PrivateAlphaTorBootstrapLiveRunCommandRequest,
};

#[cfg(test)]
const REQUIRED_SOCKS_HOST: &str = "127.0.0.1";
#[cfg(test)]
const REQUIRED_SOCKS_PORT: &str = "9050";

#[derive(Debug, Clone, Default)]
struct HarnessEnv {
    run_tor_runtime_tests: Option<String>,
    live_spawn_execute: Option<String>,
    manual_validation_ack: Option<String>,
    bootstrap_attempt: Option<String>,
    live_enable: Option<String>,
    tor_binary: Option<String>,
    tor_data_dir: Option<String>,
    socks_host: Option<String>,
    socks_port: Option<String>,
    control_port: Option<String>,
    cef_proxy_apply_readiness: Option<String>,
    ci: Option<String>,
}

impl HarnessEnv {
    fn from_process_env() -> Self {
        let read = |key: &str| env::var(key).ok().filter(|value| !value.is_empty());
        Self {
            run_tor_runtime_tests: read("LTOR_RUN_TOR_RUNTIME_TESTS"),
            live_spawn_execute: read("LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE"),
            manual_validation_ack: read("LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED"),
            bootstrap_attempt: read("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT"),
            live_enable: read("LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE"),
            tor_binary: read("LTOR_TOR_BINARY"),
            tor_data_dir: read("LTOR_TOR_DATA_DIR"),
            socks_host: read("LTOR_TOR_SOCKS_HOST"),
            socks_port: read("LTOR_TOR_SOCKS_PORT"),
            control_port: read("LTOR_TOR_CONTROL_PORT"),
            cef_proxy_apply_readiness: read("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS"),
            ci: read("CI"),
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
    #[cfg(test)]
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

fn repo_root_from_manifest() -> Option<PathBuf> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest_dir.parent()?.parent().map(Path::to_path_buf)
}

fn binary_is_non_bundled(path: &str) -> bool {
    let candidate = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    let Some(repo_root) = repo_root_from_manifest() else {
        return true;
    };
    let repo_root = std::fs::canonicalize(&repo_root).unwrap_or(repo_root);
    !candidate.starts_with(repo_root)
}

fn data_dir_is_approved_temp_runtime_path(data_dir: &str) -> bool {
    let path = Path::new(data_dir);
    let path_label = path.to_string_lossy();
    data_dir_contains_approved_marker(data_dir)
        && (path.starts_with(env::temp_dir())
            || path_label.starts_with("/tmp/")
            || path_label.starts_with("/private/tmp/"))
}

fn evaluate_preflight(
    env: &HarnessEnv,
    binary_is_exec: bool,
    binary_non_bundled: bool,
) -> Preflight {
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
    checks.push(GateCheck {
        label: "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1",
        ok: is_flag_one(&env.bootstrap_attempt),
        detail: format!(
            "value={}",
            env.bootstrap_attempt.as_deref().unwrap_or("<unset>")
        ),
    });
    checks.push(GateCheck {
        label: "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1",
        ok: is_flag_one(&env.live_enable),
        detail: format!("value={}", env.live_enable.as_deref().unwrap_or("<unset>")),
    });

    let binary_set = env
        .tor_binary
        .as_deref()
        .map(|value| !value.trim().is_empty())
        .unwrap_or(false);
    checks.push(GateCheck {
        label: "LTOR_TOR_BINARY set, existing, executable, and non-bundled",
        ok: binary_set && binary_is_exec && binary_non_bundled,
        detail: if binary_set {
            format!(
                "set={} executable={} non_bundled={}",
                redact_path(env.tor_binary.as_deref()),
                binary_is_exec,
                binary_non_bundled
            )
        } else {
            "value=<unset>".to_string()
        },
    });

    let data_dir_ok = env
        .tor_data_dir
        .as_deref()
        .map(data_dir_is_approved_temp_runtime_path)
        .unwrap_or(false);
    checks.push(GateCheck {
        label: "LTOR_TOR_DATA_DIR approved temp path containing ltor-tor-runtime",
        ok: data_dir_ok,
        detail: format!(
            "contains_marker={} set={}",
            data_dir_ok,
            env.tor_data_dir.as_deref().map(|_| "yes").unwrap_or("no")
        ),
    });
    checks.push(GateCheck {
        label: "LTOR_TOR_SOCKS_HOST=127.0.0.1",
        ok: env
            .socks_host
            .as_deref()
            .map(socks_host_is_required_loopback)
            .unwrap_or(false),
        detail: format!("value={}", env.socks_host.as_deref().unwrap_or("<unset>")),
    });
    checks.push(GateCheck {
        label: "LTOR_TOR_SOCKS_PORT=9050",
        ok: env
            .socks_port
            .as_deref()
            .map(socks_port_is_required)
            .unwrap_or(false),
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
    checks.push(GateCheck {
        label: "CI unset (local-only human-attended)",
        ok: env.ci.is_none(),
        detail: format!("value={}", env.ci.as_deref().unwrap_or("<unset>")),
    });

    Preflight { checks }
}

fn request_from_env(
    env: &HarnessEnv,
    binary_is_exec: bool,
    binary_non_bundled: bool,
) -> PrivateAlphaTorBootstrapLiveRunCommandRequest {
    let data_dir = env.tor_data_dir.clone().unwrap_or_default();
    PrivateAlphaTorBootstrapLiveRunCommandRequest {
        explicit_opt_in: is_flag_one(&env.run_tor_runtime_tests),
        live_spawn_execute: is_flag_one(&env.live_spawn_execute),
        bootstrap_attempt_gate: is_flag_one(&env.bootstrap_attempt),
        manual_validation_acknowledged: is_flag_one(&env.manual_validation_ack),
        live_enable_gate: is_flag_one(&env.live_enable),
        ci_environment: env.ci.is_some(),
        developer_binary_configured: env
            .tor_binary
            .as_deref()
            .map(|value| !value.trim().is_empty())
            .unwrap_or(false)
            && binary_is_exec
            && binary_non_bundled,
        data_dir_contains_ltor_tor_runtime: data_dir_is_approved_temp_runtime_path(&data_dir),
        socks_host_is_loopback: env
            .socks_host
            .as_deref()
            .map(socks_host_is_required_loopback)
            .unwrap_or(false),
        socks_port_is_9050: env
            .socks_port
            .as_deref()
            .map(socks_port_is_required)
            .unwrap_or(false),
        control_port_unset: env.control_port.is_none(),
        cef_proxy_apply_env_unset: env.cef_proxy_apply_readiness.is_none(),
        owned_child_process_handle_modeled: true,
        data_dir_path_synthetic: data_dir,
        developer_binary_path: env.tor_binary.clone(),
    }
}

fn print_intro(mode: &str) {
    println!("==> L.T.O.R private-alpha Tor bootstrap live-run command harness");
    println!("Mode: {mode}");
    println!();
    println!(
        "WARNING: experimental private-alpha prototype. Local-only, human-attended developer use."
    );
    println!("WARNING: this harness is never for CI and is not part of check-all.sh.");
    println!("WARNING: it does not guarantee anonymity, is not production ready, and is not a public release.");
    println!("WARNING: it does not launch the CEF app, does not apply CEF proxy settings, and does not unlock browsing.");
    println!("WARNING: it does not connect to Tor, query the control port, probe SOCKS, or run DNS/IP/WebRTC/leak tests.");
    println!("WARNING: fixed daemon argv only: $LTOR_TOR_BINARY --DataDirectory \"$LTOR_TOR_DATA_DIR\" --SocksPort \"127.0.0.1:9050\"");
    println!("WARNING: no shell execution, no arbitrary extra args, no control-port arg.");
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

fn print_result(result: &ltor_tor::TorRuntimePrivateAlphaTorBootstrapLiveRunCommandResult) {
    println!("==> Bootstrap live-run command evaluation");
    println!("command_state: {}", result.command_state.as_str());
    println!("scaffold_state: {}", result.scaffold_state.as_str());
    println!("decision: {}", result.decision.as_str());
    println!("reason_code: {}", result.reason_code);
    println!("message: {}", result.user_safe_message);
    println!("live_command_planned: {}", result.live_command_planned);
    println!("live_enable_ready: {}", result.live_enable_ready);
    println!("execute_attempted: {}", result.execute_attempted);
    println!(
        "live_daemon_execution_implemented: {}",
        result.live_daemon_execution_implemented
    );
    println!("daemon_start_attempted: {}", result.daemon_start_attempted);
    println!("live_bootstrap_started: {}", result.live_bootstrap_started);
    println!(
        "live_bootstrap_executed: {}",
        result.live_bootstrap_executed
    );
    println!(
        "bootstrap_progress_observed: {}",
        result.bootstrap_progress_observed
    );
    if let Some(category) = result.execution_result_category {
        println!("execution_result_category: {category}");
    }
    println!("control_port_used: {}", result.control_port_used);
    println!("socks_port_probed: {}", result.socks_port_probed);
    println!(
        "cef_proxy_apply_performed: {}",
        result.cef_proxy_apply_performed
    );
    println!(
        "external_browsing_unlocked: {}",
        result.external_browsing_unlocked
    );
    println!("planned_argv_shape: $LTOR_TOR_BINARY --DataDirectory \"$LTOR_TOR_DATA_DIR\" --SocksPort \"127.0.0.1:9050\"");
    println!();
    println!("tor_bootstrap_confirmed: false");
    println!("cef_app_launched: false");
    println!("public_release: BLOCKED");
}

fn run_plan() -> ExitCode {
    print_intro("plan (dry-run; no Tor daemon start; CI-safe)");
    let env = HarnessEnv::from_process_env();
    let binary_exec = env
        .tor_binary
        .as_deref()
        .map(binary_is_executable)
        .unwrap_or(false);
    let binary_non_bundled = env
        .tor_binary
        .as_deref()
        .map(binary_is_non_bundled)
        .unwrap_or(false);
    let preflight = evaluate_preflight(&env, binary_exec, binary_non_bundled);
    print_preflight(&preflight);

    let result = evaluate_private_alpha_tor_bootstrap_live_run_command_plan(&request_from_env(
        &env,
        binary_exec,
        binary_non_bundled,
    ));
    print_result(&result);

    if result.live_command_planned {
        println!(
            "All gates and live-enable composition satisfied. Fixed daemon command is planned."
        );
        println!(
            "Execute mode delegates to the gated live-run execution scaffold (human-attended only)."
        );
        println!(
            "Tor bootstrap remains NOT CONFIRMED until a human-attended live run records evidence."
        );
    } else {
        println!("Bootstrap live-run command remains BLOCKED. No daemon start was attempted.");
    }
    ExitCode::SUCCESS
}

fn run_execute() -> ExitCode {
    print_intro("execute (human-attended, local-only; requires ALL explicit gates)");
    let env = HarnessEnv::from_process_env();

    if env.ci.is_some() {
        eprintln!("error: --execute is local-only and must never run in CI.");
        return ExitCode::FAILURE;
    }

    let binary_exec = env
        .tor_binary
        .as_deref()
        .map(binary_is_executable)
        .unwrap_or(false);
    let binary_non_bundled = env
        .tor_binary
        .as_deref()
        .map(binary_is_non_bundled)
        .unwrap_or(false);
    let preflight = evaluate_preflight(&env, binary_exec, binary_non_bundled);
    print_preflight(&preflight);

    if let Some(failure) = preflight.first_failure() {
        eprintln!(
            "error: refusing to execute — explicit gate not satisfied: {} ({})",
            failure.label, failure.detail
        );
        eprintln!("Bootstrap live-run remains BLOCKED. No daemon start was attempted.");
        return ExitCode::FAILURE;
    }

    let result = attempt_private_alpha_tor_bootstrap_live_run_command_execute(&request_from_env(
        &env,
        binary_exec,
        binary_non_bundled,
    ));
    print_result(&result);

    if result.reason_code == "live_daemon_execution_compiled_out_of_test_builds" {
        eprintln!(
            "Bootstrap live-run execute path reached the execution scaffold, but live daemon execution is compiled out of test builds."
        );
        ExitCode::FAILURE
    } else if result.bootstrap_progress_observed
        && result.execution_result_category == Some("pass_limited_bootstrap_observed")
    {
        println!(
            "Limited sanitized bootstrap progress observed. SOCKS/control/CEF/browsing remain unconfirmed/unused."
        );
        println!(
            "Tor bootstrap remains NOT fully CONFIRMED. Record evidence on the next record branch."
        );
        ExitCode::SUCCESS
    } else if result.daemon_start_attempted {
        eprintln!(
            "Bootstrap live-run execute attempted daemon start; see reason_code/category above. Tor bootstrap remains NOT CONFIRMED."
        );
        ExitCode::FAILURE
    } else if result.live_command_planned && !result.daemon_start_attempted {
        ExitCode::FAILURE
    } else {
        ExitCode::FAILURE
    }
}

fn usage() {
    println!("Usage: ltor-tor-bootstrap-manual-run [--plan|--execute|--help]");
    println!();
    println!("  --plan     Dry-run: evaluate gates and fixed daemon argv; never starts Tor (default, CI-safe)");
    println!(
        "  --execute  Human-attended local-only: refuse unless ALL gates set; then runs the gated bounded live-run execution scaffold"
    );
    println!("             (fixed argv only; no SOCKS/control/CEF)");
    println!("  --help     Show this help");
    println!();
    println!("Required gates for --execute:");
    println!("  LTOR_RUN_TOR_RUNTIME_TESTS=1");
    println!("  LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE=1");
    println!("  LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED=1");
    println!("  LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT=1");
    println!("  LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE=1");
    println!(
        "  LTOR_TOR_BINARY=/absolute/path/to/developer/tor (existing, executable, not bundled)"
    );
    println!("  LTOR_TOR_DATA_DIR=/approved/temp/path/ltor-tor-runtime");
    println!("  LTOR_TOR_SOCKS_HOST=127.0.0.1");
    println!("  LTOR_TOR_SOCKS_PORT=9050");
    println!("  LTOR_TOR_CONTROL_PORT must be unset");
    println!("  LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS must be unset");
    println!("  CI must be unset");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => run_plan(),
        [arg] if arg == "--plan" => run_plan(),
        [arg] if arg == "--execute" => run_execute(),
        [arg] if arg == "--help" || arg == "-h" => {
            usage();
            ExitCode::SUCCESS
        }
        [arg, ..] if arg == "--plan" || arg == "--execute" => {
            eprintln!("error: extra arguments are not accepted for {arg}");
            usage();
            ExitCode::FAILURE
        }
        [other, ..] => {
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
            bootstrap_attempt: Some("1".to_string()),
            live_enable: Some("1".to_string()),
            tor_binary: Some("/opt/homebrew/bin/tor".to_string()),
            tor_data_dir: Some("/tmp/ltor-tor-runtime-XXXX".to_string()),
            socks_host: Some(REQUIRED_SOCKS_HOST.to_string()),
            socks_port: Some(REQUIRED_SOCKS_PORT.to_string()),
            control_port: None,
            cef_proxy_apply_readiness: None,
            ci: None,
        }
    }

    #[test]
    fn default_env_is_blocked() {
        let env = HarnessEnv::default();
        let preflight = evaluate_preflight(&env, false, false);
        assert!(!preflight.all_ready());
        assert_eq!(
            preflight.first_failure().map(|check| check.label),
            Some("LTOR_RUN_TOR_RUNTIME_TESTS=1")
        );
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("LTOR_TOR_BINARY") && !c.ok));
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("LTOR_TOR_DATA_DIR") && !c.ok));
    }

    #[test]
    fn all_gates_present_is_ready() {
        let env = all_gates_env();
        let preflight = evaluate_preflight(&env, true, true);
        assert!(preflight.all_ready());
    }

    #[test]
    fn ci_set_blocks_execute_preflight() {
        let mut env = all_gates_env();
        env.ci = Some("true".to_string());
        let preflight = evaluate_preflight(&env, true, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("CI unset") && !c.ok));
    }

    #[test]
    fn missing_live_enable_blocks() {
        let mut env = all_gates_env();
        env.live_enable = None;
        let preflight = evaluate_preflight(&env, true, true);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("BOOTSTRAP_LIVE_ENABLE") && !c.ok));
    }

    #[test]
    fn repo_path_binary_is_rejected_as_bundled() {
        let path_inside_repo = format!("{}/fake-tor", env!("CARGO_MANIFEST_DIR"));
        assert!(!binary_is_non_bundled(&path_inside_repo));

        let mut env = all_gates_env();
        env.tor_binary = Some(path_inside_repo);
        let preflight = evaluate_preflight(&env, true, false);
        assert!(!preflight.all_ready());
        assert!(preflight
            .checks
            .iter()
            .any(|c| c.label.contains("LTOR_TOR_BINARY") && !c.ok));
    }
}
