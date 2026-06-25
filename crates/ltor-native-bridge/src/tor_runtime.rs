use std::fs;
use std::path::{Path, PathBuf};

use ltor_tor::runtime::{
    build_launch_plan, safe_tor_binary_path_label, tor_spawn_enabled, TorRuntimeEnvConfig,
    TorRuntimeError, TorRuntimeLaunchPhase, TorRuntimeLaunchPlan, RUNTIME_LAUNCH_MODE,
};
use ltor_tor::TorBootstrapStatus;
use serde::{Deserialize, Serialize};

use crate::{
    repo_root_from_manifest, safe_path_label, wire_local_tor_readiness, NativeBridgeError,
};

pub const DEFAULT_TOR_RUNTIME_SUMMARY_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/tor_runtime_summary.json";

/// Stable Tor runtime planning summary exposed to the native desktop shell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeTorRuntimeSummary {
    pub runtime_enabled_by_env: bool,
    pub tor_binary_configured: bool,
    #[serde(default)]
    pub tor_binary_detected: bool,
    #[serde(default = "default_tor_binary_path_label")]
    pub tor_binary_path_label: String,
    pub socks_host: String,
    pub socks_port: u16,
    #[serde(default)]
    pub socks_endpoint: String,
    #[serde(default = "default_launch_mode")]
    pub launch_mode: String,
    pub launch_phase: String,
    pub bootstrap_status: String,
    pub process_id_present: bool,
    #[serde(default)]
    pub tor_spawn_enabled: bool,
    #[serde(default)]
    pub data_dir_configured: bool,
    pub user_safe_message: String,
    pub internal_reason_code: String,
    pub no_guaranteed_anonymity_claim: bool,
    pub bridge_mode: String,
}

fn default_tor_binary_path_label() -> String {
    "not_configured".to_string()
}

fn default_launch_mode() -> String {
    RUNTIME_LAUNCH_MODE.to_string()
}

impl NativeTorRuntimeSummary {
    pub fn from_runtime_config(config: &TorRuntimeEnvConfig) -> Self {
        match build_launch_plan(config) {
            Ok(plan) => Self::from_launch_plan(config, &plan),
            Err(error) => Self::from_runtime_error(config, &error),
        }
    }

    pub fn from_current_env() -> Self {
        Self::from_runtime_config(&TorRuntimeEnvConfig::from_env())
    }

    pub fn default_placeholder_summary() -> Self {
        Self::from_runtime_config(&TorRuntimeEnvConfig {
            launch_opt_in: false,
            binary_path: None,
            socks_host: ltor_core::DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: ltor_core::DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        })
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn write_json_file(path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        Self::from_current_env().write_to_path(path)
    }

    pub fn write_to_path(&self, path: impl AsRef<Path>) -> Result<(), NativeBridgeError> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                NativeBridgeError::write_failed(safe_path_label(path), error.to_string())
            })?;
        }

        fs::write(path, self.to_json_pretty()?).map_err(|error| {
            NativeBridgeError::write_failed(safe_path_label(path), error.to_string())
        })
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        self.no_guaranteed_anonymity_claim
    }

    pub fn does_not_leak_absolute_paths(&self) -> bool {
        !self.user_safe_message.contains('/') && !self.tor_binary_path_label.contains('/')
    }

    /// Human-readable local Tor runtime demo report for developer scripts.
    pub fn format_local_demo_report(&self) -> String {
        let mut output = String::new();
        output.push_str("L.T.O.R local-only Tor runtime demo\n");
        output.push_str("Experimental prototype — does not guarantee anonymity.\n");
        output.push_str("Developer check only — not a guarantee of anonymous browsing.\n\n");

        output.push_str("== Opt-in ==\n");
        output.push_str(&format!(
            "  runtime_enabled_by_env: {}\n",
            self.runtime_enabled_by_env
        ));
        output.push_str(&format!(
            "  tor_spawn_enabled: {}\n",
            self.tor_spawn_enabled
        ));
        output.push_str("  note: Tor is never spawned by this scaffold\n\n");

        output.push_str("== Tor binary ==\n");
        output.push_str(&format!(
            "  tor_binary_configured: {}\n",
            self.tor_binary_configured
        ));
        output.push_str(&format!(
            "  tor_binary_detected: {}\n",
            self.tor_binary_detected
        ));
        output.push_str(&format!(
            "  tor_binary_path_label: {}\n\n",
            self.tor_binary_path_label
        ));

        output.push_str("== SOCKS endpoint ==\n");
        output.push_str(&format!("  socks_endpoint: {}\n", self.socks_endpoint));
        output.push_str(&format!(
            "  socks_host: {}  socks_port: {}\n\n",
            self.socks_host, self.socks_port
        ));

        output.push_str("== Runtime planning ==\n");
        output.push_str(&format!("  launch_mode: {}\n", self.launch_mode));
        output.push_str(&format!("  launch_phase: {}\n", self.launch_phase));
        output.push_str(&format!("  bootstrap_status: {}\n", self.bootstrap_status));
        output.push_str(&format!(
            "  internal_reason_code: {}\n",
            self.internal_reason_code
        ));
        output.push_str(&format!(
            "  process_id_present: {}\n",
            self.process_id_present
        ));
        output.push_str(&format!(
            "  data_dir_configured: {}\n",
            self.data_dir_configured
        ));
        output.push_str(&format!(
            "  user_safe_message: {}\n\n",
            self.user_safe_message
        ));

        output.push_str("== Browsing readiness ==\n");
        match wire_local_tor_readiness() {
            Ok((readiness, tor_status)) => {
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
                output.push_str(&format!("  tor_status: {}\n", tor_status.tor_status));
                output.push_str("  action_gate: wired from local readiness resolver\n");
                output.push_str(
                    "  opt_in: LTOR_TOR_READINESS_FROM_STATUS=1 with LTOR_TOR_STATUS_PATH\n\n",
                );
            }
            Err(error) => {
                output.push_str(&format!("  readiness_resolver_error: {error}\n"));
                output.push_str("  can_browse: false\n");
                output.push_str("  browsing_locked: true\n\n");
            }
        }

        output.push_str("== Safe next steps ==\n");
        match self.internal_reason_code.as_str() {
            "runtime_disabled" => {
                output.push_str(
                    "  - Set LTOR_RUN_TOR_RUNTIME_TESTS=1 for local launch planning validation\n",
                );
                output
                    .push_str("  - Set LTOR_TOR_BINARY to a developer-installed Tor binary path\n");
                output.push_str("  - Run: ./scripts/run-local-tor-demo.sh --plan\n");
            }
            "runtime_missing_binary" => {
                output.push_str("  - Set LTOR_TOR_BINARY to a local Tor binary path\n");
                output.push_str("  - Run: ./scripts/run-local-tor-demo.sh --with-binary\n");
            }
            "runtime_binary_not_found" => {
                output.push_str("  - Verify LTOR_TOR_BINARY points at an existing Tor binary\n");
                output.push_str("  - Re-run: ./scripts/run-local-tor-demo.sh --with-binary\n");
            }
            "runtime_planned" => {
                output
                    .push_str("  - Launch plan validated; process spawn is still scaffold-only\n");
                output.push_str("  - Future work will supervise Tor and update tor_status.json\n");
            }
            _ => {
                output.push_str("  - See docs/tor-runtime.md for opt-in environment variables\n");
                output.push_str("  - Run: ./scripts/run-local-tor-demo.sh --check-only\n");
            }
        }
        output.push_str("  - This demo does not download Tor or implement Tor protocol\n");

        output
    }

    fn from_launch_plan(config: &TorRuntimeEnvConfig, plan: &TorRuntimeLaunchPlan) -> Self {
        let user_safe_message = plan.user_safe_message().to_string();
        Self {
            runtime_enabled_by_env: config.launch_opt_in,
            tor_binary_configured: config.binary_path.is_some(),
            tor_binary_detected: tor_binary_exists_at_configured_path_for_config(config),
            tor_binary_path_label: safe_tor_binary_path_label(config).to_string(),
            socks_host: config.socks_host.clone(),
            socks_port: config.socks_port,
            socks_endpoint: plan.socks_endpoint.clone(),
            launch_mode: plan.launch_mode.to_string(),
            launch_phase: plan.phase.as_str().to_string(),
            bootstrap_status: bootstrap_status_label(&plan.bootstrap_status).to_string(),
            process_id_present: plan.process_id.is_some(),
            tor_spawn_enabled: tor_spawn_enabled(),
            data_dir_configured: config.data_dir.is_some(),
            user_safe_message: user_safe_message.clone(),
            internal_reason_code: internal_reason_code_for_plan(plan, config).to_string(),
            no_guaranteed_anonymity_claim: wording_avoids_anonymity_claims(&user_safe_message),
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }

    fn from_runtime_error(config: &TorRuntimeEnvConfig, error: &TorRuntimeError) -> Self {
        let user_safe_message = error.user_safe_message();
        let launch_phase = launch_phase_for_error(error, config);
        let socks_endpoint = config.socks_proxy().endpoint();
        Self {
            runtime_enabled_by_env: config.launch_opt_in,
            tor_binary_configured: config.binary_path.is_some(),
            tor_binary_detected: tor_binary_exists_at_configured_path_for_config(config),
            tor_binary_path_label: safe_tor_binary_path_label(config).to_string(),
            socks_host: config.socks_host.clone(),
            socks_port: config.socks_port,
            socks_endpoint,
            launch_mode: RUNTIME_LAUNCH_MODE.to_string(),
            launch_phase: launch_phase.to_string(),
            bootstrap_status: "failed".to_string(),
            process_id_present: false,
            tor_spawn_enabled: tor_spawn_enabled(),
            data_dir_configured: config.data_dir.is_some(),
            user_safe_message: user_safe_message.clone(),
            internal_reason_code: internal_reason_code_for_error(error).to_string(),
            no_guaranteed_anonymity_claim: wording_avoids_anonymity_claims(&user_safe_message),
            bridge_mode: "json_file_placeholder".to_string(),
        }
    }
}

fn tor_binary_exists_at_configured_path_for_config(config: &TorRuntimeEnvConfig) -> bool {
    config
        .binary_path
        .as_deref()
        .map(std::path::Path::new)
        .map(std::path::Path::is_file)
        .unwrap_or(false)
}

/// Loads a native Tor runtime summary from JSON generated by `ltor-tor-runtime-summary`.
pub struct NativeTorRuntimeBridge;

impl NativeTorRuntimeBridge {
    pub fn load_from_json_file(
        path: impl AsRef<Path>,
    ) -> Result<NativeTorRuntimeSummary, NativeBridgeError> {
        let path = path.as_ref();
        let contents = fs::read_to_string(path).map_err(|error| {
            NativeBridgeError::read_failed(safe_path_label(path), error.to_string())
        })?;
        Self::parse_json(&contents)
    }

    pub fn parse_json(json: &str) -> Result<NativeTorRuntimeSummary, NativeBridgeError> {
        serde_json::from_str(json).map_err(NativeBridgeError::from_json)
    }

    pub fn default_summary_path() -> PathBuf {
        repo_root_from_manifest().join(DEFAULT_TOR_RUNTIME_SUMMARY_RELATIVE_PATH)
    }
}

/// Future Rust/C++ FFI integration point. Not implemented in this branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NativeTorRuntimeFfiPlaceholder;

fn bootstrap_status_label(status: &TorBootstrapStatus) -> &'static str {
    match status {
        TorBootstrapStatus::NotStarted => "not_started",
        TorBootstrapStatus::Starting => "starting",
        TorBootstrapStatus::Bootstrapping { .. } => "bootstrapping",
        TorBootstrapStatus::Ready => "ready",
        TorBootstrapStatus::Failed { .. } => "failed",
    }
}

fn internal_reason_code_for_plan(
    plan: &TorRuntimeLaunchPlan,
    config: &TorRuntimeEnvConfig,
) -> &'static str {
    match plan.phase {
        TorRuntimeLaunchPhase::Disabled if !config.launch_opt_in => "runtime_disabled",
        TorRuntimeLaunchPhase::Disabled => "runtime_pending",
        TorRuntimeLaunchPhase::Available => "runtime_available",
        TorRuntimeLaunchPhase::Starting => "runtime_planned",
        TorRuntimeLaunchPhase::ReadyPlaceholder => "runtime_ready_placeholder",
    }
}

fn internal_reason_code_for_error(error: &TorRuntimeError) -> &'static str {
    match error {
        TorRuntimeError::OptInRequired => "runtime_missing_opt_in",
        TorRuntimeError::MissingBinaryPath => "runtime_missing_binary",
        TorRuntimeError::BinaryNotFound => "runtime_binary_not_found",
        TorRuntimeError::InvalidSocksProxy(_) => "runtime_invalid_socks",
        TorRuntimeError::UnsafeDataDirectory(_) => "runtime_unsafe_data_dir",
        TorRuntimeError::LaunchNotImplemented => "runtime_launch_not_implemented",
    }
}

fn launch_phase_for_error(error: &TorRuntimeError, config: &TorRuntimeEnvConfig) -> &'static str {
    match error {
        TorRuntimeError::BinaryNotFound if config.binary_path.is_some() => "available",
        TorRuntimeError::MissingBinaryPath | TorRuntimeError::OptInRequired => "disabled",
        _ => "disabled",
    }
}

fn wording_avoids_anonymity_claims(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    !lower.contains("guaranteed anonymous")
        && !lower.contains("untraceable")
        && !lower.contains("guarantee anonymity")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};

    #[test]
    fn default_env_reports_runtime_disabled_safely() {
        if std::env::var("LTOR_RUN_TOR_RUNTIME_TESTS").is_ok() {
            return;
        }

        let summary = NativeTorRuntimeSummary::default_placeholder_summary();

        assert!(!summary.runtime_enabled_by_env);
        assert!(!summary.tor_binary_configured);
        assert!(!summary.tor_binary_detected);
        assert_eq!(summary.tor_binary_path_label, "not_configured");
        assert_eq!(summary.socks_endpoint, "127.0.0.1:9050");
        assert!(!summary.tor_spawn_enabled);
        assert_eq!(summary.launch_phase, "disabled");
        assert_eq!(summary.internal_reason_code, "runtime_disabled");
        assert!(!summary.process_id_present);
        assert!(summary.does_not_leak_absolute_paths());
        assert!(summary.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn opt_in_without_binary_reports_missing_binary_status() {
        let summary = NativeTorRuntimeSummary::from_runtime_config(&TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: None,
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        });

        assert!(summary.runtime_enabled_by_env);
        assert!(!summary.tor_binary_configured);
        assert_eq!(summary.internal_reason_code, "runtime_missing_binary");
        assert!(summary.does_not_leak_absolute_paths());
        assert!(summary.does_not_claim_guaranteed_anonymity());
    }

    #[test]
    fn configured_binary_path_is_represented_without_leaking_raw_path() {
        let summary = NativeTorRuntimeSummary::from_runtime_config(&TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: Some("/tmp/ltor-tor-runtime-missing-binary-placeholder".to_string()),
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        });

        assert!(summary.tor_binary_configured);
        assert_eq!(summary.internal_reason_code, "runtime_binary_not_found");
        assert!(!summary
            .user_safe_message
            .contains("ltor-tor-runtime-missing"));
        assert!(!summary.user_safe_message.contains('/'));
    }

    #[test]
    fn json_round_trip_preserves_runtime_summary() {
        let summary = NativeTorRuntimeSummary::default_placeholder_summary();
        let json = summary.to_json_pretty().expect("summary should serialize");
        let parsed = NativeTorRuntimeBridge::parse_json(&json).expect("summary json should parse");

        assert_eq!(parsed, summary);
    }

    #[test]
    fn user_facing_messages_avoid_anonymity_claims() {
        let summary = NativeTorRuntimeSummary::default_placeholder_summary();
        assert!(summary.does_not_claim_guaranteed_anonymity());
        assert!(wording_avoids_anonymity_claims(&summary.user_safe_message));
    }

    #[test]
    fn planned_runtime_summary_keeps_process_id_absent() {
        let temp_binary = std::env::temp_dir().join(format!(
            "ltor-tor-runtime-binary-test-{}",
            std::process::id()
        ));
        std::fs::write(&temp_binary, b"#!/bin/sh\n").expect("temp binary should be created");

        let summary = NativeTorRuntimeSummary::from_runtime_config(&TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: Some(temp_binary.to_string_lossy().into_owned()),
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        });

        assert_eq!(summary.launch_phase, "starting");
        assert_eq!(summary.internal_reason_code, "runtime_planned");
        assert!(!summary.process_id_present);
        assert!(summary.does_not_claim_guaranteed_anonymity());

        let _ = std::fs::remove_file(temp_binary);
    }

    #[test]
    fn local_demo_report_is_safe_without_tor() {
        let summary = NativeTorRuntimeSummary::default_placeholder_summary();
        let report = summary.format_local_demo_report();

        assert!(report.contains("local-only Tor runtime demo"));
        assert!(report.contains("does not guarantee anonymity"));
        assert!(report.contains("tor_spawn_enabled: false"));
        assert!(report.contains("socks_endpoint: 127.0.0.1:9050"));
        assert!(!report.contains("untraceable"));
        assert!(!report.contains("guaranteed anonymous"));
    }

    #[test]
    fn legacy_json_without_new_fields_still_parses() {
        let legacy = r#"{
  "runtime_enabled_by_env": false,
  "tor_binary_configured": false,
  "socks_host": "127.0.0.1",
  "socks_port": 9050,
  "launch_phase": "disabled",
  "bootstrap_status": "not_started",
  "process_id_present": false,
  "user_safe_message": "placeholder",
  "internal_reason_code": "runtime_disabled",
  "no_guaranteed_anonymity_claim": true,
  "bridge_mode": "json_file_placeholder"
}"#;

        let parsed = NativeTorRuntimeBridge::parse_json(legacy).expect("legacy json should parse");
        assert_eq!(parsed.tor_binary_path_label, "not_configured");
        assert!(!parsed.tor_spawn_enabled);
    }
}
