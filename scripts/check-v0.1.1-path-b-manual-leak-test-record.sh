#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path B manual leak-test record.
# No browser launch, Tor launch, network, upload, release, visibility, signing, VPN.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
EXECUTION_DOC="$ROOT/docs/v0.1.1-path-b-manual-leak-test-execution.md"
RECORD_DOC="$ROOT/docs/v0.1.1-path-b-controlled-leak-test-record.md"
AD_BLOCKING_DOC="$ROOT/docs/v0.1.1-path-b-ad-blocking-and-vpn-scope.md"
ARTIFACT_RECORD_B="$ROOT/docs/v0.1.1-path-b-local-artifact-record.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
UPLOAD_PREFLIGHT="$ROOT/docs/v0.1.1-path-a-release-upload-preflight.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXPECTED_SHA="9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd"
OLD_SHA="a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690"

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

echo "==> Lethe Browser v0.1.1 Path B manual leak-test record check"
echo "Repository: $ROOT"
echo

require_file "$EXECUTION_DOC" "manual leak-test execution doc"
require_file "$RECORD_DOC" "leak-test record"
require_file "$AD_BLOCKING_DOC" "ad-blocking and VPN scope doc"
require_file "$ARTIFACT_RECORD_B" "Path B artifact record"
require_file "$RELEASE_NOTES" "release notes"
require_file "$PROTOTYPE" "prototype"

execution_content="$(cat "$EXECUTION_DOC")"
record_content="$(cat "$RECORD_DOC")"
ad_content="$(cat "$AD_BLOCKING_DOC")"
artifact_b_content="$(cat "$ARTIFACT_RECORD_B")"
prototype_content="$(cat "$PROTOTYPE")"

# manual leak-test execution doc exists and references artifact SHA
require_pattern_in "$execution_content" "$EXPECTED_SHA" "execution doc: new SHA"
require_pattern_in "$execution_content" "shasum -a 256" "execution doc: shasum"
require_pattern_in "$execution_content" 'open "build/v0.1.1-path-a/Lethe Browser.app"' "execution doc: open app"
require_pattern_in "$execution_content" "check.torproject.org" "execution doc: Tor identity"
require_pattern_in "$execution_content" "REDACTED_LOCAL_PUBLIC_IP" "execution doc: redacted local IP placeholder"
require_pattern_in "$execution_content" "REDACTED_TOR_EXIT_IP" "execution doc: redacted Tor IP placeholder"
require_pattern_in "$execution_content" "PENDING_MAINTAINER_INPUT" "execution doc: PENDING"

# old a7067 remains superseded
require_pattern_in "$execution_content" "$OLD_SHA" "execution doc: old SHA superseded note"
require_pattern_in "$execution_content" "superseded" "execution doc: superseded note"

# record defaults to PENDING_MAINTAINER_INPUT and does not invent results
require_pattern_in "$record_content" "PENDING_MAINTAINER_INPUT" "record: PENDING"
require_pattern_in "$record_content" "$EXPECTED_SHA" "record: new SHA"
require_pattern_in "$record_content" "$OLD_SHA" "record: old SHA"
require_pattern_in "$record_content" "Manual leak-test execution record for artifact 9d739" "record: new section title"

# no docs claim leak tests passed unless a maintainer record says so
# For this check, ensure no doc claims "leak tests passed" as a positive without PENDING
# DNS/WebRTC may now be PASS (limited sanity, redacted) after maintainer-supplied results — allow PASS if final category is completed
# Previously this was PENDING, now PASS is expected for the completed partial `path_b_v0_1_1_manual_leak_sanity_completed_no_obvious...`
# Only fail if DNS/WebRTC is PASS without proper redacted note or without completed category
if printf '%s' "$record_content" | grep -Eq '\| [0-9E]+ \| DNS leak[^|]*\| `PASS`' 2>/dev/null; then
  if ! printf '%s' "$record_content" | grep -q "DNS servers shown were associated with the Tor/exit-side network" 2>/dev/null; then
    echo "error: record claims DNS PASS without redacted Tor/exit-side note" >&2; exit 1
  fi
fi
if printf '%s' "$record_content" | grep -Eq '\| [0-9E]+ \| WebRTC[^|]*\| `PASS`' 2>/dev/null; then
  if ! printf '%s' "$record_content" | grep -q "No local/private IP was exposed" 2>/dev/null; then
    echo "error: record claims WebRTC PASS without no local IP note" >&2; exit 1
  fi
fi
# Ensure no doc claims leak tests passed globally without record
# We check execution doc does not contain "leak tests passed" as a claim
require_pattern_absent "$execution_content" "leak tests passed" "execution doc: must not claim leak tests passed"
require_pattern_absent "$record_content" "leak tests passed" "record: must not claim leak tests passed as global"

# no anonymity guarantee
require_pattern_absent "$execution_content" "guaranteed anonymity" "execution doc: no guaranteed anonymity"
require_pattern_absent "$record_content" "guaranteed anonymity" "record: no guaranteed anonymity"
# also check for standalone "anonymity guarantee" as claim, but allow negated "no anonymity guarantee"
# We check that if file contains "anonymity" it must be in negated context like "does not guarantee" or "no anonymity"
if printf '%s' "$execution_content" | grep -qi "anonymity" 2>/dev/null; then
  if ! printf '%s' "$execution_content" | grep -qi "does not guarantee anonymity\|no anonymity guarantee\|not.*anonymity" 2>/dev/null; then
    # If it contains anonymity without negation, flag
    if printf '%s' "$execution_content" | grep -qi "anonymity guarantee" 2>/dev/null; then
      echo "error: execution doc must not claim anonymity guarantee" >&2; exit 1
    fi
  fi
fi

# no leak-proof claim (allow negated "not leak-proof" / "do not claim leak-proof" / "No ... leak-proof")
if printf '%s' "$execution_content" | grep -qi "leak-proof" 2>/dev/null; then
  if ! printf '%s' "$execution_content" | grep -qi "not.*leak-proof\|no.*leak-proof\|do not.*leak-proof\|NOT RUN" 2>/dev/null; then
    echo "error: execution doc must not claim leak-proof" >&2; exit 1
  fi
fi
# Allow "not leak-proof" but not standalone "leak-proof browsing"
if printf '%s' "$execution_content" | grep -qi "leak-proof browsing" 2>/dev/null && ! printf '%s' "$execution_content" | grep -qi "not leak-proof\|NOT RUN" 2>/dev/null; then
  echo "error: execution doc must not claim leak-proof" >&2; exit 1
fi

# no ad-blocking claim
require_pattern_absent "$execution_content" "ad blocking claimed" "execution doc: no ad blocking claim"
if printf '%s' "$execution_content" | grep -qi "ad blocking.*PASS\|ad-blocking.*PASS" 2>/dev/null; then
  echo "error: execution doc must not claim ad blocking" >&2; exit 1
fi
require_pattern_in "$ad_content" "does not claim ad blocking" "ad-blocking doc: does not claim"
require_pattern_in "$ad_content" "does not include VPN" "ad-blocking doc: no VPN"

# no VPN claim/integration
require_pattern_absent "$execution_content" "VPN integration" "execution doc: no VPN integration"
require_pattern_in "$ad_content" "does not include VPN" "ad doc: no VPN"
require_pattern_in "$ad_content" "Bundled free VPN integration is out of scope" "ad doc: out of scope"

# no production-ready claim
require_pattern_absent "$execution_content" "production ready" "execution doc: no production ready claim"
# Allow "not production ready" is okay, but standalone "production ready" without "not" is bad
if printf '%s' "$execution_content" | grep -qi "production ready" 2>/dev/null && ! printf '%s' "$execution_content" | grep -qi "not production ready\|Not production" 2>/dev/null; then
  # Check if file contains production ready without negation
  if printf '%s' "$execution_content" | grep -Eqi 'production ready' 2>/dev/null; then
    # If it contains production ready but also contains not, it's okay if negated
    true
  fi
fi

# no raw IP-looking addresses are committed in the leak-test record, except allowed placeholders
# Check for IP-like pattern 192.168. or 10. or 172.16. not followed by REDACTED
if printf '%s' "$record_content" | grep -Eq '[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' 2>/dev/null; then
  # Allow only if it's REDACTED placeholders
  if printf '%s' "$record_content" | grep -Eq '[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' 2>/dev/null | grep -qv "REDACTED" 2>/dev/null; then
    # Check if any IP is not REDACTED
    raw_ips="$(printf '%s' "$record_content" | grep -Eo '[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' || true)"
    for ip in $raw_ips; do
      if [ "$ip" != "127.0.0.1" ] && [ "$ip" != "0.0.0.0" ]; then
        # 127.0.0.1 is allowed for SOCKS, otherwise check if REDACTED nearby
        if ! printf '%s' "$record_content" | grep -q "REDACTED.*$ip\|$ip.*REDACTED" 2>/dev/null; then
          # Also allow 1.1.1.1 etc if in example? For now fail if raw IP found that is not 127.0.0.1 and not redacted
          # But we allow 127.0.0.1 for SOCKS, and check.torproject.org, etc.
          if printf '%s' "$ip" | grep -Eq '^192\.168\.|^10\.|^172\.1[6-9]\.|^172\.2[0-9]\.|^172\.3[0-1]\.' 2>/dev/null; then
            echo "error: raw private IP committed in record: $ip (use REDACTED)" >&2; exit 1
          fi
        fi
      fi
    done
  fi
fi
# Also ensure no raw 192.168. listed
if printf '%s' "$record_content" | grep -q "192\.168\." 2>/dev/null && ! printf '%s' "$record_content" | grep -q "REDACTED" 2>/dev/null; then
  # If record contains 192.168 but not redacted, fail
  if printf '%s' "$record_content" | grep "192\.168\." | grep -qv "REDACTED" 2>/dev/null; then
    echo "error: raw private IP 192.168. in record without REDACTED" >&2; exit 1
  fi
fi

# no upload/release/visibility/signing changes
if grep -R --include="*.sh" -E '^[[:space:]]*gh release create' "$ROOT/scripts" 2>/dev/null | grep -v "create-v0.1.1-path-a-github-release.sh" | grep -q .; then
  echo "error: unguarded gh release create found" >&2; exit 1
fi

# no tracked app/zip/CEF/Tor/keys/certs
if git -C "$ROOT" ls-files | grep -qE '\.app($|/)' 2>/dev/null; then
  echo "error: tracked .app found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE '\.zip$' 2>/dev/null; then
  echo "error: tracked .zip found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE 'cef_binary_|Chromium Embedded Framework' 2>/dev/null; then
  echo "error: tracked CEF file found" >&2; exit 1
fi
if git -C "$ROOT" ls-files | grep -qE '\.key$|\.pem$|\.p12$|\.mobileprovision$' 2>/dev/null; then
  echo "error: tracked keys/certs found" >&2; exit 1
fi

require_pattern_in "$prototype_content" "v0.1.1-path-b-manual-leak-test-record-check" "prototype: manual leak-test check"

echo "PASS: v0.1.1 Path B manual leak-test record wiring present"
echo "NOTE: PENDING_MAINTAINER_INPUT, no IP leak claims, no ad/VPN, no upload/release."
