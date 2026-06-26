#!/bin/sh
# CI-safe validator for docs/local-alpha-runtime-validation.md and results template.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/local-alpha-runtime-validation.md"
TEMPLATE="$ROOT/docs/templates/local-alpha-runtime-validation-results.md"
PRIVATE_ALPHA_REPORT="$ROOT/docs/templates/private-alpha-validation-report.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates local alpha runtime validation documents:
  - docs/local-alpha-runtime-validation.md
  - docs/templates/local-alpha-runtime-validation-results.md
  - docs/templates/private-alpha-validation-report.md
  - required references, boundaries, template fields, safe wording
  - no unsafe standalone overclaiming

CI-safe: no CEF, Tor, network, or signing required.
See docs/local-alpha-runtime-validation.md
EOF
}

if [ "$#" -gt 0 ]; then
  case "$1" in
    --help | -h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown option: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
fi

require_file() {
  path="$1"
  label="$2"
  if [ ! -f "$path" ]; then
    echo "error: missing $label: $path" >&2
    exit 1
  fi
}

require_heading() {
  content="$1"
  heading="$2"
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  doc_label="$4"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: $doc_label missing required content: $label" >&2
    exit 1
  fi
}

require_file "$DOC" "local alpha runtime validation doc"
require_file "$TEMPLATE" "results template"
require_file "$PRIVATE_ALPHA_REPORT" "private alpha validation report template"

doc_content="$(cat "$DOC")"
template_content="$(cat "$TEMPLATE")"
private_alpha_report_content="$(cat "$PRIVATE_ALPHA_REPORT")"
all_content="$doc_content
$template_content
$private_alpha_report_content"

echo "==> L.T.O.R local alpha runtime validation check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Local Alpha Runtime Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Purpose" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## What This Phase Proves and Does Not Prove" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Local Prerequisites" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## CI-Safe Checks" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Manual Runtime Validation Flow" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## CEF Runtime Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Tor Runtime Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Proxy and Clearnet Fallback Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## DNS and Host Resolver Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## WebRTC Exposure Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Gate Behavior Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Storage and New Identity Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Fingerprint Preference Validation" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Recording Results" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Known Limitations" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Failure Handling" "local-alpha-runtime-validation.md"
require_heading "$doc_content" "## Recommended Next Phase" "local-alpha-runtime-validation.md"

# Phase messaging
require_pattern_in "$doc_content" "local/manual validation" "local manual validation" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "not normal CI" "not normal CI" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "developer-installed CEF SDK and Tor" "CEF and Tor prerequisite" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "static/dry-run only" "CI static dry-run" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "does not guarantee anonymity" "no anonymity guarantee" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "does not prove leak-free behavior" "no leak-free proof" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "does not prove fingerprint-proofing" "no fingerprint-proof proof" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "best-effort cleanup" "best-effort cleanup" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "not production ready" "not production ready" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "not intended for high-risk browsing" "high-risk boundary" "local-alpha-runtime-validation.md"

# Local prerequisites
require_pattern_in "$doc_content" "LTOR_CEF_ROOT" "CEF env var" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "No vendored CEF SDK" "no vendored CEF" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "No vendored Tor binaries" "no vendored Tor" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "Local developer machine only" "local machine only" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "No secrets/tokens required" "no secrets" "local-alpha-runtime-validation.md"

# CI-safe checks
require_pattern_in "$doc_content" "check-local-alpha-runtime-validation.sh" "checker script" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "local-alpha-check" "launcher local-alpha-check" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "ltor-prototype.sh check" "prototype check" "local-alpha-runtime-validation.md"

# Manual flow
require_pattern_in "$doc_content" "pass/fail/not-run" "pass fail not-run" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "run-local-runtime-integration.sh" "integration script" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "run-runtime-leak-validation.sh" "leak validation script" "local-alpha-runtime-validation.md"

# Doc references
for ref in \
  "apps/desktop/cef/README.md" \
  "local-demo.md" \
  "runtime-integration.md" \
  "tor-proxy-settings.md" \
  "runtime-leak-validation.md" \
  "security-threat-model-alpha.md" \
  "storage-isolation.md" \
  "fingerprint-runtime-preferences.md" \
  "alpha-hardening-checklist.md" \
  "run-local-cef-demo.sh" \
  "run-local-tor-demo.sh"
do
  if ! printf '%s' "$doc_content" | grep -q "$ref"; then
    echo "error: local alpha validation doc missing reference: $ref" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "feature/local-macos-alpha-package" "next phase branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "Manual Private Alpha Bundled CEF Validation Pass" "private alpha manual pass" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "private-alpha-validation-report.md" "validation report template ref" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "tor-runtime-supervision-plan.md" "tor supervision plan ref" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "tor-binary-detection-scaffold" "passive tor detection branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "tor-bootstrap-readiness-scaffold" "bootstrap readiness branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef_tor_proxy_settings_policy_diagnostics" "tor proxy settings policy diagnostics" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef_tor_readiness_gate_diagnostics" "tor readiness gate diagnostics" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef_tor_opt_in_launch_diagnostics" "opt-in local tor launch diagnostics" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "tor-readiness-gated-runtime-scaffold" "tor readiness gated runtime branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "tor-runtime-opt-in-local-launch-scaffold" "opt-in local tor launch branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-tor-proxy-settings-scaffold" "cef proxy scaffold branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-navigation-policy-hooks" "navigation policy hooks branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-download-permission-policy" "download permission policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-popup-window-policy" "popup window policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-javascript-dialog-policy" "javascript dialog policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-context-menu-policy" "context menu policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-devtools-policy" "devtools policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-clipboard-policy" "clipboard policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-file-dialog-policy" "file dialog policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-permission-request-policy" "permission request policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-media-device-policy" "media device policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-printing-policy" "printing policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-ssl-certificate-policy-scaffold" "SSL/certificate policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-request-resource-policy-scaffold" "request/resource policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-cookie-policy-scaffold" "cookie policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-cache-storage-policy-scaffold" "cache/storage policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-service-worker-policy-scaffold" "service-worker policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "cef-extension-policy-scaffold" "extension policy branch" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "passive" "passive detection wording" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "Tor not launched" "tor not launched boundary" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "Chromium Safe Storage" "Safe Storage guidance" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "not required in CI" "no GUI in CI" "local-alpha-runtime-validation.md"

# Template fields
for field in \
  "Date" \
  "Machine/OS" \
  "Git commit" \
  "CEF SDK detected/not detected" \
  "Tor detected/not detected" \
  "CEF window/start page result" \
  "Tor readiness result" \
  "Proxy settings result" \
  "DNS/host resolver result" \
  "Clearnet fallback result" \
  "WebRTC result" \
  "Navigation gate result" \
  "Download gate result" \
  "Permission gate result" \
  "Protocol gate result" \
  "Storage cleanup result" \
  "Cookie/session result" \
  "New Identity result" \
  "Fingerprint preference result" \
  "Failures observed" \
  "Follow-up issues" \
  "Claim boundary reminder"
do
  if ! printf '%s' "$template_content" | grep -q "$field"; then
    echo "error: results template missing field: $field" >&2
    exit 1
  fi
done

# Private alpha validation report template fields
for field in \
  "Branch" \
  "Git commit SHA" \
  "Date/time" \
  "macOS version" \
  "Architecture" \
  "Artifact path" \
  "Checksum file path" \
  "App launch path" \
  "Bundled CEF included" \
  "Helper app count" \
  "Generated local start page path" \
  "cef_profile_path_label" \
  "cef_cache_path_label" \
  "cef_root_cache_path" \
  "ephemeral_profile_enabled" \
  "keychain_integration_used_by_ltor" \
  "Chromium Safe Storage prompt" \
  "App window opened" \
  "App window closed manually" \
  "close_requested observed" \
  "cef_shutdown_called observed" \
  "shutdown_clean observed" \
  "External browsing disabled/deferred" \
  "Tor launched" \
  "AppleScript used" \
  "System Events used" \
  "Accessibility automation used" \
  "Signing/notarization used" \
  "Secrets/tokens/credentials involved"
do
  if ! printf '%s' "$private_alpha_report_content" | grep -q "$field"; then
    echo "error: private alpha validation report missing field: $field" >&2
    exit 1
  fi
done

for phrase in \
  "manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "not signed" \
  "not notarized" \
  "choose Deny" \
  "keychain_integration_used_by_ltor" \
  "ephemeral_profile_enabled"
do
  if ! printf '%s' "$private_alpha_report_content" | grep -qi "$phrase"; then
    echo "error: private alpha validation report missing phrase: $phrase" >&2
    exit 1
  fi
done

# Template safe wording
for phrase in \
  "manual validation required" \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "best-effort cleanup" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  if ! printf '%s' "$template_content" | grep -qi "$phrase"; then
    echo "error: results template missing safe phrase: $phrase" >&2
    exit 1
  fi
done

# Claim boundaries in doc
for phrase in \
  "does not guarantee anonymity" \
  "does not prove leak-free behavior" \
  "does not prove fingerprint-proofing" \
  "best-effort cleanup" \
  "not production ready" \
  "not intended for high-risk browsing"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: docs missing claim boundary: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "reduces fingerprinting surface" "safe fingerprint wording" "local-alpha-runtime-validation.md"
require_pattern_in "$doc_content" "local runtime validation" "local runtime validation phrase" "local-alpha-runtime-validation.md"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'what this phase is not|does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no signed|no notarized|no DMG|not signed|not notarized|not App Store|not intended|not audited|not formally|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|out of scope|limitations|experimental|manual validation|local validation|responsible disclosure|best-effort|scaffold|placeholder|governance|not fingerprint-proof|not secure deletion|does not prove'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use these|^-[[:space:]]|prohibited standalone|must not|Does not prove'
}

check_unsafe_line() {
  line="$1"
  phrase="$2"

  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then
    return 0
  fi

  if is_negated_context "$line"; then
    return 0
  fi

  if is_prohibited_list_context "$line"; then
    return 0
  fi

  echo "error: unsafe standalone claim detected ($phrase): $line" >&2
  return 1
}

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi

  for phrase in \
    untraceable \
    'guaranteed anonymous' \
    leak-free \
    fingerprint-proof \
    'secure deletion' \
    'production ready' \
    battle-tested \
    military-grade \
    audited \
    'formally verified' \
    'signed release' \
    'notarized release' \
    'App Store ready'
  do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$all_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: local alpha runtime validation validated."
echo "  document and template: present"
echo "  private alpha validation report template: present"
echo "  headings and references: present"
echo "  template fields and safe wording: present"
echo "  unsafe standalone claims: none detected"
