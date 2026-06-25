export type TorStatusSnapshot = {
  tor_required: boolean;
  tor_status: string;
  bootstrap_percent: number;
  bootstrap_phase: string;
  socks_host: string;
  socks_port: number;
  error_message: string;
  user_safe_message: string;
  can_browse: boolean;
  bridge_mode: string;
};

const TOR_STATUS_LABELS: Record<string, string> = {
  not_configured: "Not configured",
  stopped: "Stopped",
  starting: "Starting",
  bootstrapping: "Bootstrapping",
  ready: "Ready",
  failed: "Failed",
  stopping: "Stopping",
};

// Static placeholder snapshot aligned with apps/desktop/native/generated/tor_status.json.
export const torStatusSnapshot: TorStatusSnapshot = {
  tor_required: true,
  tor_status: "stopped",
  bootstrap_percent: 0,
  bootstrap_phase: "idle",
  socks_host: "127.0.0.1",
  socks_port: 9050,
  error_message: "",
  user_safe_message: "Tor is stopped. Browsing remains locked until Tor is ready.",
  can_browse: false,
  bridge_mode: "json_file_placeholder",
};

export function torStatusDisplayLabel(status: string): string {
  return TOR_STATUS_LABELS[status] ?? status;
}

export function torStatusTone(
  snapshot: TorStatusSnapshot,
): "waiting" | "ready" | "blocked" {
  if (snapshot.tor_status === "ready" && snapshot.can_browse) {
    return "ready";
  }

  if (snapshot.tor_status === "failed") {
    return "blocked";
  }

  return "waiting";
}
