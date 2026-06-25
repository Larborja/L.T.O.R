export type NewIdentityState =
  | "idle"
  | "planning"
  | "wiping"
  | "complete"
  | "failed";

export type NewIdentitySnapshot = {
  request_allowed: boolean;
  current_session_state: string;
  new_identity_state: NewIdentityState;
  planned_steps: string[];
  requires_tor_circuit_reset: boolean;
  requires_storage_wipe: boolean;
  requires_site_context_wipe: boolean;
  user_safe_warning: string;
  placeholder_only: boolean;
};

export const NEW_IDENTITY_DISCLAIMER =
  "New Identity will clear session state and prepare a fresh browsing context. It does not guarantee anonymity.";

// Static placeholder snapshot aligned with apps/desktop/native/generated/new_identity_summary.json.
export const newIdentitySnapshot: NewIdentitySnapshot = {
  request_allowed: true,
  current_session_state: "ready",
  new_identity_state: "idle",
  planned_steps: [
    "stop_or_pause_navigation",
    "close_active_tabs_placeholder",
    "clear_session_cookies_placeholder",
    "clear_http_cache_placeholder",
    "clear_local_storage_placeholder",
    "clear_indexed_db_placeholder",
    "clear_service_workers_placeholder",
    "clear_site_permissions_placeholder",
    "clear_download_metadata_placeholder",
    "clear_partial_download_tracking_placeholder",
    "clear_site_isolation_contexts_placeholder",
    "reset_in_memory_permissions_placeholder",
    "request_new_tor_circuit_placeholder",
    "reopen_clean_start_page_placeholder",
  ],
  requires_tor_circuit_reset: true,
  requires_storage_wipe: true,
  requires_site_context_wipe: true,
  user_safe_warning: NEW_IDENTITY_DISCLAIMER,
  placeholder_only: true,
};

export function formatNewIdentityStep(step: string): string {
  return step.replace(/_/g, " ");
}

export function newIdentityStateLabel(state: NewIdentityState): string {
  switch (state) {
    case "idle":
      return "Idle";
    case "planning":
      return "Planning";
    case "wiping":
      return "Wiping";
    case "complete":
      return "Complete";
    case "failed":
      return "Failed";
  }
}

export async function runNewIdentityPlaceholder(): Promise<{
  finalState: NewIdentityState;
  statusMessage: string;
}> {
  await delay(120);
  await delay(180);
  await delay(220);

  return {
    finalState: "complete",
    statusMessage:
      "New Identity planning completed. No real storage deletion or Tor circuit rotation occurred in this placeholder build.",
  };
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => {
    window.setTimeout(resolve, ms);
  });
}
