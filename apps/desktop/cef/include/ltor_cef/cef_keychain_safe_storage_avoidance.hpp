#pragma once

#include <iosfwd>
#include <string>
#include <vector>

namespace ltor_cef {

/// A single Chromium command-line switch used to avoid macOS Keychain /
/// Chromium Safe Storage prompts during private-alpha CEF runs.
///
/// The switch name is stored WITHOUT the leading "--"; boolean switches leave
/// `value` empty. `rationale` documents why the switch is private-alpha safe.
struct CefKeychainAvoidanceSwitch {
  std::string name;
  std::string value;
  std::string rationale;
};

/// Locked Keychain / Chromium Safe Storage avoidance diagnostics for
/// private-alpha CEF runs. These fields describe conservative intent only; they
/// do not guarantee that a Keychain prompt can never occur, and they do not
/// confirm the app, browsing, Tor bootstrap, proxy application, or leak safety.
struct CefKeychainSafeStorageAvoidanceSummary {
  bool cef_keychain_safe_storage_avoidance_present = true;
  bool cef_keychain_safe_storage_avoidance_enabled = true;
  std::string cef_keychain_safe_storage_avoidance_enforcement_mode = "private_alpha_scaffold";
  /// Best-effort intent; still requires manual validation to confirm.
  bool cef_keychain_safe_storage_prompt_expected = false;
  bool cef_keychain_access_requested_by_ltor = false;
  bool cef_keychain_secret_storage_allowed = false;
  bool cef_chromium_safe_storage_dependency_allowed = false;
  /// True only when the real CEF command-line hook is compiled/wired in.
  bool cef_keychain_safe_storage_handler_hook_wired = false;
  bool cef_keychain_password_store_basic_switch_enabled = true;
  /// macOS-targeted; ignored (harmless) by Chromium on other platforms.
  bool cef_keychain_use_mock_keychain_switch_enabled = true;
  bool cef_keychain_secret_persistence_allowed = false;
  bool cef_keychain_custom_crypto_used = false;
  bool manual_validation_required = true;
};

/// Returns the conservative list of Chromium command-line switches that avoid
/// Keychain / Chromium Safe Storage usage during private-alpha runs. Pure and
/// platform-independent so it can be inspected/tested without linking libcef.
std::vector<CefKeychainAvoidanceSwitch> cef_keychain_safe_storage_avoidance_switches();

CefKeychainSafeStorageAvoidanceSummary build_cef_keychain_safe_storage_avoidance_summary();

CefKeychainSafeStorageAvoidanceSummary apply_cef_keychain_safe_storage_avoidance_defaults(
    CefKeychainSafeStorageAvoidanceSummary summary);

void print_cef_keychain_safe_storage_avoidance_report(
    std::ostream& output,
    const CefKeychainSafeStorageAvoidanceSummary& summary);

/// Documents the private-alpha Keychain / Safe Storage avoidance approach.
///
/// The previous local app-run retry triggered a macOS Keychain / Chromium Safe
/// Storage prompt (userCanceledErr -128 after denial) and the app closed on its
/// own. L.T.O.R must not depend on the macOS Keychain for private-alpha browser
/// storage, and must not intentionally request Keychain access. This scaffold
/// prefers conservative, documented Chromium switches over any custom crypto or
/// secret persistence.
class CefKeychainSafeStorageAvoidanceScaffold {
 public:
  static CefKeychainSafeStorageAvoidanceSummary locked_defaults();

  /// True when the summary avoids Keychain / Safe Storage by default: avoidance
  /// present + enabled, no intentional Keychain access, no secret storage, no
  /// Safe Storage dependency, no secret persistence, and no custom crypto.
  static bool avoids_keychain_by_default(
      const CefKeychainSafeStorageAvoidanceSummary& summary);
};

}  // namespace ltor_cef
