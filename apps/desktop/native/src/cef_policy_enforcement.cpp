#include "ltor_desktop/cef_policy_enforcement.hpp"

#include "ltor_desktop/app_config.hpp"

#include <iostream>

namespace ltor_desktop {

namespace {

PlannedCefHook make_hook(CefPolicyArea area,
                         const char* hook_name,
                         const char* cef_integration_point,
                         const char* rust_policy_source,
                         CefEnforcementStatus status,
                         const char* notes) {
  return PlannedCefHook{
      area,
      hook_name,
      cef_integration_point,
      rust_policy_source,
      status,
      notes,
  };
}

CefEnforcementStatus hook_status(bool cef_sdk_configured) {
  return cef_sdk_configured ? CefEnforcementStatus::SdkPresentNotWired
                            : CefEnforcementStatus::NotImplemented;
}

}  // namespace

const char* cef_policy_area_label(CefPolicyArea area) {
  switch (area) {
    case CefPolicyArea::TorNetwork:
      return "tor_network";
    case CefPolicyArea::Storage:
      return "storage";
    case CefPolicyArea::Fingerprint:
      return "fingerprint";
    case CefPolicyArea::TrackerBlocking:
      return "tracker_blocking";
    case CefPolicyArea::SiteIsolation:
      return "site_isolation";
    case CefPolicyArea::Navigation:
      return "navigation";
    case CefPolicyArea::Downloads:
      return "downloads";
  }

  return "unknown";
}

const char* cef_enforcement_status_label(CefEnforcementStatus status) {
  switch (status) {
    case CefEnforcementStatus::Planned:
      return "planned";
    case CefEnforcementStatus::NotImplemented:
      return "not_implemented";
    case CefEnforcementStatus::SdkPresentNotWired:
      return "sdk_present_not_wired";
  }

  return "unknown";
}

CefPolicyEnforcementPlan CefPolicyEnforcementPlan::build_placeholder_plan(
    bool cef_sdk_configured) {
  const CefEnforcementStatus status = hook_status(cef_sdk_configured);

  CefPolicyEnforcementPlan plan{
      {},
      cef_sdk_configured,
      false,
  };

  plan.hooks = {
      make_hook(CefPolicyArea::TorNetwork, "tor_socks_proxy",
                "CefSettings.cache_path + CefRequestContext proxy configuration",
                "ltor-network-policy", status,
                "Route browsing through Tor SOCKS proxy only."),
      make_hook(CefPolicyArea::TorNetwork, "socks_host_port",
                "CefRequestContext::SetPreference(proxy settings)",
                "ltor-tor + ltor-native-bridge", status,
                "Bind proxy to loopback SOCKS host/port from policy summary."),
      make_hook(CefPolicyArea::TorNetwork, "no_clearnet_fallback",
                "Network service + proxy policy guards",
                "ltor-network-policy", status,
                "Block direct clear-net fallback when Tor is required."),
      make_hook(CefPolicyArea::TorNetwork, "dns_leak_prevention",
                "CefSettings + Chromium DNS flags",
                "ltor-network-policy", status,
                "Disable unsafe DNS prefetch and direct resolution paths."),
      make_hook(CefPolicyArea::TorNetwork, "webrtc_ip_leak_prevention",
                "Chromium WebRTC disable switches",
                "ltor-fingerprint-policy + ltor-network-policy", status,
                "Disable WebRTC surfaces that can bypass Tor routing."),
      make_hook(CefPolicyArea::TorNetwork, "background_service_blocking",
                "CefRequestHandler / network service request filters",
                "ltor-tracker-policy", status,
                "Block background service requests outside Tor policy."),

      make_hook(CefPolicyArea::Storage, "ephemeral_profile_directory",
                "CefSettings.user_data_path (session profile root)",
                "ltor-storage-policy", status,
                "Use per-session profile directory under validated app storage root."),
      make_hook(CefPolicyArea::Storage, "session_only_cache",
                "CefSettings + cache size / persistence flags",
                "ltor-storage-policy", status,
                "Disable persistent HTTP/media cache beyond active session."),
      make_hook(CefPolicyArea::Storage, "cookie_clearing",
                "CefCookieManager::DeleteCookies",
                "ltor-storage-policy + ltor-session", status,
                "Clear cookies on New Identity and close."),
      make_hook(CefPolicyArea::Storage, "local_storage_clearing",
                "Chromium storage partition wipe hooks",
                "ltor-storage-policy", status,
                "Clear localStorage during wipe flows."),
      make_hook(CefPolicyArea::Storage, "indexeddb_clearing",
                "Chromium IndexedDB storage deletion",
                "ltor-storage-policy", status,
                "Clear IndexedDB during wipe flows."),
      make_hook(CefPolicyArea::Storage, "service_worker_clearing",
                "Service worker unregister + cache storage wipe",
                "ltor-storage-policy", status,
                "Clear service workers during wipe flows."),
      make_hook(CefPolicyArea::Storage, "permissions_clearing",
                "CefPermissionHandler / content settings store",
                "ltor-storage-policy", status,
                "Clear site permissions during wipe flows."),
      make_hook(CefPolicyArea::Storage, "downloads_metadata_clearing",
                "Download manager metadata store wipe",
                "ltor-download-policy + ltor-storage-policy", status,
                "Avoid persistent download metadata by default."),

      make_hook(CefPolicyArea::Fingerprint, "webrtc_disabled",
                "Chromium --disable-webrtc / feature policy",
                "ltor-fingerprint-policy", status,
                "Disable WebRTC by default."),
      make_hook(CefPolicyArea::Fingerprint, "webgl_restricted",
                "Chromium WebGL / GPU feature policy",
                "ltor-fingerprint-policy", status,
                "Restrict or disable WebGL exposure."),
      make_hook(CefPolicyArea::Fingerprint, "canvas_permission_gate",
                "Permission request handler + canvas readback policy",
                "ltor-fingerprint-policy", status,
                "Gate canvas fingerprinting surfaces."),
      make_hook(CefPolicyArea::Fingerprint, "audio_restrictions",
                "AudioContext / media fingerprint policy",
                "ltor-fingerprint-policy", status,
                "Restrict audio fingerprinting surfaces."),
      make_hook(CefPolicyArea::Fingerprint, "timezone_language_normalization",
                "CefBrowserSettings + Accept-Language overrides",
                "ltor-fingerprint-policy", status,
                "Normalize timezone and language cohort values."),
      make_hook(CefPolicyArea::Fingerprint, "user_agent_normalization",
                "CefSettings.user_agent / product version overrides",
                "ltor-fingerprint-policy", status,
                "Normalize user agent to policy cohort."),
      make_hook(CefPolicyArea::Fingerprint, "font_exposure_restrictions",
                "Chromium font enumeration restrictions",
                "ltor-fingerprint-policy", status,
                "Limit font enumeration fingerprinting."),
      make_hook(CefPolicyArea::Fingerprint, "window_size_letterboxing",
                "Views / window metrics bucketing",
                "ltor-fingerprint-policy", status,
                "Bucket or letterbox window metrics."),
      make_hook(CefPolicyArea::Fingerprint, "media_devices_blocking",
                "navigator.mediaDevices policy",
                "ltor-fingerprint-policy", status,
                "Block or restrict media device enumeration."),

      make_hook(CefPolicyArea::TrackerBlocking, "request_interception",
                "CefRequestHandler::OnBeforeResourceLoad",
                "ltor-tracker-policy", status,
                "Intercept navigations and subresource requests."),
      make_hook(CefPolicyArea::TrackerBlocking, "third_party_classification",
                "Request context + origin classification",
                "ltor-tracker-policy", status,
                "Classify first-party vs third-party requests."),
      make_hook(CefPolicyArea::TrackerBlocking, "cookie_policy",
                "CefCookieManager third-party cookie blocking",
                "ltor-tracker-policy", status,
                "Block third-party cookies by default."),
      make_hook(CefPolicyArea::TrackerBlocking, "filter_list_placeholder",
                "Built-in blocking rules + future filter lists",
                "ltor-tracker-policy", status,
                "Apply built-in tracker rules before external lists."),
      make_hook(CefPolicyArea::TrackerBlocking, "redirect_tracker_placeholder",
                "Redirect chain inspection",
                "ltor-tracker-policy", status,
                "Block redirect tracker patterns."),
      make_hook(CefPolicyArea::TrackerBlocking, "social_widget_blocking",
                "Subresource blocking for social widgets",
                "ltor-tracker-policy", status,
                "Block known social widget trackers."),

      make_hook(CefPolicyArea::SiteIsolation, "storage_partition_strategy",
                "Chromium storage partitions / profile scoping",
                "ltor-isolation-policy", status,
                "Partition storage per site identity."),
      make_hook(CefPolicyArea::SiteIsolation, "first_party_context_model",
                "SiteInstance / SiteInfo mapping",
                "ltor-isolation-policy", status,
                "Bind requests to first-party contexts."),
      make_hook(CefPolicyArea::SiteIsolation, "per_site_cookie_jar",
                "Cookie store partitioning",
                "ltor-isolation-policy", status,
                "Isolate cookies per site where policy requires."),
      make_hook(CefPolicyArea::SiteIsolation, "new_identity_context_clearing",
                "Storage partition reset on New Identity",
                "ltor-isolation-policy + ltor-session", status,
                "Clear site contexts during New Identity."),
      make_hook(CefPolicyArea::SiteIsolation, "tor_circuit_isolation_placeholder",
                "Future Tor circuit mapping per site/tab",
                "ltor-isolation-policy + ltor-tor", status,
                "Placeholder only; disabled by default."),

      make_hook(CefPolicyArea::Navigation, "before_browse_handler",
                "CefRequestHandler::OnBeforeBrowse",
                "ltor-navigation-policy", status,
                "Validate navigation before page load."),
      make_hook(CefPolicyArea::Navigation, "scheme_validation",
                "OnBeforeBrowse scheme checks",
                "ltor-navigation-policy", status,
                "Block file, extension, and external schemes."),
      make_hook(CefPolicyArea::Navigation, "tor_readiness_lock",
                "Navigation gate tied to Tor status bridge",
                "ltor-navigation-policy + ltor-tor", status,
                "Block navigation until Tor is Ready."),
      make_hook(CefPolicyArea::Navigation, "new_identity_wipe_lock",
                "Navigation gate during wipe",
                "ltor-navigation-policy + ltor-session", status,
                "Block navigation during New Identity wipe."),
      make_hook(CefPolicyArea::Navigation, "external_scheme_blocking",
                "OnBeforeBrowse external protocol handlers",
                "ltor-navigation-policy", status,
                "Block mailto/tel/magnet and similar schemes."),

      make_hook(CefPolicyArea::Downloads, "cef_download_handler",
                "CefDownloadHandler",
                "ltor-download-policy", status,
                "Handle download lifecycle in CEF."),
      make_hook(CefPolicyArea::Downloads, "metadata_persistence_rules",
                "Download metadata store policy",
                "ltor-download-policy", status,
                "Keep download metadata session-only by default."),
      make_hook(CefPolicyArea::Downloads, "same_session_resume_only",
                "Download resume token lifetime",
                "ltor-download-policy", status,
                "Allow resume only within active session."),
      make_hook(CefPolicyArea::Downloads, "dangerous_file_warning",
                "Download confirmation UI placeholder",
                "ltor-download-policy", status,
                "Warn on executables and risky file types."),
      make_hook(CefPolicyArea::Downloads, "partial_download_wipe",
                "Partial download cleanup on New Identity/close",
                "ltor-download-policy + ltor-session", status,
                "Wipe partial-download tracking during wipe flows."),
  };

  return plan;
}

std::size_t CefPolicyEnforcementPlan::hook_count_for_area(CefPolicyArea area) const {
  std::size_t count = 0;
  for (const auto& hook : hooks) {
    if (hook.area == area) {
      ++count;
    }
  }
  return count;
}

std::size_t CefPolicyEnforcementPlan::planned_hook_count() const {
  std::size_t count = 0;
  for (const auto& hook : hooks) {
    if (hook.status == CefEnforcementStatus::Planned) {
      ++count;
    }
  }
  return count;
}

std::size_t CefPolicyEnforcementPlan::not_implemented_hook_count() const {
  std::size_t count = 0;
  for (const auto& hook : hooks) {
    if (hook.status == CefEnforcementStatus::NotImplemented ||
        hook.status == CefEnforcementStatus::SdkPresentNotWired) {
      ++count;
    }
  }
  return count;
}

bool CefPolicyEnforcementPlan::claims_active_enforcement() const {
  return enforcement_active;
}

CefPolicyEnforcementPlan build_cef_policy_enforcement_plan(const AppConfig& config) {
  return CefPolicyEnforcementPlan::build_placeholder_plan(config.cef_sdk_configured);
}

void print_cef_policy_enforcement_summary(std::ostream& output,
                                          const CefPolicyEnforcementPlan& plan) {
  output << "CEF policy enforcement: placeholder only (not active)\n";
  output << "CEF SDK configured: " << (plan.cef_sdk_configured ? "true" : "false")
         << '\n';
  output << "Enforcement active: " << (plan.enforcement_active ? "true" : "false")
         << '\n';
  output << "Planned hooks: " << plan.hooks.size() << '\n';
  output << "Hooks not implemented: " << plan.not_implemented_hook_count() << '\n';

  const CefPolicyArea areas[] = {
      CefPolicyArea::TorNetwork,    CefPolicyArea::Storage,
      CefPolicyArea::Fingerprint,   CefPolicyArea::TrackerBlocking,
      CefPolicyArea::SiteIsolation, CefPolicyArea::Navigation,
      CefPolicyArea::Downloads,
  };

  for (const auto area : areas) {
    output << "Policy area " << cef_policy_area_label(area) << ": "
           << plan.hook_count_for_area(area) << " planned hook(s)\n";
  }

  output << "Sample planned hooks:\n";
  std::size_t printed = 0;
  for (const auto& hook : plan.hooks) {
    if (printed >= 5) {
      break;
    }

    output << "  - [" << cef_policy_area_label(hook.area) << "] " << hook.hook_name
           << " -> " << hook.cef_integration_point << " ("
           << cef_enforcement_status_label(hook.status) << ")\n";
    ++printed;
  }

  if (plan.hooks.size() > printed) {
    output << "  - ... " << (plan.hooks.size() - printed)
           << " more hooks documented in docs/cef-enforcement-plan.md\n";
  }

  output << "Privacy note: planned CEF enforcement reduces common risks but does not "
            "guarantee anonymity against all adversaries.\n";
}

}  // namespace ltor_desktop
