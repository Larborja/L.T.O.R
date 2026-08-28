export type PolicySummarySnapshot = {
  app_name: string;
  security_level: string;
  tor_required: boolean;
  clearnet_fallback_allowed: boolean;
  wipe_on_close: boolean;
  telemetry_enabled: boolean;
  extensions_enabled: boolean;
  webrtc_enabled: boolean;
  tracker_blocking_enabled: boolean;
  site_isolation_enabled: boolean;
  fingerprint_protection_level: string;
  tor_socks_host: string;
  tor_socks_port: number;
  privacy_disclaimer: string;
  bridge_mode: string;
};

// Aligned with apps/desktop/native/generated/policy_summary.json.
export const policySummarySnapshot: PolicySummarySnapshot = {
  app_name: "Lethe Browser",
  security_level: "standard",
  tor_required: true,
  clearnet_fallback_allowed: false,
  wipe_on_close: true,
  telemetry_enabled: false,
  extensions_enabled: false,
  webrtc_enabled: false,
  tracker_blocking_enabled: true,
  site_isolation_enabled: true,
  fingerprint_protection_level: "standard",
  tor_socks_host: "127.0.0.1",
  tor_socks_port: 9050,
  privacy_disclaimer:
    "Lethe Browser reduces common privacy and tracking risks but does not guarantee anonymity against all adversaries.",
  bridge_mode: "json_file_placeholder",
};
