//! Passive Tor binary and configuration detection (no spawn, no network).
//!
//! Inspects environment variables and local filesystem paths only. Does **not**
//! launch Tor, connect to Tor, or make external network calls.

use ltor_core::{
    DEFAULT_TOR_DETECTION_LAUNCHES_PROCESS, DEFAULT_TOR_DETECTION_MAKES_NETWORK_CALLS,
    DEFAULT_TOR_DETECTION_MODE,
};

use crate::runtime::{
    safe_tor_binary_path_label, tor_control_port_from_env, tor_socks_host_from_env,
    tor_socks_port_from_env, TorRuntimeEnvConfig, SOCKS_HOST_ENV_VAR, SOCKS_PORT_ENV_VAR,
};

/// Passive Tor detection mode — filesystem/env inspection only.
pub const DETECTION_MODE_PASSIVE_ONLY: &str = "passive_only";

/// Tor configuration source label for diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorConfigSource {
    None,
    DefaultPolicy,
    Environment,
}

impl TorConfigSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::DefaultPolicy => "default_policy",
            Self::Environment => "env",
        }
    }
}

/// Passive Tor binary/configuration detection diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorDetectionDiagnostics {
    pub tor_binary_configured: bool,
    pub tor_binary_path_label: &'static str,
    pub tor_binary_detected: bool,
    pub tor_config_source: TorConfigSource,
    pub tor_socks_endpoint_configured: bool,
    pub tor_control_port_configured: bool,
    pub tor_detection_mode: &'static str,
    pub tor_detection_launches_process: bool,
    pub tor_detection_makes_network_calls: bool,
    pub tor_browsing_enabled: bool,
    pub socks_host: String,
    pub socks_port: u16,
    pub socks_endpoint: String,
    pub control_port: Option<u16>,
}

impl TorDetectionDiagnostics {
    pub fn passive_defaults() -> Self {
        detect_passive_tor_configuration()
    }

    pub fn does_not_launch_or_connect(&self) -> bool {
        !self.tor_detection_launches_process
            && !self.tor_detection_makes_network_calls
            && !self.tor_browsing_enabled
            && self.tor_detection_mode == DETECTION_MODE_PASSIVE_ONLY
    }

    pub fn does_not_claim_bootstrap_or_anonymity(&self) -> bool {
        !self.tor_browsing_enabled
    }
}

/// Passive detection from environment and local filesystem only (no Tor spawn).
pub fn detect_passive_tor_configuration() -> TorDetectionDiagnostics {
    let env = TorRuntimeEnvConfig::from_env();
    let binary_label = safe_tor_binary_path_label(&env);
    let binary_configured = env.binary_path.is_some();
    let binary_detected = binary_label == "detected";

    let socks_host_env_set = std::env::var(SOCKS_HOST_ENV_VAR).is_ok();
    let socks_port_env_set = std::env::var(SOCKS_PORT_ENV_VAR).is_ok();
    let control_port = tor_control_port_from_env();
    let control_port_env_set = control_port.is_some();

    let config_source =
        if binary_configured || socks_host_env_set || socks_port_env_set || control_port_env_set {
            TorConfigSource::Environment
        } else {
            TorConfigSource::DefaultPolicy
        };

    let socks_host = tor_socks_host_from_env();
    let socks_port = tor_socks_port_from_env();
    let socks_endpoint = format!("{socks_host}:{socks_port}");

    TorDetectionDiagnostics {
        tor_binary_configured: binary_configured,
        tor_binary_path_label: binary_label,
        tor_binary_detected: binary_detected,
        tor_config_source: config_source,
        tor_socks_endpoint_configured: true,
        tor_control_port_configured: control_port_env_set,
        tor_detection_mode: DEFAULT_TOR_DETECTION_MODE,
        tor_detection_launches_process: DEFAULT_TOR_DETECTION_LAUNCHES_PROCESS,
        tor_detection_makes_network_calls: DEFAULT_TOR_DETECTION_MAKES_NETWORK_CALLS,
        tor_browsing_enabled: false,
        socks_host,
        socks_port,
        socks_endpoint,
        control_port,
    }
}

/// Returns true when `LTOR_TOR_BINARY` points at a regular file (passive stat only).
pub fn tor_binary_file_detected_passively() -> bool {
    detect_passive_tor_configuration().tor_binary_detected
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    fn env_test_lock() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    #[test]
    fn passive_defaults_do_not_launch_or_connect() {
        let diagnostics = TorDetectionDiagnostics::passive_defaults();
        assert!(diagnostics.does_not_launch_or_connect());
        assert!(diagnostics.does_not_claim_bootstrap_or_anonymity());
        assert_eq!(diagnostics.tor_detection_mode, "passive_only");
        assert!(!diagnostics.tor_browsing_enabled);
    }

    #[test]
    fn default_socks_endpoint_uses_policy_defaults_when_env_unset() {
        use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};

        if std::env::var(SOCKS_HOST_ENV_VAR).is_ok() || std::env::var(SOCKS_PORT_ENV_VAR).is_ok() {
            return;
        }

        let diagnostics = detect_passive_tor_configuration();
        assert!(diagnostics.tor_socks_endpoint_configured);
        assert_eq!(diagnostics.socks_host, DEFAULT_TOR_SOCKS_HOST);
        assert_eq!(diagnostics.socks_port, DEFAULT_TOR_SOCKS_PORT);
        assert_eq!(diagnostics.socks_endpoint, "127.0.0.1:9050");
    }

    #[test]
    fn missing_binary_path_label_when_unconfigured() {
        use crate::runtime::BINARY_ENV_VAR;

        if std::env::var(BINARY_ENV_VAR).is_ok() {
            return;
        }

        let diagnostics = detect_passive_tor_configuration();
        assert!(!diagnostics.tor_binary_configured);
        assert!(!diagnostics.tor_binary_detected);
        assert_eq!(diagnostics.tor_binary_path_label, "not_configured");
    }

    #[test]
    fn configured_missing_binary_label_without_path_leak() {
        use crate::runtime::BINARY_ENV_VAR;

        let _lock = env_test_lock();
        let original = std::env::var(BINARY_ENV_VAR).ok();
        let path = format!("/tmp/ltor-tor-detection-missing-{}", std::process::id());
        std::env::set_var(BINARY_ENV_VAR, &path);
        let diagnostics = detect_passive_tor_configuration();
        match original {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }

        assert!(diagnostics.tor_binary_configured);
        assert!(!diagnostics.tor_binary_detected);
        assert_eq!(diagnostics.tor_binary_path_label, "configured_missing");
        assert!(!diagnostics.tor_binary_path_label.contains('/'));
    }

    #[test]
    fn detected_binary_when_file_exists() {
        use crate::runtime::BINARY_ENV_VAR;

        let _lock = env_test_lock();
        let original = std::env::var(BINARY_ENV_VAR).ok();
        let temp =
            std::env::temp_dir().join(format!("ltor-tor-detection-present-{}", std::process::id()));
        std::fs::write(&temp, b"").expect("temp file");
        std::env::set_var(BINARY_ENV_VAR, temp.to_string_lossy().as_ref());
        let diagnostics = detect_passive_tor_configuration();
        match original {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
        let _ = std::fs::remove_file(temp);

        assert!(diagnostics.tor_binary_configured);
        assert!(diagnostics.tor_binary_detected);
        assert_eq!(diagnostics.tor_binary_path_label, "detected");
        assert_eq!(diagnostics.tor_config_source, TorConfigSource::Environment);
    }

    #[test]
    fn control_port_configured_only_when_env_set() {
        use crate::runtime::CONTROL_PORT_ENV_VAR;

        let _lock = env_test_lock();
        let original = std::env::var(CONTROL_PORT_ENV_VAR).ok();
        std::env::remove_var(CONTROL_PORT_ENV_VAR);
        let diagnostics = detect_passive_tor_configuration();
        match original {
            Some(value) => std::env::set_var(CONTROL_PORT_ENV_VAR, value),
            None => std::env::remove_var(CONTROL_PORT_ENV_VAR),
        }

        assert!(!diagnostics.tor_control_port_configured);
        assert!(diagnostics.control_port.is_none());
    }

    #[test]
    fn control_port_parsed_from_env_when_set() {
        use crate::runtime::CONTROL_PORT_ENV_VAR;

        let _lock = env_test_lock();
        let original = std::env::var(CONTROL_PORT_ENV_VAR).ok();
        std::env::set_var(CONTROL_PORT_ENV_VAR, "9051");
        let diagnostics = detect_passive_tor_configuration();
        if let Some(value) = original {
            std::env::set_var(CONTROL_PORT_ENV_VAR, value);
        } else {
            std::env::remove_var(CONTROL_PORT_ENV_VAR);
        }

        assert!(diagnostics.tor_control_port_configured);
        assert_eq!(diagnostics.control_port, Some(9051));
    }

    #[test]
    fn path_label_never_contains_raw_path() {
        use crate::runtime::BINARY_ENV_VAR;

        let _lock = env_test_lock();
        let original = std::env::var(BINARY_ENV_VAR).ok();
        let path = "/tmp/ltor-tor-detection-label-test";
        std::env::set_var(BINARY_ENV_VAR, path);
        let diagnostics = detect_passive_tor_configuration();
        match original {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }

        assert!(!diagnostics
            .tor_binary_path_label
            .contains("ltor-tor-detection"));
    }
}
