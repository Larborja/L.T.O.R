export type EnforcementStateSnapshot = {
  enforcement_state: string;
  policy_loaded: boolean;
  tor_required: boolean;
  tor_status: string;
  can_browse: boolean;
  can_navigate: boolean;
  can_download: boolean;
  new_identity_allowed: boolean;
  shutdown_allowed: boolean;
  policy_reload_allowed: boolean;
  new_identity_state: string;
  failure_message: string;
  user_safe_message: string;
  placeholder_only: boolean;
  bridge_mode: string;
};

export type ActionGateSampleSnapshot = {
  enforcement_state: string;
  tor_status: string;
  tor_can_browse: boolean;
  sample_navigation_https_decision: string;
  sample_navigation_https_reason: string;
  sample_navigation_file_decision: string;
  sample_navigation_file_reason: string;
  sample_download_decision: string;
  sample_new_identity_decision: string;
  placeholder_only: boolean;
  bridge_mode: string;
};

// Aligned with apps/desktop/native/generated/enforcement_state.json.
export const enforcementStateSnapshot: EnforcementStateSnapshot = {
  enforcement_state: "waiting_for_tor",
  policy_loaded: true,
  tor_required: true,
  tor_status: "stopped",
  can_browse: false,
  can_navigate: false,
  can_download: false,
  new_identity_allowed: true,
  shutdown_allowed: true,
  policy_reload_allowed: false,
  new_identity_state: "idle",
  failure_message: "",
  user_safe_message: "Tor is stopped. Browsing remains locked until Tor is ready.",
  placeholder_only: true,
  bridge_mode: "json_file_placeholder",
};

// Aligned with apps/desktop/native/generated/action_gate_summary.json (top-level fields).
export const actionGateSampleSnapshot: ActionGateSampleSnapshot = {
  enforcement_state: "waiting_for_tor",
  tor_status: "stopped",
  tor_can_browse: false,
  sample_navigation_https_decision: "defer",
  sample_navigation_https_reason: "tor_not_ready",
  sample_navigation_file_decision: "defer",
  sample_navigation_file_reason: "tor_not_ready",
  sample_download_decision: "defer",
  sample_new_identity_decision: "allow",
  placeholder_only: true,
  bridge_mode: "json_file_placeholder",
};

export function enforcementStateDisplayLabel(state: string): string {
  return state
    .split("_")
    .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
    .join(" ");
}
