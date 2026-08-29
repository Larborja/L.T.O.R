use std::path::{Path, PathBuf};

use ltor_core::load_default_policy;
use ltor_tor::{
    TorBootstrapProgress, TorProcessConfig, TorProcessManager, TorStatus, TorStatusKind,
    TorStatusMessage,
};
use serde::{Deserialize, Serialize};

use crate::{
    repo_root_from_manifest, safe_path_label, NativeBridgeError, NativeTorRuntimeSummary,
    NativeTorStatusBridge, NativeTorStatusSummary,
};

pub const DEFAULT_LOCAL_TOR_READINESS_STATUS_RELATIVE_PATH: &str =
    "build/local-tor-demo/tor_status_ready.json";

/// Local Tor readiness lifecycle for demos and integration reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TorReadinessState {
    NotConfigured,
    BinaryConfigured,
    RuntimePlanned,
    ReadyFromStatusFile,
    ReadyFromOptInCheck,
    Unavailable,
}

impl TorReadinessState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::BinaryConfigured => "binary_configured",
            Self::RuntimePlanned => "runtime_planned",
            Self::ReadyFromStatusFile => "ready_from_status_file",
            Self::ReadyFromOptInCheck => "ready_from_opt_in_check",
            Self::Unavailable => "unavailable",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "not_configured" => Some(Self::NotConfigured),
            "binary_configured" => Some(Self::BinaryConfigured),
            "runtime_planned" => Some(Self::RuntimePlanned),
            "ready_from_status_file" => Some(Self::ReadyFromStatusFile),
            "ready_from_opt_in_check" => Some(Self::ReadyFromOptInCheck),
            "unavailable" => Some(Self::Unavailable),
            _ => None,
        }
    }
}

/// Resolved Tor readiness for local demos and action-gate wiring.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TorReadinessSummary {
    pub readiness_state: String,
    pub can_browse: bool,
    pub browsing_locked: bool,
    pub status_file_present: bool,
    pub status_file_label: String,
    pub tor_status: String,
    pub readiness_source: String,
    pub tor_spawned: bool,
}

impl TorReadinessSummary {
    pub fn state(&self) -> Option<TorReadinessState> {
        TorReadinessState::parse(&self.readiness_state)
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        ltor_core::text_avoids_guaranteed_anonymity_claims(&self.readiness_source)
    }
}

pub struct TorReadinessResolver {
    use_status_file: bool,
    status_path: PathBuf,
}

impl TorReadinessResolver {
    pub fn from_env() -> Self {
        let use_status_file = env_flag_enabled("LTOR_TOR_READINESS_FROM_STATUS");
        let status_path = std::env::var("LTOR_TOR_STATUS_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| NativeTorStatusBridge::default_summary_path());

        Self {
            use_status_file,
            status_path,
        }
    }

    pub fn with_status_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.status_path = path.into();
        self
    }

    pub fn new() -> Self {
        Self::from_env()
    }

    pub fn with_use_status_file(mut self, enabled: bool) -> Self {
        self.use_status_file = enabled;
        self
    }

    pub fn resolve(&self) -> TorReadinessSummary {
        let runtime = NativeTorRuntimeSummary::from_current_env();
        let status_file_label = safe_path_label(&self.status_path);

        if self.use_status_file {
            return match self.load_status_file() {
                Ok(summary) => self.summary_from_loaded_status(&summary, &status_file_label, true),
                Err(_) => TorReadinessSummary {
                    readiness_state: TorReadinessState::Unavailable.as_str().to_string(),
                    can_browse: false,
                    browsing_locked: true,
                    status_file_present: self.status_path.exists(),
                    status_file_label,
                    tor_status: "unavailable".to_string(),
                    readiness_source: "status_file_load_failed".to_string(),
                    tor_spawned: runtime.tor_spawn_enabled,
                },
            };
        }

        if let Ok(summary) = self.load_status_file() {
            if summary.can_browse && summary.tor_status == "ready" {
                return self.summary_from_loaded_status(&summary, &status_file_label, true);
            }
        }

        if runtime.internal_reason_code == "runtime_planned" {
            return TorReadinessSummary {
                readiness_state: TorReadinessState::RuntimePlanned.as_str().to_string(),
                can_browse: false,
                browsing_locked: true,
                status_file_present: self.status_path.exists(),
                status_file_label,
                tor_status: "starting".to_string(),
                readiness_source: "runtime_plan".to_string(),
                tor_spawned: runtime.tor_spawn_enabled,
            };
        }

        if runtime.tor_binary_configured {
            return TorReadinessSummary {
                readiness_state: TorReadinessState::BinaryConfigured.as_str().to_string(),
                can_browse: false,
                browsing_locked: true,
                status_file_present: self.status_path.exists(),
                status_file_label,
                tor_status: if runtime.tor_binary_detected {
                    "stopped".to_string()
                } else {
                    "not_configured".to_string()
                },
                readiness_source: "runtime_binary_configured".to_string(),
                tor_spawned: runtime.tor_spawn_enabled,
            };
        }

        let default_status = NativeTorStatusSummary::from_default_process_manager()
            .unwrap_or_else(|_| NativeTorStatusSummary::default_placeholder_summary());

        TorReadinessSummary {
            readiness_state: TorReadinessState::NotConfigured.as_str().to_string(),
            can_browse: false,
            browsing_locked: true,
            status_file_present: self.status_path.exists(),
            status_file_label,
            tor_status: default_status.tor_status,
            readiness_source: "default_placeholder".to_string(),
            tor_spawned: runtime.tor_spawn_enabled,
        }
    }

    pub fn resolve_tor_status_summary(&self) -> Result<NativeTorStatusSummary, NativeBridgeError> {
        let readiness = self.resolve();
        let mut summary = if self.use_status_file {
            match self.load_status_file() {
                Ok(summary) => summary,
                Err(_) => {
                    let mut fallback = NativeTorStatusSummary::from_default_process_manager()
                        .unwrap_or_else(|_| NativeTorStatusSummary::default_placeholder_summary());
                    fallback.readiness_state = readiness.readiness_state.clone();
                    fallback.can_browse = readiness.can_browse;
                    return Ok(fallback);
                }
            }
        } else if self.status_path.exists() {
            self.load_status_file().unwrap_or_else(|_| {
                NativeTorStatusSummary::from_default_process_manager()
                    .unwrap_or_else(|_| NativeTorStatusSummary::default_placeholder_summary())
            })
        } else {
            NativeTorStatusSummary::from_default_process_manager()?
        };

        summary.readiness_state = readiness.readiness_state.clone();
        if !readiness.can_browse {
            summary.can_browse = false;
        }
        Ok(summary)
    }

    pub fn load_status_file(&self) -> Result<NativeTorStatusSummary, NativeBridgeError> {
        NativeTorStatusBridge::load_from_json_file(&self.status_path)
    }

    fn summary_from_loaded_status(
        &self,
        summary: &NativeTorStatusSummary,
        status_file_label: &str,
        explicit_opt_in: bool,
    ) -> TorReadinessSummary {
        if summary.tor_status == "failed"
            || (!summary.error_message.is_empty() && !summary.can_browse)
        {
            return TorReadinessSummary {
                readiness_state: TorReadinessState::Unavailable.as_str().to_string(),
                can_browse: false,
                browsing_locked: true,
                status_file_present: true,
                status_file_label: status_file_label.to_string(),
                tor_status: summary.tor_status.clone(),
                readiness_source: "status_file_failed".to_string(),
                tor_spawned: false,
            };
        }

        if summary.can_browse && summary.tor_status == "ready" {
            let readiness_state = if explicit_opt_in {
                TorReadinessState::ReadyFromOptInCheck
            } else {
                TorReadinessState::ReadyFromStatusFile
            };
            return TorReadinessSummary {
                readiness_state: readiness_state.as_str().to_string(),
                can_browse: true,
                browsing_locked: false,
                status_file_present: true,
                status_file_label: status_file_label.to_string(),
                tor_status: summary.tor_status.clone(),
                readiness_source: if explicit_opt_in {
                    "opt_in_status_file".to_string()
                } else {
                    "status_file".to_string()
                },
                tor_spawned: false,
            };
        }

        TorReadinessSummary {
            readiness_state: if summary.tor_status == "bootstrapping" {
                TorReadinessState::RuntimePlanned.as_str().to_string()
            } else if summary.tor_status == "starting" {
                TorReadinessState::RuntimePlanned.as_str().to_string()
            } else {
                TorReadinessState::NotConfigured.as_str().to_string()
            },
            can_browse: false,
            browsing_locked: true,
            status_file_present: true,
            status_file_label: status_file_label.to_string(),
            tor_status: summary.tor_status.clone(),
            readiness_source: "status_file_not_ready".to_string(),
            tor_spawned: summary.tor_status == "starting"
                || summary.tor_status == "bootstrapping"
                || summary.bootstrap_percent > 0,
        }
    }
}

pub fn wire_local_tor_readiness(
) -> Result<(TorReadinessSummary, NativeTorStatusSummary), NativeBridgeError> {
    let resolver = TorReadinessResolver::from_env();
    let readiness = resolver.resolve();
    let mut tor_status = resolver.resolve_tor_status_summary()?;
    tor_status.readiness_state = readiness.readiness_state.clone();
    Ok((readiness, tor_status))
}

pub fn default_local_readiness_demo_status_path() -> PathBuf {
    repo_root_from_manifest().join(DEFAULT_LOCAL_TOR_READINESS_STATUS_RELATIVE_PATH)
}

pub fn prepare_ready_status_file(
    path: impl AsRef<Path>,
) -> Result<NativeTorStatusSummary, NativeBridgeError> {
    let policy = load_default_policy().map_err(NativeBridgeError::from_policy_loader)?;
    let mut manager = TorProcessManager::new(TorProcessConfig::system_default());
    manager.mark_ready_for_tests();
    let status = TorStatus::from_process_manager(
        manager.status(),
        manager.bootstrap_status(),
        manager.config(),
        policy.config.tor_required,
        policy.config.clearnet_fallback_allowed,
    );
    let mut summary = NativeTorStatusSummary::from_tor_status(&status);
    summary.readiness_state = TorReadinessState::ReadyFromOptInCheck.as_str().to_string();
    summary.user_safe_message =
        "Tor readiness reported from explicit local status file (Tor was not spawned).".to_string();
    summary.write_to_path(path)?;
    Ok(summary)
}

impl NativeTorStatusSummary {
    pub fn to_tor_status(&self) -> TorStatus {
        let kind = match self.tor_status.as_str() {
            "not_configured" => TorStatusKind::NotConfigured,
            "stopped" => TorStatusKind::Stopped,
            "starting" => TorStatusKind::Starting,
            "bootstrapping" => TorStatusKind::Bootstrapping,
            "ready" => TorStatusKind::Ready,
            "failed" => TorStatusKind::Failed,
            "stopping" => TorStatusKind::Stopping,
            _ => TorStatusKind::NotConfigured,
        };

        TorStatus {
            kind,
            bootstrap: TorBootstrapProgress {
                percent: self.bootstrap_percent,
                phase: self.bootstrap_phase.clone(),
                safe_message: self.user_safe_message.clone(),
            },
            message: TorStatusMessage::new(&self.user_safe_message),
            error: if self.error_message.is_empty() {
                None
            } else {
                Some(ltor_tor::TorStatusError::new(
                    "status_file",
                    &self.error_message,
                ))
            },
            socks_proxy: ltor_tor::SocksProxyConfig::new(&self.socks_host, self.socks_port),
            tor_required: self.tor_required,
            clearnet_fallback_allowed: false,
        }
    }
}

fn env_flag_enabled(name: &str) -> bool {
    match std::env::var(name) {
        Ok(value) => matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "yes"),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::io::Write;

    #[test]
    fn default_readiness_is_false_without_opt_in() {
        if std::env::var("LTOR_TOR_READINESS_FROM_STATUS").is_ok() {
            return;
        }

        let resolver = TorReadinessResolver::from_env().with_use_status_file(false);
        let readiness = resolver.resolve();

        assert_eq!(readiness.readiness_state, "not_configured");
        assert!(!readiness.can_browse);
        assert!(readiness.browsing_locked);
        assert!(!readiness.tor_spawned);
    }

    #[test]
    fn missing_status_file_with_opt_in_is_unavailable() {
        let temp =
            std::env::temp_dir().join(format!("ltor-tor-readiness-missing-{}", std::process::id()));
        let resolver = TorReadinessResolver {
            use_status_file: true,
            status_path: temp.join("missing-tor-status.json"),
        };

        let readiness = resolver.resolve();
        assert_eq!(readiness.readiness_state, "unavailable");
        assert!(!readiness.can_browse);
    }

    #[test]
    fn malformed_status_file_with_opt_in_is_unavailable() {
        let temp = std::env::temp_dir().join(format!(
            "ltor-tor-readiness-malformed-{}",
            std::process::id()
        ));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status.json");
        let mut file = fs::File::create(&path).expect("temp status file");
        write!(file, "{{not json").expect("write malformed json");

        let resolver = TorReadinessResolver {
            use_status_file: true,
            status_path: path.clone(),
        };
        let readiness = resolver.resolve();
        assert_eq!(readiness.readiness_state, "unavailable");
        assert!(!readiness.can_browse);

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir(temp);
    }

    #[test]
    fn explicit_ready_status_changes_readiness_reporting() {
        let temp =
            std::env::temp_dir().join(format!("ltor-tor-readiness-ready-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        prepare_ready_status_file(&path).expect("ready status should be written");

        let resolver = TorReadinessResolver {
            use_status_file: true,
            status_path: path.clone(),
        };
        let readiness = resolver.resolve();
        assert_eq!(readiness.readiness_state, "ready_from_opt_in_check");
        assert!(readiness.can_browse);
        assert!(!readiness.browsing_locked);

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir(temp);
    }

    #[test]
    fn ready_status_does_not_imply_tor_spawned() {
        let temp =
            std::env::temp_dir().join(format!("ltor-tor-readiness-spawn-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        prepare_ready_status_file(&path).expect("ready status should be written");

        let resolver = TorReadinessResolver {
            use_status_file: true,
            status_path: path,
        };
        let readiness = resolver.resolve();
        assert!(readiness.can_browse);
        assert!(!readiness.tor_spawned);

        let _ = fs::remove_dir_all(temp);
    }

    #[test]
    fn readiness_json_round_trip() {
        let summary = TorReadinessSummary {
            readiness_state: "not_configured".to_string(),
            can_browse: false,
            browsing_locked: true,
            status_file_present: false,
            status_file_label: "generated/tor_status.json".to_string(),
            tor_status: "stopped".to_string(),
            readiness_source: "default_placeholder".to_string(),
            tor_spawned: false,
        };
        let json = serde_json::to_string_pretty(&summary).expect("serialize");
        let parsed: TorReadinessSummary =
            serde_json::from_str(&json).expect("readiness json should parse");
        assert_eq!(parsed, summary);
    }
}
