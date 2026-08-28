export type StartPageState =
  | "locked_waiting_for_tor"
  | "ready_placeholder"
  | "failed"
  | "wiping_session"
  | "shutdown";

export type StartPageSnapshot = {
  page_state: StartPageState;
  browsing_locked: boolean;
  security_level: string;
  new_identity_state: string;
  user_facing_title: string;
  user_facing_message: string;
  primary_action_label: string;
  secondary_action_label: string;
  warning_disclaimer: string;
  internal_reason_code: string;
  navigation_sample: {
    requested_url: string;
    decision: string;
    internal_reason: string;
    user_safe_message: string;
  };
  placeholder_only: boolean;
};

const START_PAGE_LABELS: Record<StartPageState, string> = {
  locked_waiting_for_tor: "Locked waiting for Tor",
  ready_placeholder: "Ready placeholder",
  failed: "Failed",
  wiping_session: "Wiping session",
  shutdown: "Shutdown",
};

// Static placeholder snapshot aligned with apps/desktop/native/generated/start_page_summary.json.
export const startPageSnapshot: StartPageSnapshot = {
  page_state: "locked_waiting_for_tor",
  browsing_locked: true,
  security_level: "standard",
  new_identity_state: "idle",
  user_facing_title: "Browsing locked — Tor-first routing pending",
  user_facing_message:
    "Lethe Browser reduces traceability by routing through Tor, but Tor is not ready in this placeholder build (Tor is stopped. Browsing remains locked until Tor is ready.). Browsing stays locked until bootstrap completes in a future runtime integration. Runtime planning: runtime_disabled.",
  primary_action_label: "Wait for Tor",
  secondary_action_label: "Plan New Identity",
  warning_disclaimer:
    "Lethe Browser reduces common privacy and tracking risks but does not guarantee anonymity against all adversaries.",
  internal_reason_code: "start_page_locked_waiting_for_tor",
  navigation_sample: {
    requested_url: "https://example.com",
    decision: "defer",
    internal_reason: "tor_not_ready",
    user_safe_message:
      "Tor is stopped. Browsing remains locked until Tor is ready.",
  },
  placeholder_only: true,
};

export function startPageDisplayLabel(state: StartPageState): string {
  return START_PAGE_LABELS[state] ?? state;
}

export function startPageBrowsingLabel(snapshot: StartPageSnapshot): string {
  return snapshot.browsing_locked
    ? "Browsing locked until Tor is ready."
    : "Browsing preview unlocked (placeholder only).";
}
