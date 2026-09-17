#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.3 lethe://home internal URL.
# Asserts SECURE scheme registration and bounded/fail-closed home docs.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/v0.1.3-lethe-home-internal-url.md"
CEF_SHARED_APP_CPP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
CEF_SCHEME_HANDLER_CPP="$ROOT/apps/desktop/cef/src/cef_lethe_scheme_handler.cpp"
CEF_RUNTIME_WINDOW_CPP="$ROOT/apps/desktop/cef/src/cef_browser_runtime_window.cpp"
CEF_PATH_A_RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
START_PAGE_RS="$ROOT/crates/ltor-native-bridge/src/cef_start_page.rs"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.3 lethe://home internal URL check"
echo "Repository: $ROOT"
echo

require_file "$DOC" "v0.1.3 lethe home doc"
require_file "$CEF_SHARED_APP_CPP" "cef shared command line app"
require_file "$CEF_SCHEME_HANDLER_CPP" "lethe scheme handler"
require_file "$CEF_RUNTIME_WINDOW_CPP" "cef browser runtime window"
require_file "$CEF_PATH_A_RUNTIME_CPP" "cef packaged path a runtime"
require_file "$START_PAGE_RS" "cef start page rust"
require_file "$PROTOTYPE" "prototype script"

doc_content="$(cat "$DOC")"
cef_shared_content="$(cat "$CEF_SHARED_APP_CPP")"
scheme_handler_content="$(cat "$CEF_SCHEME_HANDLER_CPP")"
runtime_window_content="$(cat "$CEF_RUNTIME_WINDOW_CPP")"
path_a_runtime_content="$(cat "$CEF_PATH_A_RUNTIME_CPP")"
start_page_rs_content="$(cat "$START_PAGE_RS")"
prototype_content="$(cat "$PROTOTYPE")"

# Docs: bounded home + fail-closed unknown routes + SECURE security model
require_pattern_in "$doc_content" "lethe://home" "doc: lethe home"
require_pattern_in "$doc_content" "fail closed" "doc: unknown-route fail-closed"
require_pattern_in "$doc_content" "ERR_UNKNOWN_URL_SCHEME" "doc: PO visible unknown-route result"
require_pattern_in "$doc_content" "PRODUCT_OWNER_MANUAL_VALIDATION: PASS" "doc: Product Owner manual PASS"
require_pattern_in "$doc_content" "No web-search fallback" "doc: no search fallback for unknown lethe"
require_pattern_in "$doc_content" "lethe_scheme_search_fallback_rewritten" "doc: omnibox safety net marker"
require_pattern_in "$doc_content" "bounded" "doc: home bounded"
require_pattern_in "$doc_content" "CEF_SCHEME_OPTION_SECURE" "doc: SECURE scheme option"
require_pattern_in "$doc_content" "mixed-content" "doc: mixed-content security model"
require_pattern_in "$doc_content" "not a network https origin" "doc: not network https"
require_pattern_in "$doc_content" "Tor" "doc: Tor gating unchanged"
require_pattern_in "$doc_content" "No path traversal" "doc: no path traversal"
require_pattern_in "$doc_content" "not LOCAL" "doc: rejects LOCAL"
require_pattern_in "$doc_content" "CSP_BYPASSING" "doc: mentions CSP_BYPASSING exclusion"

# Scheme registration: SECURE present; LOCAL / CSP_BYPASSING absent
require_pattern_in "$cef_shared_content" 'OnRegisterCustomSchemes' "cef shared: custom scheme registration"
require_pattern_in "$cef_shared_content" 'AddCustomScheme' "cef shared: AddCustomScheme"
require_pattern_in "$cef_shared_content" '"lethe"' "cef shared: lethe scheme name"
require_pattern_in "$cef_shared_content" 'CEF_SCHEME_OPTION_STANDARD' "cef shared: STANDARD"
require_pattern_in "$cef_shared_content" 'CEF_SCHEME_OPTION_SECURE' "cef shared: SECURE"
require_pattern_in "$cef_shared_content" 'CEF_SCHEME_OPTION_CORS_ENABLED' "cef shared: CORS_ENABLED"
require_pattern_in "$cef_shared_content" 'CEF_SCHEME_OPTION_FETCH_ENABLED' "cef shared: FETCH_ENABLED"
require_pattern_absent "$cef_shared_content" 'CEF_SCHEME_OPTION_LOCAL' "cef shared: LOCAL forbidden"
require_pattern_absent "$cef_shared_content" 'CEF_SCHEME_OPTION_CSP_BYPASSING' "cef shared: CSP_BYPASSING forbidden"

# Handler still fail-closed / home-only
require_pattern_in "$scheme_handler_content" 'make_not_found_handler' "handler: 404 fail-closed"
require_pattern_in "$scheme_handler_content" 'host != "home"' "handler: home-only host gate"
require_pattern_in "$scheme_handler_content" 'path_is_home_only' "handler: home path bound"
require_pattern_in "$scheme_handler_content" 'lethe_scheme_rejected' "handler: reject diagnostic"
require_pattern_in "$scheme_handler_content" '".."' "handler: traversal reject"

# Unknown-route fail-closed: allow lethe:// for scheme 404; rewrite omnibox search fallback
require_pattern_in "$runtime_window_content" 'lethe_scheme_search_fallback_rewritten' "runtime: omnibox search fallback rewrite"
require_pattern_in "$runtime_window_content" 'extract_lethe_scheme_from_omnibox_search_fallback' "runtime: search fallback helper"
require_pattern_in "$runtime_window_content" 'lethe_scheme_navigation_allowed' "runtime: allow lethe scheme navigation"
require_pattern_in "$path_a_runtime_content" 'lethe://' "path a: lethe pass-through in normalize"
require_pattern_in "$path_a_runtime_content" 'is_explicit_lethe_scheme_target' "path a: lethe dispatch allow"
require_pattern_in "$start_page_rs_content" '/^(lethe:)/i.test(trimmed)' "start page js: lethe pass-through"
require_pattern_in "$start_page_rs_content" 'normalize_user_navigation_target' "start page rust: normalize helper"
require_pattern_in "$start_page_rs_content" 'is_explicit_lethe_scheme_url' "start page rust: lethe classifier"

require_pattern_in "$prototype_content" 'v0.1.3-lethe-home-internal-url-check' "prototype: v0.1.3 check wired"

echo "PASS: v0.1.3 lethe://home SECURE scheme registration and bounded/fail-closed docs present"
