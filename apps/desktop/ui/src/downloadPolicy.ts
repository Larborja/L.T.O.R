import { type NewIdentityState } from "./newIdentity";
import { torStatusSnapshot } from "./torStatus";

export type DownloadDecisionKind =
  | "allow"
  | "block"
  | "defer_until_tor_ready"
  | "warn_then_allow"
  | "require_user_confirmation";

export type DownloadPolicySnapshot = {
  resumeMode: "same_session_only";
  metadataPersistenceAllowed: false;
  crossSessionResumeDisabled: true;
  wipePartialOnNewIdentity: true;
  wipePartialOnClose: true;
  disclaimer: string;
};

export type DownloadDecisionSnapshot = {
  requestedUrl: string;
  decision: DownloadDecisionKind;
  riskLevel: string;
  resumeMode: string;
  metadataPersistenceAllowed: boolean;
  userSafeMessage: string;
  requiresUserConfirmation: boolean;
  wipeOnNewIdentity: boolean;
};

export const downloadPolicySnapshot: DownloadPolicySnapshot = {
  resumeMode: "same_session_only",
  metadataPersistenceAllowed: false,
  crossSessionResumeDisabled: true,
  wipePartialOnNewIdentity: true,
  wipePartialOnClose: true,
  disclaimer:
    "Download metadata is not persisted by default. Resume after browser close is disabled by default.",
};

export const defaultDownloadPreviewUrl = "https://example.onion/archive.zip";

export function evaluateDownloadPlaceholder(
  rawUrl: string,
  newIdentityState: NewIdentityState,
): DownloadDecisionSnapshot {
  const trimmed = rawUrl.trim();
  const torCanBrowse = torStatusSnapshot.can_browse;
  const newIdentityWiping =
    newIdentityState === "planning" || newIdentityState === "wiping";

  if (trimmed.length === 0) {
    return blocked(trimmed, "Download blocked because the URL is empty.");
  }

  if (newIdentityWiping) {
    return blocked(
      trimmed,
      "Downloads are blocked while New Identity wipe is in progress.",
    );
  }

  if (!torCanBrowse) {
    return deferred(trimmed, "Downloads are deferred until Tor is ready.");
  }

  const lower = trimmed.toLowerCase();
  const scheme = lower.includes("://") ? lower.split("://")[0] : "https";

  if (scheme === "magnet" || scheme === "mailto" || scheme === "tel") {
    return blocked(
      trimmed,
      "External app download schemes are blocked by default.",
      true,
    );
  }

  if (scheme === "file") {
    return blocked(trimmed, "Local file downloads are blocked by default.");
  }

  if (
    lower.endsWith(".exe") ||
    lower.endsWith(".msi") ||
    lower.endsWith(".dmg") ||
    lower.endsWith(".apk")
  ) {
    return requireConfirmation(
      trimmed,
      "high",
      "This download type may be dangerous. Future policy may require explicit user confirmation.",
    );
  }

  if (scheme === "http") {
    return warnThenAllow(
      trimmed,
      "medium",
      "HTTP downloads may reduce transport security. Future policy may restrict them further.",
    );
  }

  if (scheme === "https" || lower.includes(".onion")) {
    return allowed(
      trimmed,
      lower.includes(".onion") ? "medium" : "low",
      lower.includes(".onion")
        ? "Onion service downloads are allowed when Tor is ready."
        : "HTTPS downloads are allowed when Tor is ready.",
    );
  }

  return blocked(trimmed, "This download request is not allowed by the current policy.");
}

function blocked(
  requestedUrl: string,
  message: string,
  requiresUserConfirmation = false,
): DownloadDecisionSnapshot {
  return {
    requestedUrl,
    decision: "block",
    riskLevel: "unknown",
    resumeMode: downloadPolicySnapshot.resumeMode,
    metadataPersistenceAllowed: false,
    userSafeMessage: message,
    requiresUserConfirmation,
    wipeOnNewIdentity: downloadPolicySnapshot.wipePartialOnNewIdentity,
  };
}

function deferred(requestedUrl: string, message: string): DownloadDecisionSnapshot {
  return {
    requestedUrl,
    decision: "defer_until_tor_ready",
    riskLevel: "unknown",
    resumeMode: downloadPolicySnapshot.resumeMode,
    metadataPersistenceAllowed: false,
    userSafeMessage: message,
    requiresUserConfirmation: false,
    wipeOnNewIdentity: downloadPolicySnapshot.wipePartialOnNewIdentity,
  };
}

function allowed(
  requestedUrl: string,
  riskLevel: string,
  message: string,
): DownloadDecisionSnapshot {
  return {
    requestedUrl,
    decision: "allow",
    riskLevel,
    resumeMode: downloadPolicySnapshot.resumeMode,
    metadataPersistenceAllowed: false,
    userSafeMessage: message,
    requiresUserConfirmation: false,
    wipeOnNewIdentity: downloadPolicySnapshot.wipePartialOnNewIdentity,
  };
}

function warnThenAllow(
  requestedUrl: string,
  riskLevel: string,
  message: string,
): DownloadDecisionSnapshot {
  return {
    requestedUrl,
    decision: "warn_then_allow",
    riskLevel,
    resumeMode: downloadPolicySnapshot.resumeMode,
    metadataPersistenceAllowed: false,
    userSafeMessage: message,
    requiresUserConfirmation: false,
    wipeOnNewIdentity: downloadPolicySnapshot.wipePartialOnNewIdentity,
  };
}

function requireConfirmation(
  requestedUrl: string,
  riskLevel: string,
  message: string,
): DownloadDecisionSnapshot {
  return {
    requestedUrl,
    decision: "require_user_confirmation",
    riskLevel,
    resumeMode: downloadPolicySnapshot.resumeMode,
    metadataPersistenceAllowed: false,
    userSafeMessage: message,
    requiresUserConfirmation: true,
    wipeOnNewIdentity: downloadPolicySnapshot.wipePartialOnNewIdentity,
  };
}

export function downloadDecisionLabel(decision: DownloadDecisionKind): string {
  switch (decision) {
    case "allow":
      return "Allow";
    case "block":
      return "Block";
    case "defer_until_tor_ready":
      return "Defer until Tor ready";
    case "warn_then_allow":
      return "Warn then allow";
    case "require_user_confirmation":
      return "Require confirmation";
  }
}
