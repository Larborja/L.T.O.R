#!/bin/sh
# CI-safe validator for docs/security-threat-model-alpha.md.
# No CEF SDK, Tor, network, backend, or database required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/security-threat-model-alpha.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the alpha security threat model document:
  - required file and section headings
  - mitigation map references
  - required safe claim boundary phrases
  - no unsafe standalone overclaiming

CI-safe: no CEF, Tor, network, backend, or database required.
See docs/security-threat-model-alpha.md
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

if [ ! -f "$DOC" ]; then
  echo "error: missing threat model document: $DOC" >&2
  exit 1
fi

content="$(cat "$DOC")"

require_heading() {
  heading="$1"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: threat model missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern() {
  pattern="$1"
  label="$2"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: threat model missing required content: $label" >&2
    exit 1
  fi
}

echo "==> L.T.O.R alpha security threat model check"
echo "Document: $DOC"
echo

require_heading "# L.T.O.R Alpha Threat Model"
require_heading "## Alpha Security Goals"
require_heading "## Non-Goals and Explicit Claim Boundaries"
require_heading "## Assumptions"
require_heading "## In-Scope Threats"
require_heading "## Out-of-Scope Threats"
require_heading "## Current Mitigation Map"
require_heading "## Runtime Validation Expectations"
require_heading "## Residual Risks"
require_heading "## Future Hardening Work"

# Opening claim boundaries
require_pattern "experimental Tor-first privacy browser prototype" "opening prototype statement"
require_pattern "does not guarantee anonymity" "anonymity boundary"
require_pattern "does not claim leak-free behavior" "leak-free boundary"
require_pattern "does not claim fingerprint-proofing" "fingerprint boundary"
require_pattern "does not provide secure deletion" "secure deletion boundary"
require_pattern "not ready for high-risk browsing" "high-risk boundary"

# Required safe boundary phrases (positive checks)
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "no secure deletion claim" \
  "best-effort cleanup" \
  "reduces fingerprinting surface" \
  "manual validation required" \
  "manual runtime validation"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: threat model missing required safe boundary phrase: $phrase" >&2
    exit 1
  fi
done

# Mitigation map references
for term in \
  "Tor readiness wiring" \
  "CefTorProxyAdapter" \
  "CefNavigationGateAdapter" \
  "CefDownloadGateAdapter" \
  "CefPermissionGateAdapter" \
  "CefProtocolGateAdapter" \
  "StorageIsolationAdapter" \
  "NativeNewIdentitySummary" \
  "FingerprintRuntimePreferencesAdapter" \
  "runtime-leak-validation.md" \
  "runtime-integration.md" \
  "tor-proxy-settings.md" \
  "fingerprint-runtime-preferences.md" \
  "storage-isolation.md" \
  "ltor-prototype.sh"
do
  if ! printf '%s' "$content" | grep -q "$term"; then
    echo "error: threat model mitigation map missing reference: $term" >&2
    exit 1
  fi
done

# In-scope threats
for threat in \
  "accidental clearnet fallback" \
  "DNS" \
  "WebRTC" \
  "unsafe navigation" \
  "unsafe downloads" \
  "permission" \
  "external protocol" \
  "cross-session storage" \
  "fingerprint surface" \
  "misleading privacy claims"
do
  if ! printf '%s' "$content" | grep -qi "$threat"; then
    echo "error: threat model missing in-scope threat reference: $threat" >&2
    exit 1
  fi
done

# Out-of-scope threats
for threat in \
  "compromised OS" \
  "malware" \
  "browser engine" \
  "malicious extensions" \
  "global passive" \
  "high-risk users"
do
  if ! printf '%s' "$content" | grep -qi "$threat"; then
    echo "error: threat model missing out-of-scope threat reference: $threat" >&2
    exit 1
  fi
done

# Unsafe wording scan with negation-aware line checks
is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not claim|not claim leak-free|not claim fingerprint|no guaranteed|no leak-free|no fingerprint-proof|no secure deletion|not provide secure|not prove|not ready|must not|forbidden|prohibited|explicitly does|out of scope|out-of-scope|residual risk|reduce[s]? |reducing |best-effort|experimental|manual validation|scaffold|planned|pending|incomplete'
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

  echo "error: unsafe standalone claim detected ($phrase): $line" >&2
  return 1
}

unsafe_found=0
while IFS= read -r line || [ -n "$line" ]; do
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
  if [ -z "$trimmed" ]; then
    continue
  fi

  for phrase in untraceable 'guaranteed anonymous' leak-free fingerprint-proof 'secure deletion'; do
    if ! check_unsafe_line "$trimmed" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: alpha security threat model validated."
echo "  sections: present"
echo "  claim boundaries: present"
echo "  mitigation references: present"
echo "  unsafe standalone claims: none detected"
