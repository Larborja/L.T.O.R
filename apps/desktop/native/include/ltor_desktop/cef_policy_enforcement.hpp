#pragma once

#include <iosfwd>
#include <string>
#include <vector>

namespace ltor_desktop {

struct AppConfig;

/// Policy area coordinated by the CEF enforcement plan.
enum class CefPolicyArea {
  TorNetwork,
  Storage,
  Fingerprint,
  TrackerBlocking,
  SiteIsolation,
  Navigation,
  Downloads,
};

const char* cef_policy_area_label(CefPolicyArea area);

/// Whether a hook is planned, missing SDK wiring, or falsely active.
enum class CefEnforcementStatus {
  Planned,
  NotImplemented,
  SdkPresentNotWired,
};

const char* cef_enforcement_status_label(CefEnforcementStatus status);

/// A single future CEF/Chromium enforcement hook.
struct PlannedCefHook {
  CefPolicyArea area;
  std::string hook_name;
  std::string cef_integration_point;
  std::string rust_policy_source;
  CefEnforcementStatus status;
  std::string notes;
};

/// Alias used by the scaffolding API for individual enforcement points.
using CefEnforcementPoint = PlannedCefHook;

/// Compile-safe plan mapping Rust policy modules to future CEF handlers.
struct CefPolicyEnforcementPlan {
  std::vector<PlannedCefHook> hooks;
  bool cef_sdk_configured;
  bool enforcement_active;

  static CefPolicyEnforcementPlan build_placeholder_plan(bool cef_sdk_configured);

  std::size_t hook_count_for_area(CefPolicyArea area) const;
  std::size_t planned_hook_count() const;
  std::size_t not_implemented_hook_count() const;

  bool claims_active_enforcement() const;
};

CefPolicyEnforcementPlan build_cef_policy_enforcement_plan(const AppConfig& config);

void print_cef_policy_enforcement_summary(std::ostream& output,
                                          const CefPolicyEnforcementPlan& plan);

}  // namespace ltor_desktop
