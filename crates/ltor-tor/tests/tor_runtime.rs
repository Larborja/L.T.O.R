//! Optional Tor runtime launch integration tests (disabled by default).

use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};
use ltor_tor::runtime::{
    attempt_runtime_launch_scaffold, build_launch_plan, skip_reason_for_disabled_tor_runtime_tests,
    tor_binary_exists_at_configured_path, tor_runtime_tests_enabled, TorRuntimeEnvConfig,
    TorRuntimeError, TorRuntimeLaunchPhase, ENABLE_ENV_VAR, RUNTIME_LAUNCH_MODE,
};

fn skip_unless_tor_runtime_enabled() -> bool {
    if tor_runtime_tests_enabled() {
        return true;
    }

    eprintln!("SKIP: {}", skip_reason_for_disabled_tor_runtime_tests());
    false
}

#[test]
fn optional_runtime_tests_skip_without_explicit_opt_in() {
    if std::env::var(ENABLE_ENV_VAR).is_ok() {
        return;
    }

    assert!(!tor_runtime_tests_enabled());
}

#[test]
fn runtime_launch_mode_is_documented_placeholder() {
    assert_eq!(RUNTIME_LAUNCH_MODE, "explicit_opt_in_placeholder");
}

#[test]
fn disabled_plan_available_without_opt_in() {
    let plan = build_launch_plan(&TorRuntimeEnvConfig {
        launch_opt_in: false,
        binary_path: None,
        socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
        socks_port: DEFAULT_TOR_SOCKS_PORT,
        data_dir: None,
    })
    .expect("disabled plan should always succeed");

    assert_eq!(plan.phase, TorRuntimeLaunchPhase::Disabled);
    assert!(!plan.launch_requested);
    assert!(plan.process_id.is_none());
    assert!(plan.does_not_claim_guaranteed_anonymity());
}

#[test]
fn opt_in_without_binary_returns_safe_error() {
    if !tor_runtime_tests_enabled() {
        let error = build_launch_plan(&TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: None,
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        })
        .expect_err("opt-in requires binary");

        assert_eq!(error, TorRuntimeError::MissingBinaryPath);
        assert!(error.does_not_leak_absolute_paths());
        return;
    }

    if std::env::var("LTOR_TOR_BINARY").is_ok() {
        return;
    }

    let error = attempt_runtime_launch_scaffold().expect_err("binary path required");
    assert_eq!(error, TorRuntimeError::MissingBinaryPath);
}

#[test]
fn configured_binary_launch_plan_when_enabled() {
    if !skip_unless_tor_runtime_enabled() {
        return;
    }

    let binary = match std::env::var("LTOR_TOR_BINARY") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!(
                "SKIP: {ENABLE_ENV_VAR}=1 but LTOR_TOR_BINARY is unset; \
                 set LTOR_TOR_BINARY to a local Tor binary path."
            );
            return;
        }
    };

    if !tor_binary_exists_at_configured_path() {
        let error = attempt_runtime_launch_scaffold().expect_err("binary must exist");
        assert_eq!(error, TorRuntimeError::BinaryNotFound);
        return;
    }

    let plan = attempt_runtime_launch_scaffold().expect("launch plan should succeed");
    assert!(plan.launch_requested);
    assert!(plan.binary_detected);
    assert_eq!(plan.phase, TorRuntimeLaunchPhase::Starting);
    assert!(plan.process_id.is_none(), "scaffold must not spawn Tor yet");
    assert!(plan.does_not_claim_guaranteed_anonymity());
    assert!(plan.user_message.contains("placeholder"));
    assert_eq!(plan.socks_endpoint.split(':').next(), Some("127.0.0.1"));
    let _ = binary;
}
