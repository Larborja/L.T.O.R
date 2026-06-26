use serde::{Deserialize, Serialize};

use crate::{
    wire_local_tor_readiness, CefDownloadGateAdapter, CefNavigationGateAdapter,
    CefPermissionGateAdapter, CefProtocolGateAdapter, CefStartPagePlan, CefTorProxyAdapter,
    FingerprintRuntimePreferencesAdapter, NativeActionGateSummary, NativeBridgeError,
    NativeNewIdentitySummary, NativePolicySummary, NativeStartPageSummary, NativeTorRuntimeSummary,
    NativeTorStatusSummary, RuntimeLeakValidationAdapter, StorageIsolationAdapter,
    TorReadinessSummary, APP_NAME,
};
use ltor_core::text_avoids_guaranteed_anonymity_claims;
use ltor_tor::runtime::tor_spawn_enabled;

pub const DEFAULT_RUNTIME_INTEGRATION_RELATIVE_PATH: &str =
    "apps/desktop/native/generated/runtime_integration_summary.json";

pub const PROJECT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Stable cross-component runtime integration summary for local demos and release notes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeIntegrationSummary {
    pub project_name: String,
    pub project_version: String,
    pub prototype_state: String,
    pub experimental_disclaimer: String,
    pub native_policy_bridge_available: bool,
    pub action_gate_available: bool,
    pub navigation_gate_available: bool,
    pub download_gate_available: bool,
    pub tor_runtime_plan_available: bool,
    pub cef_runtime_plan_available: bool,
    pub start_page_available: bool,
    pub storage_wipe_plan_available: bool,
    pub fingerprint_policy_available: bool,
    pub tracker_policy_available: bool,
    pub isolation_policy_available: bool,
    pub tor_spawned: bool,
    pub cef_runtime_active: bool,
    pub browsing_locked: bool,
    pub can_browse: bool,
    pub backend_required: bool,
    pub database_required: bool,
    pub tor_status: String,
    #[serde(default = "default_tor_readiness_state")]
    pub tor_readiness_state: String,
    #[serde(default)]
    pub tor_readiness_source: String,
    #[serde(default)]
    pub tor_readiness_status_file_present: bool,
    pub tor_runtime_phase: String,
    pub cef_runtime_launch: String,
    pub cef_first_window_attempt_available: bool,
    pub cef_action_gate_before_start_page: bool,
    #[serde(default)]
    pub cef_navigation_gate_available: bool,
    #[serde(default)]
    pub cef_navigation_sample_decision: String,
    #[serde(default)]
    pub cef_navigation_sample_reason: String,
    #[serde(default)]
    pub cef_download_gate_available: bool,
    #[serde(default)]
    pub cef_download_sample_decision: String,
    #[serde(default)]
    pub cef_download_sample_reason: String,
    #[serde(default)]
    pub cef_permission_gate_available: bool,
    #[serde(default)]
    pub cef_permission_sample_decision: String,
    #[serde(default)]
    pub cef_permission_sample_reason: String,
    #[serde(default)]
    pub cef_protocol_gate_available: bool,
    #[serde(default)]
    pub cef_protocol_sample_decision: String,
    #[serde(default)]
    pub cef_protocol_sample_reason: String,
    #[serde(default)]
    pub cef_proxy_settings_available: bool,
    #[serde(default)]
    pub cef_proxy_mode: String,
    #[serde(default)]
    pub cef_proxy_reason_code: String,
    #[serde(default)]
    pub cef_proxy_socks_endpoint: String,
    #[serde(default)]
    pub cef_proxy_clearnet_fallback_allowed: bool,
    #[serde(default)]
    pub storage_isolation_available: bool,
    #[serde(default)]
    pub storage_mode: String,
    #[serde(default)]
    pub storage_profile_path_label: String,
    #[serde(default)]
    pub storage_download_metadata_policy: String,
    #[serde(default)]
    pub storage_secure_deletion_claimed: bool,
    #[serde(default)]
    pub storage_new_identity_cleanup_available: bool,
    #[serde(default)]
    pub fingerprint_runtime_preferences_available: bool,
    #[serde(default)]
    pub fingerprint_mode: String,
    #[serde(default)]
    pub fingerprint_webrtc_policy: String,
    #[serde(default)]
    pub fingerprint_complete_protection_claimed: bool,
    #[serde(default)]
    pub fingerprint_runtime_enforcement_active: bool,
    pub cef_sdk_layout_valid: bool,
    pub cef_start_page_source: String,
    pub cef_start_page_load_mode: String,
    pub cef_start_page_configured: String,
    pub start_page_state: String,
    pub enforcement_state: String,
    pub navigation_sample_decision: String,
    pub navigation_sample_reason: String,
    pub download_sample_decision: String,
    pub download_sample_reason: String,
    pub start_page_title: String,
    pub no_guaranteed_anonymity_claim: bool,
    #[serde(default)]
    pub runtime_leak_validation_available: bool,
    #[serde(default)]
    pub leak_validation_anonymity_guaranteed: bool,
    #[serde(default)]
    pub leak_validation_leak_free_claimed: bool,
    #[serde(default)]
    pub leak_validation_ci_static_count: usize,
}

impl RuntimeIntegrationSummary {
    pub fn default_placeholder_summary() -> Result<Self, NativeBridgeError> {
        let policy = NativePolicySummary::load_from_default_policy()?;
        let (readiness, tor_status) = wire_local_tor_readiness()?;
        let tor_runtime = NativeTorRuntimeSummary::from_current_env();
        let action_gate = NativeActionGateSummary::default_placeholder_summary()?;
        let start_page = NativeStartPageSummary::default_placeholder_summary()?;
        let new_identity = NativeNewIdentitySummary::default_placeholder_summary()?;
        let cef_start_page =
            CefStartPagePlan::default_about_blank_plan().unwrap_or_else(|_| CefStartPagePlan {
                configured_start_page: "about:blank".to_string(),
                resolved_target: "about:blank".to_string(),
                source: crate::CefStartPageSource::AboutBlank,
                gate_decision: "allow".to_string(),
                gate_reason: "internal_start_page".to_string(),
                load_mode: crate::CefStartPageLoadMode::PlaceholderOnly,
                browsing_locked: true,
                action_gate_before_start_page: true,
            });
        let cef_navigation = CefNavigationGateAdapter::default_placeholder_summary()
            .unwrap_or_else(|_| crate::CefNavigationGateSummary {
                tor_readiness_state: readiness.readiness_state.clone(),
                tor_can_browse: false,
                browsing_locked: true,
                placeholder_only: true,
                sample_https_decision: "defer".to_string(),
                sample_https_reason: "tor_not_ready".to_string(),
                sample_file_decision: "block".to_string(),
                sample_file_reason: "unsafe_file_url".to_string(),
                sample_about_blank_decision: "allow".to_string(),
                sample_about_blank_reason: "internal_start_page".to_string(),
                sample_local_start_page_decision: "allow".to_string(),
                sample_local_start_page_reason: "local_start_page".to_string(),
            });
        let cef_download =
            CefDownloadGateAdapter::default_placeholder_summary().unwrap_or_else(|_| {
                crate::CefDownloadGateSummary {
                    tor_readiness_state: readiness.readiness_state.clone(),
                    tor_can_browse: false,
                    browsing_locked: true,
                    placeholder_only: true,
                    auto_open_allowed: false,
                    metadata_persistence_allowed: false,
                    resume_mode: "same_session_only".to_string(),
                    sample_https_decision: "defer".to_string(),
                    sample_https_reason: "tor_not_ready".to_string(),
                    sample_file_decision: "block".to_string(),
                    sample_file_reason: "unsafe_file_url".to_string(),
                    sample_internal_asset_decision: "allow".to_string(),
                    sample_internal_asset_reason: "internal_local_asset".to_string(),
                }
            });

        let cef_permission = CefPermissionGateAdapter::default_placeholder_summary()
            .unwrap_or_else(|_| crate::CefPermissionGateSummary {
                tor_readiness_state: readiness.readiness_state.clone(),
                tor_can_browse: false,
                browsing_locked: true,
                placeholder_only: true,
                sample_geolocation_decision: "block".to_string(),
                sample_geolocation_reason: "sensitive_permission_blocked".to_string(),
                sample_camera_decision: "block".to_string(),
                sample_camera_reason: "sensitive_permission_blocked".to_string(),
                sample_popup_decision: "block".to_string(),
                sample_popup_reason: "popup_blocked".to_string(),
                sample_unknown_decision: "block".to_string(),
                sample_unknown_reason: "permission_denied_by_default".to_string(),
                sample_local_dev_decision: "defer".to_string(),
                sample_local_dev_reason: "local_dev_permission_placeholder".to_string(),
            });
        let cef_protocol =
            CefProtocolGateAdapter::default_placeholder_summary().unwrap_or_else(|_| {
                crate::CefProtocolGateSummary {
                    tor_readiness_state: readiness.readiness_state.clone(),
                    tor_can_browse: false,
                    browsing_locked: true,
                    placeholder_only: true,
                    sample_mailto_decision: "block".to_string(),
                    sample_mailto_reason: "external_protocol_blocked".to_string(),
                    sample_magnet_decision: "block".to_string(),
                    sample_magnet_reason: "external_protocol_blocked".to_string(),
                    sample_javascript_decision: "block".to_string(),
                    sample_javascript_reason: "unsafe_scheme".to_string(),
                    sample_file_decision: "block".to_string(),
                    sample_file_reason: "unsafe_file_url".to_string(),
                    sample_unknown_scheme_decision: "block".to_string(),
                    sample_unknown_scheme_reason: "external_protocol_blocked".to_string(),
                }
            });

        let cef_tor_proxy =
            CefTorProxyAdapter::default_placeholder_summary().unwrap_or_else(|_| {
                let planning = ltor_tor::CefTorProxyPlanningDiagnostics::scaffold_defaults();
                crate::CefTorProxySummary {
                    proxy_mode: "tor_socks_planned".to_string(),
                    socks_host: ltor_core::DEFAULT_TOR_SOCKS_HOST.to_string(),
                    socks_port: ltor_core::DEFAULT_TOR_SOCKS_PORT,
                    socks_endpoint: format!(
                        "{}:{}",
                        ltor_core::DEFAULT_TOR_SOCKS_HOST,
                        ltor_core::DEFAULT_TOR_SOCKS_PORT
                    ),
                    dns_over_socks: true,
                    clearnet_fallback_allowed: false,
                    proxy_bypass_list: Vec::new(),
                    source: "default".to_string(),
                    tor_readiness_state: readiness.readiness_state.clone(),
                    tor_can_browse: false,
                    browsing_locked: true,
                    external_browsing_allowed: false,
                    placeholder_only: true,
                    reason_code: "proxy_not_configured".to_string(),
                    intended_proxy_server_flag: planning.intended_proxy_server_flag,
                    intended_host_resolver_rules: planning.intended_host_resolver_rules.to_string(),
                    intended_proxy_enforcement: "placeholder_only".to_string(),
                    cef_proxy_mode: planning.cef_proxy_mode.to_string(),
                    cef_proxy_scheme: planning.cef_proxy_scheme.to_string(),
                    cef_proxy_host_label: planning.cef_proxy_host_label,
                    cef_proxy_port_label: planning.cef_proxy_port_label,
                    cef_proxy_dns_mode: planning.cef_proxy_dns_mode.to_string(),
                    cef_proxy_bypass_list_policy: planning.cef_proxy_bypass_list_policy.to_string(),
                    cef_proxy_applied_to_command_line: planning.cef_proxy_applied_to_command_line,
                    cef_proxy_enforcement_enabled: planning.cef_proxy_enforcement_enabled,
                    cef_proxy_requires_tor_bootstrap: planning.cef_proxy_requires_tor_bootstrap,
                    cef_proxy_waits_for_tor_ready: planning.cef_proxy_waits_for_tor_ready,
                    cef_external_browsing_unlocked: planning.cef_external_browsing_unlocked,
                }
            });

        let storage_isolation = StorageIsolationAdapter::default_placeholder_summary()
            .unwrap_or_else(|_| crate::StorageIsolationSummary {
                storage_mode: "ephemeral_session".to_string(),
                profile_root_path_label: "build/local-storage-demo/sessions/placeholder/profile"
                    .to_string(),
                cache_path_label: "build/local-storage-demo/sessions/placeholder/cache".to_string(),
                cookies_storage_policy: "session_only_not_persisted".to_string(),
                local_storage_policy: "ephemeral_not_persisted".to_string(),
                history_policy: "not_persisted".to_string(),
                download_metadata_policy: "not_persisted".to_string(),
                session_resume_policy: "session_only_disabled".to_string(),
                new_identity_cleanup_available: true,
                cleanup_method: crate::CLEANUP_METHOD_BEST_EFFORT.to_string(),
                secure_deletion_claimed: false,
                persistent_storage_disabled: true,
                placeholder_only: true,
                session_wipe_in_progress: false,
                user_data_path_label: "build/local-storage-demo/sessions/placeholder/profile"
                    .to_string(),
                persist_session_cookies: false,
                persist_user_preferences: false,
                download_metadata_persistence: false,
                new_identity_planned_steps: Vec::new(),
            });

        let fingerprint_runtime =
            FingerprintRuntimePreferencesAdapter::default_placeholder_summary().unwrap_or_else(
                |_| crate::FingerprintRuntimePreferencesSummary {
                    fingerprint_mode: "standard".to_string(),
                    security_level: "standard".to_string(),
                    webrtc_policy: "disabled".to_string(),
                    media_devices_policy: "disabled".to_string(),
                    geolocation_policy: "blocked_by_default".to_string(),
                    notifications_policy: "blocked_by_default".to_string(),
                    clipboard_policy: "deferred_placeholder".to_string(),
                    canvas_policy: "restricted".to_string(),
                    webgl_policy: "restricted".to_string(),
                    language_policy: "normalized".to_string(),
                    timezone_policy: "normalized".to_string(),
                    user_agent_policy: "normalized".to_string(),
                    hardware_concurrency_policy: "normalized".to_string(),
                    device_memory_policy: "normalized".to_string(),
                    fonts_policy: "restricted".to_string(),
                    fingerprint_surface_reduction_enabled: true,
                    complete_protection_claimed: false,
                    policy_planned: true,
                    preference_scaffold_present: true,
                    runtime_enforcement_active: false,
                    enforcement_phase: "not_complete_protection".to_string(),
                    placeholder_only: true,
                    tor_readiness_state: readiness.readiness_state.clone(),
                    tor_can_browse: false,
                    browsing_locked: true,
                    intended_disable_webrtc_flag: "--disable-webrtc".to_string(),
                    intended_webgl_policy_flag: "webgl_policy=restricted".to_string(),
                    intended_timezone_override: "UTC".to_string(),
                    intended_language_override: "en-US".to_string(),
                },
            );

        Ok(Self::enrich_with_leak_validation(
            Self::from_components(
                &policy,
                &readiness,
                &tor_status,
                &tor_runtime,
                &action_gate,
                &start_page,
                &new_identity,
                &cef_start_page,
                &cef_navigation,
                &cef_download,
                &cef_permission,
                &cef_protocol,
                &cef_tor_proxy,
                &storage_isolation,
                &fingerprint_runtime,
            ),
            &policy,
            &cef_tor_proxy,
            &fingerprint_runtime,
            &storage_isolation,
            &new_identity,
        ))
    }

    fn enrich_with_leak_validation(
        mut summary: Self,
        policy: &NativePolicySummary,
        proxy: &crate::CefTorProxySummary,
        fingerprint: &crate::FingerprintRuntimePreferencesSummary,
        storage: &crate::StorageIsolationSummary,
        new_identity: &NativeNewIdentitySummary,
    ) -> Self {
        let leak_validation = RuntimeLeakValidationAdapter::build_summary(
            policy,
            &summary,
            proxy,
            fingerprint,
            storage,
            new_identity,
        );
        summary.runtime_leak_validation_available = true;
        summary.leak_validation_anonymity_guaranteed = leak_validation.anonymity_guaranteed;
        summary.leak_validation_leak_free_claimed = leak_validation.leak_free_claimed;
        summary.leak_validation_ci_static_count = leak_validation.ci_static_check_count;
        summary
    }

    fn from_components(
        policy: &NativePolicySummary,
        readiness: &TorReadinessSummary,
        tor_status: &NativeTorStatusSummary,
        tor_runtime: &NativeTorRuntimeSummary,
        action_gate: &NativeActionGateSummary,
        start_page: &NativeStartPageSummary,
        new_identity: &NativeNewIdentitySummary,
        cef_start_page: &CefStartPagePlan,
        cef_navigation: &crate::CefNavigationGateSummary,
        cef_download: &crate::CefDownloadGateSummary,
        cef_permission: &crate::CefPermissionGateSummary,
        cef_protocol: &crate::CefProtocolGateSummary,
        cef_tor_proxy: &crate::CefTorProxySummary,
        storage_isolation: &crate::StorageIsolationSummary,
        fingerprint_runtime: &crate::FingerprintRuntimePreferencesSummary,
    ) -> Self {
        Self {
            project_name: APP_NAME.to_string(),
            project_version: PROJECT_VERSION.to_string(),
            prototype_state: "visible_dashboards_local_dry_runs".to_string(),
            experimental_disclaimer: format!(
                "{} Experimental prototype — does not guarantee anonymity.",
                APP_NAME
            ),
            native_policy_bridge_available: true,
            action_gate_available: action_gate.policy_loaded,
            navigation_gate_available: true,
            download_gate_available: true,
            tor_runtime_plan_available: true,
            cef_runtime_plan_available: true,
            start_page_available: true,
            storage_wipe_plan_available: new_identity.requires_storage_wipe,
            fingerprint_policy_available: !policy.fingerprint_protection_level.is_empty(),
            tracker_policy_available: policy.tracker_blocking_enabled,
            isolation_policy_available: policy.site_isolation_enabled,
            tor_spawned: tor_spawn_enabled(),
            cef_runtime_active: false,
            browsing_locked: readiness.browsing_locked || start_page.browsing_locked,
            can_browse: readiness.can_browse,
            backend_required: false,
            database_required: false,
            tor_status: tor_status.tor_status.clone(),
            tor_readiness_state: readiness.readiness_state.clone(),
            tor_readiness_source: readiness.readiness_source.clone(),
            tor_readiness_status_file_present: readiness.status_file_present,
            tor_runtime_phase: tor_runtime.launch_phase.clone(),
            cef_runtime_launch: "placeholder_only".to_string(),
            cef_first_window_attempt_available: false,
            cef_action_gate_before_start_page: true,
            cef_navigation_gate_available: true,
            cef_navigation_sample_decision: cef_navigation.sample_https_decision.clone(),
            cef_navigation_sample_reason: cef_navigation.sample_https_reason.clone(),
            cef_download_gate_available: true,
            cef_download_sample_decision: cef_download.sample_https_decision.clone(),
            cef_download_sample_reason: cef_download.sample_https_reason.clone(),
            cef_permission_gate_available: true,
            cef_permission_sample_decision: cef_permission.sample_geolocation_decision.clone(),
            cef_permission_sample_reason: cef_permission.sample_geolocation_reason.clone(),
            cef_protocol_gate_available: true,
            cef_protocol_sample_decision: cef_protocol.sample_mailto_decision.clone(),
            cef_protocol_sample_reason: cef_protocol.sample_mailto_reason.clone(),
            cef_proxy_settings_available: true,
            cef_proxy_mode: cef_tor_proxy.proxy_mode.clone(),
            cef_proxy_reason_code: cef_tor_proxy.reason_code.clone(),
            cef_proxy_socks_endpoint: cef_tor_proxy.socks_endpoint.clone(),
            cef_proxy_clearnet_fallback_allowed: cef_tor_proxy.clearnet_fallback_allowed,
            storage_isolation_available: true,
            storage_mode: storage_isolation.storage_mode.clone(),
            storage_profile_path_label: storage_isolation.profile_root_path_label.clone(),
            storage_download_metadata_policy: storage_isolation.download_metadata_policy.clone(),
            storage_secure_deletion_claimed: storage_isolation.secure_deletion_claimed,
            storage_new_identity_cleanup_available: storage_isolation
                .new_identity_cleanup_available,
            fingerprint_runtime_preferences_available: true,
            fingerprint_mode: fingerprint_runtime.fingerprint_mode.clone(),
            fingerprint_webrtc_policy: fingerprint_runtime.webrtc_policy.clone(),
            fingerprint_complete_protection_claimed: fingerprint_runtime
                .complete_protection_claimed,
            fingerprint_runtime_enforcement_active: fingerprint_runtime.runtime_enforcement_active,
            cef_sdk_layout_valid: false,
            cef_start_page_source: cef_start_page.source.as_str().to_string(),
            cef_start_page_load_mode: cef_start_page.load_mode.as_str().to_string(),
            cef_start_page_configured: cef_start_page.configured_start_page.clone(),
            start_page_state: start_page.page_state.clone(),
            enforcement_state: start_page.enforcement_state.enforcement_state.clone(),
            navigation_sample_decision: action_gate.sample_navigation_https_decision.clone(),
            navigation_sample_reason: action_gate.sample_navigation_https_reason.clone(),
            download_sample_decision: action_gate.sample_download_decision.clone(),
            download_sample_reason: action_gate.sample_download_reason.clone(),
            start_page_title: start_page.user_facing_title.clone(),
            no_guaranteed_anonymity_claim: text_avoids_guaranteed_anonymity_claims(
                &start_page.warning_disclaimer,
            ) && policy.does_not_claim_guaranteed_anonymity(),
            runtime_leak_validation_available: false,
            leak_validation_anonymity_guaranteed: false,
            leak_validation_leak_free_claimed: false,
            leak_validation_ci_static_count: 0,
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, NativeBridgeError> {
        serde_json::to_string_pretty(self).map_err(NativeBridgeError::from_serialize)
    }

    pub fn format_local_integration_report(&self) -> String {
        let mut output = String::new();
        output.push_str("L.T.O.R local runtime integration report\n");
        output.push_str(&format!(
            "Project: {} v{}\n",
            self.project_name, self.project_version
        ));
        output.push_str(&format!("Prototype state: {}\n", self.prototype_state));
        output.push_str(&format!("{}\n\n", self.experimental_disclaimer));

        output.push_str("== Component availability ==\n");
        output.push_str(&format_bool_line(
            "native_policy_bridge",
            self.native_policy_bridge_available,
        ));
        output.push_str(&format_bool_line("action_gate", self.action_gate_available));
        output.push_str(&format_bool_line(
            "navigation_gate",
            self.navigation_gate_available,
        ));
        output.push_str(&format_bool_line(
            "download_gate",
            self.download_gate_available,
        ));
        output.push_str(&format_bool_line(
            "tor_runtime_plan",
            self.tor_runtime_plan_available,
        ));
        output.push_str(&format_bool_line(
            "cef_runtime_plan",
            self.cef_runtime_plan_available,
        ));
        output.push_str(&format_bool_line("start_page", self.start_page_available));
        output.push_str(&format_bool_line(
            "storage_wipe_plan",
            self.storage_wipe_plan_available,
        ));
        output.push_str(&format_bool_line(
            "fingerprint_policy",
            self.fingerprint_policy_available,
        ));
        output.push_str(&format_bool_line(
            "tracker_policy",
            self.tracker_policy_available,
        ));
        output.push_str(&format_bool_line(
            "isolation_policy",
            self.isolation_policy_available,
        ));
        output.push('\n');

        output.push_str("== Runtime defaults ==\n");
        output.push_str(&format!("  tor_spawned: {}\n", self.tor_spawned));
        output.push_str(&format!(
            "  cef_runtime_active: {}\n",
            self.cef_runtime_active
        ));
        output.push_str(&format!("  browsing_locked: {}\n", self.browsing_locked));
        output.push_str(&format!("  can_browse: {}\n", self.can_browse));
        output.push_str("  backend_required: false\n");
        output.push_str("  database_required: false\n\n");

        output.push_str("== Integrated status ==\n");
        output.push_str(&format!("  tor_status: {}\n", self.tor_status));
        output.push_str(&format!(
            "  tor_readiness_state: {}\n",
            self.tor_readiness_state
        ));
        output.push_str(&format!(
            "  tor_readiness_source: {}\n",
            self.tor_readiness_source
        ));
        output.push_str(&format!(
            "  tor_readiness_status_file_present: {}\n",
            self.tor_readiness_status_file_present
        ));
        output.push_str(&format!(
            "  tor_runtime_phase: {}\n",
            self.tor_runtime_phase
        ));
        output.push_str(&format!(
            "  cef_runtime_launch: {}\n",
            self.cef_runtime_launch
        ));
        output.push_str(&format!(
            "  cef_first_window_attempt_available: {}\n",
            self.cef_first_window_attempt_available
        ));
        output.push_str(&format!(
            "  cef_action_gate_before_start_page: {}\n",
            self.cef_action_gate_before_start_page
        ));
        output.push_str(&format!(
            "  cef_navigation_gate_available: {}\n",
            self.cef_navigation_gate_available
        ));
        output.push_str(&format!(
            "  cef_navigation_sample: {} ({})\n",
            self.cef_navigation_sample_decision, self.cef_navigation_sample_reason
        ));
        output.push_str(&format!(
            "  cef_download_gate_available: {}\n",
            self.cef_download_gate_available
        ));
        output.push_str(&format!(
            "  cef_download_sample: {} ({})\n",
            self.cef_download_sample_decision, self.cef_download_sample_reason
        ));
        output.push_str(&format!(
            "  cef_permission_gate_available: {}\n",
            self.cef_permission_gate_available
        ));
        output.push_str(&format!(
            "  cef_permission_sample: {} ({})\n",
            self.cef_permission_sample_decision, self.cef_permission_sample_reason
        ));
        output.push_str(&format!(
            "  cef_protocol_gate_available: {}\n",
            self.cef_protocol_gate_available
        ));
        output.push_str(&format!(
            "  cef_protocol_sample: {} ({})\n",
            self.cef_protocol_sample_decision, self.cef_protocol_sample_reason
        ));
        output.push_str(&format!(
            "  cef_proxy_settings_available: {}\n",
            self.cef_proxy_settings_available
        ));
        output.push_str(&format!(
            "  cef_proxy_mode: {} ({})\n",
            self.cef_proxy_mode, self.cef_proxy_reason_code
        ));
        output.push_str(&format!(
            "  cef_proxy_socks_endpoint: {}\n",
            self.cef_proxy_socks_endpoint
        ));
        output.push_str(&format!(
            "  cef_proxy_clearnet_fallback_allowed: {}\n",
            self.cef_proxy_clearnet_fallback_allowed
        ));
        output.push_str(&format!(
            "  storage_isolation_available: {}\n",
            self.storage_isolation_available
        ));
        output.push_str(&format!("  storage_mode: {}\n", self.storage_mode));
        output.push_str(&format!(
            "  storage_profile_path_label: {}\n",
            self.storage_profile_path_label
        ));
        output.push_str(&format!(
            "  storage_download_metadata_policy: {}\n",
            self.storage_download_metadata_policy
        ));
        output.push_str(&format!(
            "  storage_secure_deletion_claimed: {}\n",
            self.storage_secure_deletion_claimed
        ));
        output.push_str(&format!(
            "  storage_new_identity_cleanup_available: {}\n",
            self.storage_new_identity_cleanup_available
        ));
        output.push_str(&format!(
            "  fingerprint_runtime_preferences_available: {}\n",
            self.fingerprint_runtime_preferences_available
        ));
        output.push_str(&format!(
            "  fingerprint_mode: {} (webrtc: {})\n",
            self.fingerprint_mode, self.fingerprint_webrtc_policy
        ));
        output.push_str(&format!(
            "  fingerprint_complete_protection_claimed: {}\n",
            self.fingerprint_complete_protection_claimed
        ));
        output.push_str(&format!(
            "  fingerprint_runtime_enforcement_active: {}\n",
            self.fingerprint_runtime_enforcement_active
        ));
        output.push_str(&format!(
            "  cef_sdk_layout_valid: {}\n",
            self.cef_sdk_layout_valid
        ));
        output.push_str(&format!(
            "  cef_start_page_source: {}\n",
            self.cef_start_page_source
        ));
        output.push_str(&format!(
            "  cef_start_page_load_mode: {}\n",
            self.cef_start_page_load_mode
        ));
        output.push_str(&format!(
            "  cef_start_page_configured: {}\n",
            self.cef_start_page_configured
        ));
        output.push_str(&format!("  start_page_state: {}\n", self.start_page_state));
        output.push_str(&format!("  start_page_title: {}\n", self.start_page_title));
        output.push_str(&format!(
            "  enforcement_state: {}\n",
            self.enforcement_state
        ));
        output.push_str(&format!(
            "  navigation_sample: {} ({})\n",
            self.navigation_sample_decision, self.navigation_sample_reason
        ));
        output.push_str(&format!(
            "  download_sample: {} ({})\n",
            self.download_sample_decision, self.download_sample_reason
        ));
        output.push_str(&format!(
            "  runtime_leak_validation_available: {}\n",
            self.runtime_leak_validation_available
        ));
        output.push_str(&format!(
            "  leak_validation_anonymity_guaranteed: {}\n",
            self.leak_validation_anonymity_guaranteed
        ));
        output.push_str(&format!(
            "  leak_validation_leak_free_claimed: {}\n",
            self.leak_validation_leak_free_claimed
        ));
        output.push_str(&format!(
            "  leak_validation_ci_static_count: {}\n\n",
            self.leak_validation_ci_static_count
        ));

        output.push_str("== Before real browsing ==\n");
        output.push_str("  - Tor process supervision and live tor_status.json updates\n");
        output.push_str("  - CEF CefInitialize and real browser window\n");
        output.push_str("  - Runtime policy enforcement through CEF hooks\n");
        output.push_str("  - Unrestricted external browsing (CEF enforcement still placeholder)\n");
        output.push_str("  - Runtime leak validation\n\n");

        output.push_str("Privacy note: does not guarantee anonymity against all adversaries.\n");
        output.push_str("Docs: docs/runtime-integration.md\n");

        output
    }

    pub fn does_not_claim_guaranteed_anonymity(&self) -> bool {
        self.no_guaranteed_anonymity_claim
            && text_avoids_guaranteed_anonymity_claims(&self.experimental_disclaimer)
            && text_avoids_guaranteed_anonymity_claims(&self.start_page_title)
    }
}

fn format_bool_line(label: &str, available: bool) -> String {
    format!(
        "  {label}: {}\n",
        if available { "available" } else { "pending" }
    )
}

fn default_tor_readiness_state() -> String {
    "not_configured".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_integration_summary_reports_locked_browsing() {
        let summary =
            RuntimeIntegrationSummary::default_placeholder_summary().expect("summary should build");

        assert!(summary.browsing_locked);
        assert!(!summary.can_browse);
        assert_eq!(summary.tor_readiness_state, "not_configured");
        assert!(!summary.can_browse);
        assert!(!summary.tor_spawned);
        assert!(!summary.cef_runtime_active);
        assert_eq!(summary.cef_runtime_launch, "placeholder_only");
        assert!(!summary.cef_first_window_attempt_available);
        assert!(summary.cef_action_gate_before_start_page);
        assert!(!summary.cef_sdk_layout_valid);
        assert_eq!(summary.cef_start_page_source, "about_blank");
        assert_eq!(summary.cef_start_page_load_mode, "placeholder_only");
        assert_eq!(summary.cef_start_page_configured, "about:blank");
        assert!(!summary.backend_required);
        assert!(!summary.database_required);
        assert_eq!(summary.cef_proxy_mode, "tor_socks_planned");
        assert!(!summary.cef_proxy_clearnet_fallback_allowed);
        assert_eq!(summary.cef_proxy_reason_code, "proxy_not_configured");
        assert_eq!(summary.storage_mode, "ephemeral_session");
        assert!(!summary.storage_secure_deletion_claimed);
        assert!(summary.storage_new_identity_cleanup_available);
        assert_eq!(summary.fingerprint_mode, "standard");
        assert!(!summary.fingerprint_complete_protection_claimed);
        assert!(!summary.fingerprint_runtime_enforcement_active);
        assert_eq!(summary.fingerprint_webrtc_policy, "disabled");
    }

    #[test]
    fn default_integration_summary_marks_core_bridges_available() {
        let summary =
            RuntimeIntegrationSummary::default_placeholder_summary().expect("summary should build");

        assert!(summary.native_policy_bridge_available);
        assert!(summary.action_gate_available);
        assert!(summary.navigation_gate_available);
        assert!(summary.download_gate_available);
        assert!(summary.tor_runtime_plan_available);
        assert!(summary.cef_runtime_plan_available);
        assert!(summary.start_page_available);
        assert!(summary.storage_wipe_plan_available);
        assert!(summary.fingerprint_policy_available);
        assert!(summary.tracker_policy_available);
        assert!(summary.isolation_policy_available);
    }

    #[test]
    fn integration_report_avoids_unsafe_claims() {
        let summary =
            RuntimeIntegrationSummary::default_placeholder_summary().expect("summary should build");
        let report = summary.format_local_integration_report();

        assert!(summary.does_not_claim_guaranteed_anonymity());
        assert!(report.contains("does not guarantee anonymity"));
        assert!(!report.to_ascii_lowercase().contains("untraceable"));
        assert!(!report.to_ascii_lowercase().contains("guaranteed anonymous"));
    }

    #[test]
    fn explicit_ready_status_file_changes_integration_reporting() {
        use std::fs;

        let temp =
            std::env::temp_dir().join(format!("ltor-integration-readiness-{}", std::process::id()));
        let _ = fs::create_dir_all(&temp);
        let path = temp.join("tor_status_ready.json");
        let tor_status =
            crate::prepare_ready_status_file(&path).expect("ready status should be written");
        let resolver = crate::TorReadinessResolver::new()
            .with_use_status_file(true)
            .with_status_path(&path);
        let readiness = resolver.resolve();
        let policy = NativePolicySummary::load_from_default_policy().expect("policy");
        let app_policy = ltor_core::load_default_policy().expect("app policy");
        let tor_runtime = NativeTorRuntimeSummary::from_current_env();
        let mut machine = crate::NativeEnforcementStateMachine::from_default_startup_placeholder()
            .expect("startup");
        machine
            .update_tor_status(tor_status.to_tor_status())
            .expect("tor status should apply");
        let adapter = crate::NativeActionGateAdapter::new(machine);
        let action_gate = NativeActionGateSummary::from_adapter(&adapter);
        let start_page = NativeStartPageSummary::compose_with_readiness(
            &policy,
            &tor_status,
            &tor_runtime,
            &crate::NativeEnforcementStateSummary::from_state_machine(adapter.machine()),
            &action_gate,
            &readiness,
        );
        let new_identity =
            NativeNewIdentitySummary::default_placeholder_summary().expect("new identity");
        let cef_start_page =
            CefStartPagePlan::default_about_blank_plan().unwrap_or_else(|_| CefStartPagePlan {
                configured_start_page: "about:blank".to_string(),
                resolved_target: "about:blank".to_string(),
                source: crate::CefStartPageSource::AboutBlank,
                gate_decision: "allow".to_string(),
                gate_reason: "internal_start_page".to_string(),
                load_mode: crate::CefStartPageLoadMode::PlaceholderOnly,
                browsing_locked: true,
                action_gate_before_start_page: true,
            });
        let cef_navigation = CefNavigationGateAdapter::from_action_gate(
            adapter.clone(),
            readiness.readiness_state.clone(),
            false,
        )
        .build_summary();
        let cef_download = CefDownloadGateAdapter::from_action_gate(
            adapter.clone(),
            ltor_download_policy::DownloadPolicy::from_app_config(&app_policy.config),
            readiness.readiness_state.clone(),
            false,
        )
        .build_summary();
        let cef_permission = CefPermissionGateAdapter::from_action_gate(
            adapter.clone(),
            readiness.readiness_state.clone(),
            false,
        )
        .build_summary();
        let cef_protocol = CefProtocolGateAdapter::from_action_gate(
            adapter.clone(),
            readiness.readiness_state.clone(),
            false,
        )
        .build_summary();
        let cef_tor_proxy = CefTorProxyAdapter::from_components(
            readiness.readiness_state.clone(),
            readiness.can_browse,
            &tor_runtime,
        )
        .build_summary();
        let storage_isolation =
            StorageIsolationAdapter::default_placeholder_summary().expect("storage summary");
        let fingerprint_runtime =
            FingerprintRuntimePreferencesAdapter::default_placeholder_summary()
                .expect("fingerprint summary");
        let summary = RuntimeIntegrationSummary::enrich_with_leak_validation(
            RuntimeIntegrationSummary::from_components(
                &policy,
                &readiness,
                &tor_status,
                &tor_runtime,
                &action_gate,
                &start_page,
                &new_identity,
                &cef_start_page,
                &cef_navigation,
                &cef_download,
                &cef_permission,
                &cef_protocol,
                &cef_tor_proxy,
                &storage_isolation,
                &fingerprint_runtime,
            ),
            &policy,
            &cef_tor_proxy,
            &fingerprint_runtime,
            &storage_isolation,
            &new_identity,
        );

        let _ = fs::remove_file(path);
        let _ = fs::remove_dir_all(temp);

        assert_eq!(summary.tor_readiness_state, "ready_from_opt_in_check");
        assert!(summary.can_browse);
        assert!(!summary.browsing_locked);
        assert_eq!(
            summary.cef_navigation_sample_reason,
            "cef_enforcement_placeholder"
        );
        assert_eq!(
            summary.cef_download_sample_reason,
            "cef_enforcement_placeholder"
        );
        assert_eq!(
            summary.cef_permission_sample_reason,
            "sensitive_permission_blocked"
        );
        assert_eq!(
            summary.cef_protocol_sample_reason,
            "external_protocol_blocked"
        );
        assert_eq!(summary.cef_proxy_mode, "tor_socks_ready");
        assert!(!summary.cef_proxy_clearnet_fallback_allowed);
    }

    #[test]
    fn integration_json_round_trip() {
        let summary =
            RuntimeIntegrationSummary::default_placeholder_summary().expect("summary should build");
        let json = summary.to_json_pretty().expect("json should serialize");
        let parsed: RuntimeIntegrationSummary =
            serde_json::from_str(&json).expect("json should parse");
        assert_eq!(parsed, summary);
    }
}
