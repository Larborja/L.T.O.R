//! Optional Tor process runtime launch scaffold for local/manual validation.
//!
//! This module models binary detection, explicit opt-in launch planning, SOCKS
//! endpoint configuration, bootstrap placeholders, and safe user-facing status
//! messages. It does **not** spawn Tor processes, download Tor, or implement
//! Tor protocol handling.

use std::path::{Path, PathBuf};

use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};

use crate::{sanitize_user_message, SocksProxyConfig, TorBootstrapStatus, TorError};

/// Environment variable that must be set to opt in to Tor runtime launch tests.
pub const ENABLE_ENV_VAR: &str = "LTOR_RUN_TOR_RUNTIME_TESTS";

/// Explicit Tor binary path for optional runtime validation.
pub const BINARY_ENV_VAR: &str = "LTOR_TOR_BINARY";

/// SOCKS host override for optional runtime validation.
pub const SOCKS_HOST_ENV_VAR: &str = "LTOR_TOR_SOCKS_HOST";

/// SOCKS port override for optional runtime validation.
pub const SOCKS_PORT_ENV_VAR: &str = "LTOR_TOR_SOCKS_PORT";

/// Optional Tor control port for passive configuration detection (no control-port connection).
pub const CONTROL_PORT_ENV_VAR: &str = "LTOR_TOR_CONTROL_PORT";

/// Optional Tor data directory (must be under an approved temp/local dev path).
pub const DATA_DIR_ENV_VAR: &str = "LTOR_TOR_DATA_DIR";

/// Path component prefix required for approved Tor data directories.
pub const APPROVED_DATA_DIR_PREFIX: &str = "ltor-tor-runtime";

/// Documented launch mode for the scaffold — planning only until supervision exists.
pub const RUNTIME_LAUNCH_MODE: &str = "explicit_opt_in_placeholder";

/// Returns true when `LTOR_RUN_TOR_RUNTIME_TESTS` is set to a truthy value.
pub fn tor_runtime_tests_enabled() -> bool {
    match std::env::var(ENABLE_ENV_VAR) {
        Ok(value) => matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES"),
        Err(_) => false,
    }
}

/// SOCKS host for optional runtime validation (default: L.T.O.R policy default).
pub fn tor_socks_host_from_env() -> String {
    std::env::var(SOCKS_HOST_ENV_VAR).unwrap_or_else(|_| DEFAULT_TOR_SOCKS_HOST.to_string())
}

/// SOCKS port for optional runtime validation (default: L.T.O.R policy default).
pub fn tor_socks_port_from_env() -> u16 {
    std::env::var(SOCKS_PORT_ENV_VAR)
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(DEFAULT_TOR_SOCKS_PORT)
}

/// Tor control port from `LTOR_TOR_CONTROL_PORT` when set (passive config detection only).
pub fn tor_control_port_from_env() -> Option<u16> {
    std::env::var(CONTROL_PORT_ENV_VAR)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse().ok())
}

/// Human-readable reason optional Tor runtime tests were skipped.
pub fn skip_reason_for_disabled_tor_runtime_tests() -> String {
    format!(
        "Tor runtime launch tests are disabled. Set {ENABLE_ENV_VAR}=1 to enable local Tor \
         runtime validation against a developer-installed Tor binary. Optional overrides: \
         {BINARY_ENV_VAR}, {SOCKS_HOST_ENV_VAR} (default {DEFAULT_TOR_SOCKS_HOST}), \
         {SOCKS_PORT_ENV_VAR} (default {DEFAULT_TOR_SOCKS_PORT}), {CONTROL_PORT_ENV_VAR}, \
         {DATA_DIR_ENV_VAR} (approved temp/local dev path only)."
    )
}

/// Parsed environment configuration for optional Tor runtime validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeEnvConfig {
    pub launch_opt_in: bool,
    pub binary_path: Option<String>,
    pub socks_host: String,
    pub socks_port: u16,
    pub data_dir: Option<String>,
}

impl TorRuntimeEnvConfig {
    pub fn from_env() -> Self {
        Self {
            launch_opt_in: tor_runtime_tests_enabled(),
            binary_path: std::env::var(BINARY_ENV_VAR)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
            socks_host: tor_socks_host_from_env(),
            socks_port: tor_socks_port_from_env(),
            data_dir: std::env::var(DATA_DIR_ENV_VAR)
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty()),
        }
    }

    pub fn socks_proxy(&self) -> SocksProxyConfig {
        SocksProxyConfig::new(self.socks_host.clone(), self.socks_port)
    }
}

/// High-level phase for the optional Tor runtime launch scaffold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TorRuntimeLaunchPhase {
    Disabled,
    Available,
    Starting,
    ReadyPlaceholder,
}

impl TorRuntimeLaunchPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Available => "available",
            Self::Starting => "starting",
            Self::ReadyPlaceholder => "ready_placeholder",
        }
    }
}

/// Deterministic launch plan produced by the runtime scaffold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorRuntimeLaunchPlan {
    pub phase: TorRuntimeLaunchPhase,
    pub launch_requested: bool,
    pub binary_detected: bool,
    pub socks_endpoint: String,
    pub bootstrap_status: TorBootstrapStatus,
    pub process_id: Option<u32>,
    pub user_message: String,
    pub launch_mode: &'static str,
}

impl TorRuntimeLaunchPlan {
    pub fn user_safe_message(&self) -> &str {
        &self.user_message
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        let lower = self.user_message.to_ascii_lowercase();
        !lower.contains("guaranteed anonymous")
            && !lower.contains("untraceable")
            && !lower.contains("guarantee anonymity")
    }
}

/// Safe Tor runtime error surfaced without leaking local filesystem paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorRuntimeError {
    OptInRequired,
    MissingBinaryPath,
    BinaryNotFound,
    InvalidSocksProxy(String),
    UnsafeDataDirectory(String),
    LaunchNotImplemented,
}

impl TorRuntimeError {
    pub fn user_safe_message(&self) -> String {
        sanitize_user_message(&self.to_string())
    }

    pub fn does_not_leak_absolute_paths(&self) -> bool {
        !self.user_safe_message().contains('/')
    }
}

impl std::fmt::Display for TorRuntimeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OptInRequired => write!(
                formatter,
                "Tor runtime launch requires explicit opt-in via {ENABLE_ENV_VAR}=1"
            ),
            Self::MissingBinaryPath => write!(
                formatter,
                "Tor runtime launch requires a configured Tor binary path via {BINARY_ENV_VAR}"
            ),
            Self::BinaryNotFound => write!(
                formatter,
                "configured Tor binary was not found at the provided path"
            ),
            Self::InvalidSocksProxy(message) => {
                write!(formatter, "invalid Tor SOCKS configuration: {message}")
            }
            Self::UnsafeDataDirectory(reason) => write!(
                formatter,
                "Tor data directory is not approved for runtime validation: {reason}"
            ),
            Self::LaunchNotImplemented => write!(
                formatter,
                "Tor process launch is scaffold-only; real supervision is not wired yet"
            ),
        }
    }
}

impl std::error::Error for TorRuntimeError {}

pub type TorRuntimeResult<T> = Result<T, TorRuntimeError>;

/// Detects a Tor binary path from `LTOR_TOR_BINARY` when set.
pub fn detect_tor_binary_from_env() -> Option<String> {
    TorRuntimeEnvConfig::from_env().binary_path
}

/// Returns true when the configured Tor binary path exists on disk.
pub fn tor_binary_exists_at_configured_path() -> bool {
    detect_tor_binary_from_env()
        .map(|path| Path::new(&path).is_file())
        .unwrap_or(false)
}

/// Safe label for Tor binary configuration without leaking raw filesystem paths.
pub fn safe_tor_binary_path_label(config: &TorRuntimeEnvConfig) -> &'static str {
    match config.binary_path.as_deref() {
        None => "not_configured",
        Some(path) if Path::new(path).is_file() => "detected",
        Some(_) => "configured_missing",
    }
}

/// Tor process spawn is not enabled in the scaffold (planning only).
pub fn tor_spawn_enabled() -> bool {
    false
}

/// Validates that a Tor data directory is under an approved temp/local dev path.
pub fn validate_data_directory(path: &str) -> TorRuntimeResult<()> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(TorRuntimeError::UnsafeDataDirectory(
            "path must not be empty".to_string(),
        ));
    }

    let candidate = PathBuf::from(trimmed);
    if candidate.components().count() <= 1 {
        return Err(TorRuntimeError::UnsafeDataDirectory(
            "path must be a nested directory under an approved temp/local dev root".to_string(),
        ));
    }

    if is_dangerous_root_path(&candidate) {
        return Err(TorRuntimeError::UnsafeDataDirectory(
            "path must not be a system or home root directory".to_string(),
        ));
    }

    if !is_approved_tor_data_directory(&candidate) {
        return Err(TorRuntimeError::UnsafeDataDirectory(format!(
            "path must be under the system temp directory and include the \
             {APPROVED_DATA_DIR_PREFIX} prefix"
        )));
    }

    Ok(())
}

/// Builds a deterministic launch plan from environment configuration.
pub fn build_launch_plan(config: &TorRuntimeEnvConfig) -> TorRuntimeResult<TorRuntimeLaunchPlan> {
    if !config.launch_opt_in {
        return Ok(disabled_launch_plan(config));
    }

    config
        .socks_proxy()
        .validate_loopback()
        .map_err(map_socks_proxy_error)?;

    if let Some(data_dir) = config.data_dir.as_deref() {
        validate_data_directory(data_dir)?;
    }

    let binary_path = config
        .binary_path
        .as_deref()
        .ok_or(TorRuntimeError::MissingBinaryPath)?;

    if !Path::new(binary_path).is_file() {
        return Err(TorRuntimeError::BinaryNotFound);
    }

    Ok(TorRuntimeLaunchPlan {
        phase: TorRuntimeLaunchPhase::Starting,
        launch_requested: true,
        binary_detected: true,
        socks_endpoint: config.socks_proxy().endpoint(),
        bootstrap_status: TorBootstrapStatus::Starting,
        process_id: None,
        user_message: sanitize_user_message(
            "Tor runtime starting placeholder — process supervision is not wired yet.",
        ),
        launch_mode: RUNTIME_LAUNCH_MODE,
    })
}

/// Attempts optional runtime launch planning when explicitly opted in.
///
/// This does not spawn a Tor process. It validates configuration and returns a
/// placeholder launch plan for local/manual validation.
pub fn attempt_runtime_launch_scaffold() -> TorRuntimeResult<TorRuntimeLaunchPlan> {
    let config = TorRuntimeEnvConfig::from_env();
    build_launch_plan(&config)
}

fn disabled_launch_plan(config: &TorRuntimeEnvConfig) -> TorRuntimeLaunchPlan {
    TorRuntimeLaunchPlan {
        phase: TorRuntimeLaunchPhase::Disabled,
        launch_requested: false,
        binary_detected: config.binary_path.is_some(),
        socks_endpoint: config.socks_proxy().endpoint(),
        bootstrap_status: TorBootstrapStatus::NotStarted,
        process_id: None,
        user_message: sanitize_user_message(
            "Tor runtime available placeholder — explicit opt-in is required before launch.",
        ),
        launch_mode: RUNTIME_LAUNCH_MODE,
    }
}

fn map_socks_proxy_error(error: TorError) -> TorRuntimeError {
    match error {
        TorError::InvalidSocksProxy(message) => TorRuntimeError::InvalidSocksProxy(message),
        other => TorRuntimeError::InvalidSocksProxy(other.to_string()),
    }
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            std::path::Component::RootDir => normalized.push(component.as_os_str()),
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                let _ = normalized.pop();
            }
            std::path::Component::Normal(part) => normalized.push(part),
        }
    }
    normalized
}

fn is_dangerous_root_path(path: &Path) -> bool {
    let normalized = lexical_normalize(path);
    let lossy = normalized.to_string_lossy();
    matches!(
        lossy.as_ref(),
        "/" | "/home" | "/Users" | "/var" | "/etc" | "/usr" | "/root"
    ) || normalized
        .components()
        .filter_map(|component| match component {
            std::path::Component::Normal(part) => Some(part.to_string_lossy()),
            _ => None,
        })
        .any(|part| part == ".." || part == ".")
}

fn is_approved_tor_data_directory(path: &Path) -> bool {
    let temp = lexical_normalize(&std::env::temp_dir());
    let normalized = lexical_normalize(path);

    if !normalized.starts_with(&temp) {
        return false;
    }

    normalized.components().any(|component| {
        component
            .as_os_str()
            .to_string_lossy()
            .contains(APPROVED_DATA_DIR_PREFIX)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_tests_disabled_without_opt_in_env() {
        if std::env::var(ENABLE_ENV_VAR).is_ok() {
            return;
        }

        assert!(!tor_runtime_tests_enabled());
        assert!(skip_reason_for_disabled_tor_runtime_tests().contains(ENABLE_ENV_VAR));
    }

    #[test]
    fn default_socks_endpoint_matches_policy_defaults_when_env_unset() {
        if std::env::var(SOCKS_HOST_ENV_VAR).is_ok() || std::env::var(SOCKS_PORT_ENV_VAR).is_ok() {
            return;
        }

        let config = TorRuntimeEnvConfig::from_env();
        assert_eq!(config.socks_host, DEFAULT_TOR_SOCKS_HOST);
        assert_eq!(config.socks_port, DEFAULT_TOR_SOCKS_PORT);
    }

    #[test]
    fn disabled_launch_plan_is_deterministic() {
        let config = TorRuntimeEnvConfig {
            launch_opt_in: false,
            binary_path: None,
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        };

        let first = build_launch_plan(&config).expect("disabled plan should succeed");
        let second = build_launch_plan(&config).expect("disabled plan should succeed");

        assert_eq!(first, second);
        assert_eq!(first.phase, TorRuntimeLaunchPhase::Disabled);
        assert!(!first.launch_requested);
        assert!(first.process_id.is_none());
    }

    #[test]
    fn missing_binary_returns_safe_error_without_path_leak() {
        let config = TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: None,
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        };

        let error = build_launch_plan(&config).expect_err("must require binary path");
        assert_eq!(error, TorRuntimeError::MissingBinaryPath);
        assert!(error.does_not_leak_absolute_paths());
    }

    #[test]
    fn missing_binary_file_returns_safe_error_without_path_leak() {
        let config = TorRuntimeEnvConfig {
            launch_opt_in: true,
            binary_path: Some("/tmp/ltor-tor-runtime-missing-binary-placeholder".to_string()),
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        };

        let error = build_launch_plan(&config).expect_err("binary must exist");
        assert_eq!(error, TorRuntimeError::BinaryNotFound);
        assert!(error.does_not_leak_absolute_paths());
        assert!(!error
            .user_safe_message()
            .contains("ltor-tor-runtime-missing"));
    }

    #[test]
    fn unsafe_data_directory_is_rejected() {
        let error = validate_data_directory("/etc/tor").expect_err("must reject system path");
        assert!(matches!(error, TorRuntimeError::UnsafeDataDirectory(_)));
        assert!(error.does_not_leak_absolute_paths());
    }

    #[test]
    fn approved_temp_data_directory_is_accepted() {
        let approved = std::env::temp_dir().join(format!(
            "{APPROVED_DATA_DIR_PREFIX}-unit-test-{}",
            std::process::id()
        ));
        validate_data_directory(approved.to_string_lossy().as_ref())
            .expect("approved temp path should be accepted");
    }

    #[test]
    fn launch_plan_user_messages_avoid_anonymity_claims() {
        let config = TorRuntimeEnvConfig {
            launch_opt_in: false,
            binary_path: None,
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        };

        let plan = build_launch_plan(&config).expect("disabled plan");
        assert!(plan.does_not_claim_guaranteed_anonymity());
        assert!(plan.user_message.contains("placeholder"));
    }

    #[test]
    fn opt_in_required_error_is_safe() {
        let error = TorRuntimeError::OptInRequired;
        assert!(error.does_not_leak_absolute_paths());
        assert!(error.user_safe_message().contains(ENABLE_ENV_VAR));
    }

    #[test]
    fn safe_binary_path_label_never_leaks_raw_path() {
        let config = TorRuntimeEnvConfig {
            launch_opt_in: false,
            binary_path: Some("/tmp/ltor-tor-runtime-missing-binary-placeholder".to_string()),
            socks_host: DEFAULT_TOR_SOCKS_HOST.to_string(),
            socks_port: DEFAULT_TOR_SOCKS_PORT,
            data_dir: None,
        };

        let label = safe_tor_binary_path_label(&config);
        assert_eq!(label, "configured_missing");
        assert!(!label.contains('/'));
    }

    #[test]
    fn tor_spawn_is_disabled_in_scaffold() {
        assert!(!tor_spawn_enabled());
    }

    #[test]
    fn launch_not_implemented_error_is_safe() {
        let error = TorRuntimeError::LaunchNotImplemented;
        assert!(error.does_not_leak_absolute_paths());
        assert!(!error.user_safe_message().contains("anonymous"));
    }
}
