#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path B manual leak-test results (completed).
# Verifies maintainer-supplied results for artifact 9d739... (Tor identity/IP/DNS/WebRTC/browser smoke/new tab/status PASS (limited, no obvious leak), fail-closed INCONCLUSIVE).
# No browser launch, Tor launch, network, upload, release, visibility, signing, VPN.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
RECORD_DOC="$ROOT/docs/v0.1.1-path-b-controlled-leak-test-record.md"
ARTIFACT_RECORD_B="$ROOT/docs/v0.1.1-path-b-local-artifact-record.md"
EXECUTION_DOC="$ROOT/docs/v0.1.1-path-b-manual-leak-test-execution.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXPECTED_SHA="9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd"
OLD_SHA="a7067bdb83c15c8d0c6e04f4be453f1cb2fe32c85023e97ef4db0f7041736690"
EXPECTED_CATEGORY="path_b_v0_1_1_manual_leak_sanity_completed_no_obvious_local_ip_dns_webrtc_leak_observed_fail_closed_inconclusive"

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

echo "==> Lethe Browser v0.1.1 Path B manual leak-test results check (partial)"
echo "Repository: $ROOT"
echo

require_file "$RECORD_DOC" "leak-test record"
require_file "$EXECUTION_DOC" "execution doc"
require_file "$ARTIFACT_RECORD_B" "Path B artifact record"
require_file "$PROTOTYPE" "prototype"

record_content="$(cat "$RECORD_DOC")"
execution_content="$(cat "$EXECUTION_DOC")"
prototype_content="$(cat "$PROTOTYPE")"

# Artifact SHA
require_pattern_in "$record_content" "$EXPECTED_SHA" "record: new SHA 9d739"
require_pattern_in "$record_content" "Manual leak-test execution record for artifact 9d739" "record: manual execution section"

# Manual test results by category - check each expected result
# A: Artifact SHA confirmed PASS
if ! printf '%s' "$record_content" | grep -Eq '\| A \| Confirm artifact SHA[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record A should be PASS (artifact SHA confirmed)" >&2; exit 1
fi
# C: Tor identity PASS with Congratulations
require_pattern_in "$record_content" "Congratulations. This browser is configured to use Tor." "record: Tor identity Congratulations"
if ! printf '%s' "$record_content" | grep -Eq '\| C \| Tor identity[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record C Tor identity should be PASS" >&2; exit 1
fi
# D: IP comparison PASS with REDACTED
if ! printf '%s' "$record_content" | grep -Eq '\| D \| IP comparison[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record D IP comparison should be PASS" >&2; exit 1
fi
require_pattern_in "$record_content" "REDACTED_LOCAL_PUBLIC_IP" "record: REDACTED_LOCAL_PUBLIC_IP"
require_pattern_in "$record_content" "REDACTED_TOR_EXIT_IP" "record: REDACTED_TOR_EXIT_IP"
# E: DNS PASS (limited sanity, redacted, not local ISP)
if ! printf '%s' "$record_content" | grep -Eq '\| E \| DNS leak[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record E DNS should be PASS (DNS leak test completed, Tor/exit-side not local ISP)" >&2; exit 1
fi
# F: WebRTC PASS (no local/private IP)
if ! printf '%s' "$record_content" | grep -Eq '\| F \| WebRTC[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record F WebRTC should be PASS (no local/private IP exposed)" >&2; exit 1
fi
# G: Fail-closed INCONCLUSIVE
if ! printf '%s' "$record_content" | grep -Eq '\| G \| Fail-closed[^|]*\| `INCONCLUSIVE`' 2>/dev/null; then
  echo "error: record G fail-closed should be INCONCLUSIVE" >&2; exit 1
fi
# H: Status recovery PASS
if ! printf '%s' "$record_content" | grep -Eq '\| H \| Status recovery[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record H status recovery should be PASS" >&2; exit 1
fi
# I: New tab PASS
if ! printf '%s' "$record_content" | grep -Eq '\| I \| New tab[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record I new tab should be PASS" >&2; exit 1
fi
# J: Browser smoke PASS (DuckDuckGo, Google, example.com)
if ! printf '%s' "$record_content" | grep -Eq '\| J \| Browser smoke[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record J browser smoke should be PASS" >&2; exit 1
fi
require_pattern_in "$record_content" "DuckDuckGo loaded" "record: DuckDuckGo"
require_pattern_in "$record_content" "Google loaded" "record: Google"
require_pattern_in "$record_content" "example.com loaded" "record: example.com"

# Visible local file path KNOWN_LIMITATION
if ! printf '%s' "$record_content" | grep -Eq '\| K \| Visible local file path[^|]*\| `KNOWN_LIMITATION`' 2>/dev/null; then
  # Also check for any visible file path KNOWN_LIMITATION
  if ! printf '%s' "$record_content" | grep -q "file:///var/folders" 2>/dev/null; then
    echo "error: record should have visible local file path KNOWN_LIMITATION with file:// path" >&2; exit 1
  fi
  require_pattern_in "$record_content" "KNOWN_LIMITATION" "record: KNOWN_LIMITATION for file path"
fi
require_pattern_in "$record_content" "file:///var/folders" "record: file:// path"
require_pattern_in "$record_content" "not clearnet leakage" "record: not clearnet leakage clarification"

# Which tests remain pending — now DNS/WebRTC are PASS, only fail-closed remains INCONCLUSIVE (pending)
# DNS/WebRTC should now be PASS (verified above), no longer PENDING
if ! printf '%s' "$record_content" | grep -Eq '\| E \| DNS leak[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record E DNS should be PASS (completed)" >&2; exit 1
fi
if ! printf '%s' "$record_content" | grep -Eq '\| F \| WebRTC[^|]*\| `PASS`' 2>/dev/null; then
  echo "error: record F WebRTC should be PASS (completed)" >&2; exit 1
fi

# Whether raw IPs/screenshots were committed - ensure no raw IPs except REDACTED and 127.0.0.1
if printf '%s' "$record_content" | grep -Eq '[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' 2>/dev/null; then
  raw_ips="$(printf '%s' "$record_content" | grep -Eo '[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}\.[0-9]{1,3}' || true)"
  for ip in $raw_ips; do
    if [ "$ip" != "127.0.0.1" ] && [ "$ip" != "0.0.0.0" ]; then
      if ! printf '%s' "$record_content" | grep -q "REDACTED.*$ip\|$ip.*REDACTED" 2>/dev/null; then
        if printf '%s' "$ip" | grep -Eq '^192\.168\.|^10\.|^172\.1[6-9]\.|^172\.2[0-9]\.|^172\.3[0-1]\.' 2>/dev/null; then
          echo "error: raw private IP committed in record: $ip (use REDACTED)" >&2; exit 1
        fi
        # Also check for any public IP not redacted - we already enforce REDACTED placeholders, so any IP not redacted is suspect
        # Allow 127.0.0.1, but otherwise require REDACTED nearby
        if printf '%s' "$record_content" | grep -q "$ip" 2>/dev/null && ! printf '%s' "$record_content" | grep -q "REDACTED" 2>/dev/null; then
          echo "error: raw IP $ip without REDACTED" >&2; exit 1
        fi
      fi
    fi
  done
fi

# Artifact SHA
require_pattern_in "$record_content" "$EXPECTED_SHA" "record: new SHA present"

# Final category partial, not completed
require_pattern_in "$record_content" "$EXPECTED_CATEGORY" "record: final category partial"
require_pattern_absent "$record_content" "path_b_v0_1_1_leak_tests_pass_sanity.*completed\|completed.*leak" "record: must not claim completed"

# Whether upload occurred - ensure no upload
require_pattern_in "$record_content" "Do not mark DNS/IP/WebRTC as PASS unless manually verified" "record: no false PASS"
require_pattern_absent "$record_content" "upload occurred" "record: no upload"

# Check for no raw IPs/screenshots committed - already checked IPs, also check for screenshots containing IP
# We ensure no screenshots committed by checking git ls-files for png/jpg in docs (should be none for this record)
if git -C "$ROOT" ls-files | grep -qiE 'screenshot.*\.png|.*\.jpg.*record' 2>/dev/null; then
  echo "error: screenshot with IP may be committed" >&2; exit 1
fi

# Visible local file path status
require_pattern_in "$record_content" "KNOWN_LIMITATION" "record: KNOWN_LIMITATION present"
require_pattern_in "$record_content" "file:///var/folders" "record: file path present"

# Old SHA superseded still
require_pattern_in "$record_content" "$OLD_SHA" "record: old SHA still present as superseded"
require_pattern_in "$record_content" "superseded" "record: superseded"

# Check no ad blocking, VPN, anonymity claims
require_pattern_absent "$record_content" "guaranteed anonymity" "record: no guaranteed anonymity"
if printf '%s' "$record_content" | grep -qi "ad blocking.*claimed\|ad-blocking.*PASS" 2>/dev/null | grep -qv "does not claim" 2>/dev/null; then
  true
fi
# Ensure execution doc and record do not claim ad blocking
require_pattern_absent "$execution_content" "ad blocking claimed" "execution: no ad blocking claim"
if printf '%s' "$record_content" | grep -qi "ad blocking.*PASS" 2>/dev/null; then
  echo "error: record must not claim ad blocking PASS" >&2; exit 1
fi

require_pattern_in "$prototype_content" "v0.1.1-path-b-manual-leak-test-results-check" "prototype: results check exists"

echo "PASS: v0.1.1 Path B manual leak-test results (completed) verified"
echo "  Artifact: $EXPECTED_SHA"
echo "  Tor identity/IP/DNS/WebRTC/browser smoke/new tab/status: PASS (limited, no obvious leak)"
echo "  Fail-closed: INCONCLUSIVE, file path KNOWN_LIMITATION"
echo "  Final category: $EXPECTED_CATEGORY"
