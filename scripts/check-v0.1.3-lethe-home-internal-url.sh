#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.3 lethe://home internal URL.
# Asserts SECURE scheme registration and bounded/fail-closed home docs.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/v0.1.3-lethe-home-internal-url.md"
CEF_SHARED_APP_CPP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
CEF_SCHEME_HANDLER_CPP="$ROOT/apps/desktop/cef/src/cef_lethe_scheme_handler.cpp"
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
require_file "$PROTOTYPE" "prototype script"

doc_content="$(cat "$DOC")"
cef_shared_content="$(cat "$CEF_SHARED_APP_CPP")"
scheme_handler_content="$(cat "$CEF_SCHEME_HANDLER_CPP")"
prototype_content="$(cat "$PROTOTYPE")"

# Docs: bounded home + fail-closed unknown routes + SECURE security model
require_pattern_in "$doc_content" "lethe://home" "doc: lethe home"
require_pattern_in "$doc_content" "fail closed" "doc: unknown-route fail-closed"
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

require_pattern_in "$prototype_content" 'v0.1.3-lethe-home-internal-url-check' "prototype: v0.1.3 check wired"

echo "PASS: v0.1.3 lethe://home SECURE scheme registration and bounded/fail-closed docs present"
