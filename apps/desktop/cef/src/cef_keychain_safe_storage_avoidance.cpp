#include "ltor_cef/cef_keychain_safe_storage_avoidance.hpp"

#include <ostream>
#include <utility>

namespace ltor_cef {

std::vector<CefKeychainAvoidanceSwitch> cef_keychain_safe_storage_avoidance_switches() {
  // Both switches are documented, widely-used Chromium switches. They are not
  // invented here. See docs/cef-keychain-safe-storage-avoidance.md for exact
  // upstream references and why each is private-alpha safe.
  //
  // - password-store=basic: forces the "basic" password store backend instead
  //   of the OS keychain/keyring backend, so Chromium does not reach for the
  //   macOS Keychain to encrypt a (never-used) password store.
  // - use-mock-keychain: on macOS, makes OSCrypt use an in-memory mock keychain
  //   instead of the real macOS Keychain, avoiding the Chromium Safe Storage
  //   prompt. Harmless (ignored) on non-macOS platforms.
  return {
      CefKeychainAvoidanceSwitch{
          "password-store",
          "basic",
          "Use the basic (non-OS) password store backend; L.T.O.R stores no passwords and "
          "keeps ephemeral profile/cache, so no Keychain/keyring backend is needed.",
      },
      CefKeychainAvoidanceSwitch{
          "use-mock-keychain",
          "",
          "macOS: route OSCrypt through an in-memory mock keychain instead of the real macOS "
          "Keychain to avoid Chromium Safe Storage prompts during private-alpha runs.",
      },
  };
}

CefKeychainSafeStorageAvoidanceSummary build_cef_keychain_safe_storage_avoidance_summary() {
  return apply_cef_keychain_safe_storage_avoidance_defaults(
      CefKeychainSafeStorageAvoidanceScaffold::locked_defaults());
}

CefKeychainSafeStorageAvoidanceSummary apply_cef_keychain_safe_storage_avoidance_defaults(
    CefKeychainSafeStorageAvoidanceSummary summary) {
  summary.cef_keychain_safe_storage_avoidance_present = true;
  summary.cef_keychain_safe_storage_avoidance_enabled = true;
  summary.cef_keychain_safe_storage_avoidance_enforcement_mode = "private_alpha_scaffold";
  summary.cef_keychain_safe_storage_prompt_expected = false;
  summary.cef_keychain_access_requested_by_ltor = false;
  summary.cef_keychain_secret_storage_allowed = false;
  summary.cef_chromium_safe_storage_dependency_allowed = false;
  // The real command-line hook is only compiled/wired when libcef is linked.
#ifdef LTOR_CEF_LIBCEF_LINKED
  summary.cef_keychain_safe_storage_handler_hook_wired = true;
#else
  summary.cef_keychain_safe_storage_handler_hook_wired = false;
#endif
  summary.cef_keychain_password_store_basic_switch_enabled = true;
  summary.cef_keychain_use_mock_keychain_switch_enabled = true;
  summary.cef_keychain_secret_persistence_allowed = false;
  summary.cef_keychain_custom_crypto_used = false;
  summary.manual_validation_required = true;
  return summary;
}

void print_cef_keychain_safe_storage_avoidance_report(
    std::ostream& output,
    const CefKeychainSafeStorageAvoidanceSummary& summary) {
  output << "\n== CEF Keychain / Chromium Safe Storage avoidance (private-alpha scaffold) ==\n";
  output << "  cef_keychain_safe_storage_avoidance_present: "
         << (summary.cef_keychain_safe_storage_avoidance_present ? "true" : "false") << '\n';
  output << "  cef_keychain_safe_storage_avoidance_enabled: "
         << (summary.cef_keychain_safe_storage_avoidance_enabled ? "true" : "false") << '\n';
  output << "  cef_keychain_safe_storage_avoidance_enforcement_mode: "
         << summary.cef_keychain_safe_storage_avoidance_enforcement_mode << '\n';
  output << "  cef_keychain_safe_storage_prompt_expected: "
         << (summary.cef_keychain_safe_storage_prompt_expected ? "true" : "false") << '\n';
  output << "  cef_keychain_access_requested_by_ltor: "
         << (summary.cef_keychain_access_requested_by_ltor ? "true" : "false") << '\n';
  output << "  cef_keychain_secret_storage_allowed: "
         << (summary.cef_keychain_secret_storage_allowed ? "true" : "false") << '\n';
  output << "  cef_chromium_safe_storage_dependency_allowed: "
         << (summary.cef_chromium_safe_storage_dependency_allowed ? "true" : "false") << '\n';
  output << "  cef_keychain_safe_storage_handler_hook_wired: "
         << (summary.cef_keychain_safe_storage_handler_hook_wired ? "true" : "false") << '\n';
  output << "  cef_keychain_password_store_basic_switch_enabled: "
         << (summary.cef_keychain_password_store_basic_switch_enabled ? "true" : "false") << '\n';
  output << "  cef_keychain_use_mock_keychain_switch_enabled: "
         << (summary.cef_keychain_use_mock_keychain_switch_enabled ? "true" : "false") << '\n';
  output << "  cef_keychain_secret_persistence_allowed: "
         << (summary.cef_keychain_secret_persistence_allowed ? "true" : "false") << '\n';
  output << "  cef_keychain_custom_crypto_used: "
         << (summary.cef_keychain_custom_crypto_used ? "true" : "false") << '\n';
  output << "  manual_validation_required: "
         << (summary.manual_validation_required ? "true" : "false") << '\n';
  for (const auto& avoidance_switch : cef_keychain_safe_storage_avoidance_switches()) {
    output << "  switch: --" << avoidance_switch.name;
    if (!avoidance_switch.value.empty()) {
      output << '=' << avoidance_switch.value;
    }
    output << " (" << avoidance_switch.rationale << ")\n";
  }
  output << "  Note: previous local app-run retry triggered a macOS Keychain / Chromium Safe "
            "Storage prompt; access was denied (userCanceledErr -128) and the app closed.\n";
  output << "  Note: L.T.O.R does not depend on the macOS Keychain for private-alpha browser "
            "storage and does not intentionally request Keychain access.\n";
  output << "  Note: no passwords, cookies, tokens, or browser secrets are stored; profile/cache "
            "remain ephemeral and no custom crypto is used.\n";
  output << "  Note: avoidance is conservative and best-effort; it does not guarantee a Keychain "
            "prompt can never occur. Manual validation required.\n";
  output << "  Note: external browsing remains gated/fail-closed; Tor routing is not active.\n";
}

CefKeychainSafeStorageAvoidanceSummary
CefKeychainSafeStorageAvoidanceScaffold::locked_defaults() {
  CefKeychainSafeStorageAvoidanceSummary summary;
  return apply_cef_keychain_safe_storage_avoidance_defaults(std::move(summary));
}

bool CefKeychainSafeStorageAvoidanceScaffold::avoids_keychain_by_default(
    const CefKeychainSafeStorageAvoidanceSummary& summary) {
  return summary.cef_keychain_safe_storage_avoidance_present
         && summary.cef_keychain_safe_storage_avoidance_enabled
         && summary.cef_keychain_safe_storage_avoidance_enforcement_mode == "private_alpha_scaffold"
         && !summary.cef_keychain_safe_storage_prompt_expected
         && !summary.cef_keychain_access_requested_by_ltor
         && !summary.cef_keychain_secret_storage_allowed
         && !summary.cef_chromium_safe_storage_dependency_allowed
         && !summary.cef_keychain_secret_persistence_allowed
         && !summary.cef_keychain_custom_crypto_used
         && summary.manual_validation_required;
}

}  // namespace ltor_cef
