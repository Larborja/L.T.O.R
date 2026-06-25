import { newIdentitySnapshot, type NewIdentityState } from "./newIdentity";
import { torStatusSnapshot } from "./torStatus";

export type NavigationDecisionKind = "allow" | "block" | "defer" | "warn_then_allow";

export type NavigationDecisionSnapshot = {
  requestedUrl: string;
  normalizedScheme: string;
  decision: NavigationDecisionKind;
  blockReason: string;
  userSafeMessage: string;
  canRetryAfterTorReady: boolean;
  requiresUserConfirmation: boolean;
};

export function evaluateNavigationPlaceholder(
  rawUrl: string,
  newIdentityState: NewIdentityState,
): NavigationDecisionSnapshot {
  const trimmed = rawUrl.trim();
  const torCanBrowse = torStatusSnapshot.can_browse;
  const newIdentityWiping =
    newIdentityState === "planning" || newIdentityState === "wiping";

  if (trimmed.length === 0) {
    return blocked(trimmed, "", "empty_url", "Navigation blocked because the address is empty.");
  }

  if (newIdentityWiping) {
    return blocked(
      trimmed,
      "",
      "new_identity_wipe_in_progress",
      "Navigation is blocked while New Identity wipe is in progress.",
    );
  }

  if (!torCanBrowse) {
    return blocked(
      trimmed,
      "",
      "tor_not_ready",
      "Browsing is locked until Tor is ready.",
      true,
    );
  }

  const scheme = extractScheme(trimmed);

  if (isExtensionScheme(scheme)) {
    return blocked(
      trimmed,
      scheme,
      "extension_url_blocked",
      "Extension URLs are blocked because browser extensions are disabled.",
    );
  }

  if (scheme === "file") {
    return blocked(
      trimmed,
      scheme,
      "file_url_blocked",
      "Local file URLs are blocked by default.",
    );
  }

  if (isExternalScheme(scheme)) {
    return blocked(
      trimmed,
      scheme,
      "external_app_launch",
      "External app links are blocked by default.",
    );
  }

  if (isTelemetryLikeUrl(trimmed)) {
    return blocked(
      trimmed,
      scheme,
      "telemetry_endpoint_blocked",
      "Telemetry, update, and debug endpoints are blocked by default.",
    );
  }

  if (isInternalBrowserUrl(trimmed)) {
    return allowed(trimmed, scheme, "Internal browser page navigation is allowed.");
  }

  if (scheme === "http") {
    return {
      requestedUrl: trimmed,
      normalizedScheme: scheme,
      decision: "warn_then_allow",
      blockReason: "",
      userSafeMessage:
        "HTTP connections may reduce transport security. Future policy may restrict them further.",
      canRetryAfterTorReady: false,
      requiresUserConfirmation: false,
    };
  }

  if (scheme === "https" || endsWithOnion(trimmed)) {
    return deferred(
      trimmed,
      scheme,
      "cef_enforcement_placeholder",
      "Navigation is permitted by policy but deferred until CEF enforcement is implemented.",
    );
  }

  return blocked(
    trimmed,
    scheme,
    "unsupported_scheme",
    "This URL scheme is not supported for navigation.",
  );
}

function blocked(
  requestedUrl: string,
  scheme: string,
  blockReason: string,
  message: string,
  canRetryAfterTorReady = false,
): NavigationDecisionSnapshot {
  return {
    requestedUrl,
    normalizedScheme: scheme,
    decision: "block",
    blockReason,
    userSafeMessage: message,
    canRetryAfterTorReady,
    requiresUserConfirmation: false,
  };
}

function allowed(
  requestedUrl: string,
  scheme: string,
  message: string,
): NavigationDecisionSnapshot {
  return {
    requestedUrl,
    normalizedScheme: scheme,
    decision: "allow",
    blockReason: "",
    userSafeMessage: message,
    canRetryAfterTorReady: false,
    requiresUserConfirmation: false,
  };
}

function deferred(
  requestedUrl: string,
  scheme: string,
  blockReason: string,
  message: string,
): NavigationDecisionSnapshot {
  return {
    requestedUrl,
    normalizedScheme: scheme,
    decision: "defer",
    blockReason,
    userSafeMessage: message,
    canRetryAfterTorReady: false,
    requiresUserConfirmation: false,
  };
}

function extractScheme(url: string): string {
  const lower = url.toLowerCase();
  const schemeEnd = lower.indexOf("://");
  if (schemeEnd === -1) {
    if (lower.startsWith("about:")) {
      return "about";
    }
    if (lower.startsWith("ltor:")) {
      return "ltor";
    }
    return "https";
  }
  return lower.slice(0, schemeEnd);
}

function isExtensionScheme(scheme: string): boolean {
  return (
    scheme === "chrome-extension" ||
    scheme === "moz-extension" ||
    scheme === "extension" ||
    scheme === "ms-browser-extension"
  );
}

function isExternalScheme(scheme: string): boolean {
  return (
    scheme === "mailto" ||
    scheme === "tel" ||
    scheme === "sms" ||
    scheme === "smsto" ||
    scheme === "geo" ||
    scheme === "intent"
  );
}

function isInternalBrowserUrl(url: string): boolean {
  const lower = url.toLowerCase();
  return lower === "about:blank" || lower === "about:newtab" || lower.startsWith("ltor:");
}

function isTelemetryLikeUrl(url: string): boolean {
  const lower = url.toLowerCase();
  return (
    lower.includes("telemetry") ||
    lower.includes("metrics") ||
    lower.includes("crashreport") ||
    lower.includes("safebrowsing") ||
    lower.includes("/debug/")
  );
}

function endsWithOnion(url: string): boolean {
  return url.toLowerCase().includes(".onion");
}

export function navigationDecisionLabel(decision: NavigationDecisionKind): string {
  switch (decision) {
    case "allow":
      return "Allow";
    case "block":
      return "Block";
    case "defer":
      return "Defer";
    case "warn_then_allow":
      return "Warn then allow";
  }
}

export const defaultAddressBarValue = "https://example.onion";
