export type TorRuntimeLaunchPhase =
  | "disabled"
  | "available"
  | "starting"
  | "ready_placeholder";

export type TorRuntimeSnapshot = {
  runtime_enabled_by_env: boolean;
  tor_binary_configured: boolean;
  socks_host: string;
  socks_port: number;
  launch_phase: TorRuntimeLaunchPhase;
  bootstrap_status: string;
  process_id_present: boolean;
  user_safe_message: string;
  internal_reason_code: string;
  no_guaranteed_anonymity_claim: boolean;
  bridge_mode: string;
};

const LAUNCH_PHASE_LABELS: Record<TorRuntimeLaunchPhase, string> = {
  disabled: "Disabled",
  available: "Available",
  starting: "Starting",
  ready_placeholder: "Ready placeholder",
};

// Static placeholder snapshot aligned with apps/desktop/native/generated/tor_runtime_summary.json.
export const torRuntimeSnapshot: TorRuntimeSnapshot = {
  runtime_enabled_by_env: false,
  tor_binary_configured: false,
  socks_host: "127.0.0.1",
  socks_port: 9050,
  launch_phase: "disabled",
  bootstrap_status: "not_started",
  process_id_present: false,
  user_safe_message:
    "Tor runtime available placeholder — explicit opt-in is required before launch.",
  internal_reason_code: "runtime_disabled",
  no_guaranteed_anonymity_claim: true,
  bridge_mode: "json_file_placeholder",
};

export function torRuntimeDisplayLabel(phase: TorRuntimeLaunchPhase): string {
  return LAUNCH_PHASE_LABELS[phase] ?? phase;
}
