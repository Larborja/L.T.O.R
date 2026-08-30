#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A supported CEF proxy syntax fix.
# No app launch, Tor launch, CEF launch, network, upload, or release creation.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
FIX_DOC="$ROOT/docs/v0.1.1-path-a-supported-proxy-syntax-fix.md"
RUNTIME_CPP="$ROOT/apps/desktop/cef/src/cef_packaged_path_a_runtime.cpp"
SHARED_CPP="$ROOT/apps/desktop/cef/src/cef_shared_command_line_app.cpp"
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
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: must not contain $label: $pattern" >&2; exit 1; fi
}

echo "==> Lethe Browser v0.1.1 Path A supported CEF proxy syntax fix check"
echo "Repository: $ROOT"
echo

require_file "$FIX_DOC" "supported proxy syntax fix doc"
require_file "$RUNTIME_CPP" "packaged path a runtime"
require_file "$SHARED_CPP" "cef shared command line app"
require_file "$PROTOTYPE" "prototype script"

fix_content="$(cat "$FIX_DOC")"
runtime_content="$(cat "$RUNTIME_CPP")"
shared_content="$(cat "$SHARED_CPP")"
prototype_content="$(cat "$PROTOTYPE")"

require_pattern_in "$fix_content" "ERR_NO_SUPPORTED_PROXIES" "fix doc: error diagnosis"
require_pattern_in "$fix_content" "socks5h" "fix doc: socks5h unsupported"
require_pattern_in "$fix_content" "socks5://127.0.0.1:9050" "fix doc: supported proxy value"
require_pattern_in "$fix_content" "proxy-side" "fix doc: proxy side dns"
require_pattern_in "$fix_content" "no direct clearnet fallback" "fix doc: no clearnet"
require_pattern_in "$fix_content" "no proxy bypass" "fix doc: no bypass"
require_pattern_in "$fix_content" "Tor control port" "fix doc: control port unused"
require_pattern_in "$fix_content" "NOT RUN" "fix doc: leak tests not run"
require_pattern_in "$fix_content" "not uploaded" "fix doc: no upload"
require_pattern_in "$fix_content" "Not required" "fix doc: cef upgrade status"

require_pattern_in "$runtime_content" 'socks5://' "runtime: socks5 proxy"
require_pattern_in "$runtime_content" 'cef_proxy_supported_syntax: socks5' "runtime: supported syntax log"
require_pattern_in "$runtime_content" 'host-resolver-rules' "runtime: host resolver rules"
require_pattern_absent "$runtime_content" 'socks5h://' "runtime: no socks5h scheme"

require_pattern_in "$shared_content" 'apply_packaged_path_a_tor_proxy_to_command_line' "shared app: proxy apply"

require_pattern_in "$prototype_content" 'v0.1.1-path-a-supported-proxy-syntax-fix-check' "prototype: proxy syntax check"

echo "PASS: v0.1.1 Path A supported CEF proxy syntax fix wiring present"
echo "NOTE: maintainer manual validation required before upload or GitHub Release."
