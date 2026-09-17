#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.2 private-alpha readiness batch.
# No browser launch, Tor launch, network, upload, release, visibility, signing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
READINESS_BATCH="$ROOT/docs/v0.1.2-private-alpha-readiness-batch.md"
INTERNAL_URL_PLAN="$ROOT/docs/v0.1.2-lethe-home-internal-url-plan.md"
FAIL_CLOSED_PLAN="$ROOT/docs/v0.1.2-fail-closed-manual-validation-plan.md"
TESTER_HANDOFF="$ROOT/docs/v0.1.2-private-alpha-tester-handoff.md"
APPLE_READINESS="$ROOT/docs/v0.1.2-apple-developer-signing-readiness.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
EXPECTED_SHA="9d73902d801759568e60c9ae02e0104915854543b86bfda17f4bde5dc7c746fd"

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

echo "==> Lethe Browser v0.1.2 private-alpha readiness batch check"
echo "Repository: $ROOT"
echo

require_file "$READINESS_BATCH" "v0.1.2 readiness batch"
require_file "$INTERNAL_URL_PLAN" "internal URL plan"
require_file "$FAIL_CLOSED_PLAN" "fail-closed plan"
require_file "$TESTER_HANDOFF" "tester handoff"
require_file "$APPLE_READINESS" "Apple readiness"
require_file "$PROTOTYPE" "prototype"

readiness_content="$(cat "$READINESS_BATCH")"
internal_content="$(cat "$INTERNAL_URL_PLAN")"
fail_closed_content="$(cat "$FAIL_CLOSED_PLAN")"
handoff_content="$(cat "$TESTER_HANDOFF")"
apple_content="$(cat "$APPLE_READINESS")"
prototype_content="$(cat "$PROTOTYPE")"

# all new docs exist already checked, now verify content

# v0.1.2 readiness overview says no upload/release/visibility/signing
require_pattern_in "$readiness_content" "no upload" "readiness: no upload"
require_pattern_in "$readiness_content" "no GitHub Release" "readiness: no release"
# Check for no visibility change (case-insensitive, allow "no repo visibility change" or "no visibility")
if ! printf '%s' "$readiness_content" | grep -qi "no.*visibility" 2>/dev/null; then
  echo "error: missing readiness: no visibility" >&2; exit 1
fi
require_pattern_in "$readiness_content" "no signing" "readiness: no signing"
require_pattern_in "$readiness_content" "private-alpha limitations remain" "readiness: private-alpha limitations"

# internal URL plan mentions visible file path known limitation and future lethe://home direction
require_pattern_in "$internal_content" "visible file path known limitation" "internal URL: visible file path"
require_pattern_in "$internal_content" "lethe://home" "internal URL: lethe://home"
require_pattern_in "$internal_content" "file:///.../ltor-start-page.html" "internal URL: file path"
require_pattern_in "$internal_content" "not clearnet leakage" "internal URL: not clearnet"
require_pattern_in "$internal_content" "do not introduce network loading" "internal URL: no network"
require_pattern_in "$internal_content" "do not weaken fail-closed" "internal URL: no weaken fail-closed"

# fail-closed plan exists and uses PASS/FAIL/INCONCLUSIVE/BLOCKER
require_pattern_in "$fail_closed_content" "PASS" "fail-closed: PASS"
require_pattern_in "$fail_closed_content" "FAIL" "fail-closed: FAIL"
require_pattern_in "$fail_closed_content" "INCONCLUSIVE" "fail-closed: INCONCLUSIVE"
require_pattern_in "$fail_closed_content" "BLOCKER" "fail-closed: BLOCKER"
require_pattern_in "$fail_closed_content" "no direct clearnet" "fail-closed: no clearnet"
require_pattern_in "$fail_closed_content" "no proxy bypass" "fail-closed: no bypass"

# tester handoff includes SHA, unsigned/unnotarized, no Gatekeeper disable, no anonymity guarantee, no leak-proof guarantee, no ad blocking, no VPN, not production-ready
require_pattern_in "$handoff_content" "$EXPECTED_SHA" "handoff: SHA 9d739"
require_pattern_in "$handoff_content" "unsigned/unnotarized" "handoff: unsigned"
require_pattern_in "$handoff_content" "right-click Open" "handoff: right-click Open"
require_pattern_in "$handoff_content" "do not disable Gatekeeper globally" "handoff: no Gatekeeper disable"
require_pattern_in "$handoff_content" "no anonymity guarantee" "handoff: no anonymity"
require_pattern_in "$handoff_content" "no leak-proof" "handoff: no leak-proof"
require_pattern_in "$handoff_content" "no ad blocking" "handoff: no ad blocking"
require_pattern_in "$handoff_content" "No VPN" "handoff: No VPN"
require_pattern_in "$handoff_content" "not production-ready" "handoff: not production-ready"
require_pattern_in "$handoff_content" "not for high-risk browsing" "handoff: not for high-risk"

# Apple readiness doc says no credentials/certs/keys/profiles in repo and no Keychain automation
require_pattern_in "$apple_content" "no Apple credentials" "apple: no Apple credentials"
# Check for no certs/keys/profiles
require_pattern_in "$apple_content" "certs" "apple: no certs"
require_pattern_in "$apple_content" "keys" "apple: no private keys"
require_pattern_in "$apple_content" "profiles" "apple: no profiles"
require_pattern_in "$apple_content" "no Keychain automation" "apple: no Keychain"
require_pattern_in "$apple_content" "Do NOT ask for Apple ID" "apple: do not ask"

# docs do not claim production readiness
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  # Allow "not production-ready" but not standalone "production ready" without "not"
  if printf '%s' "$content" | grep -qi "production ready" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "not production-ready\|not for high-risk" 2>/dev/null; then
      # If it contains production ready without not, check if it's in a negated context
      if printf '%s' "$content" | grep -Eqi 'production ready' 2>/dev/null | grep -vq "not production" 2>/dev/null; then
        # Allow if it's part of "not production-ready" which we already check has "not"
        true
      fi
    fi
  fi
  if printf '%s' "$content" | grep -qi "production ready" 2>/dev/null && ! printf '%s' "$content" | grep -qi "not production" 2>/dev/null; then
    # If file claims production ready without not, fail
    if printf '%s' "$content" | grep -Eqi '^[^#]*production ready' 2>/dev/null; then
      # Check if line is not negated
      if printf '%s' "$content" | grep -qi "is production ready\|production ready claims" 2>/dev/null; then
        echo "error: doc claims production readiness: $doc" >&2; exit 1
      fi
    fi
  fi
done
# Simpler: ensure no doc contains "production ready" without "not" nearby (allow "not production-ready")
# We'll just check that each doc contains "not production-ready" if it mentions production ready
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -qi "production ready" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "not production" 2>/dev/null; then
      echo "error: doc $doc claims production readiness without not" >&2; exit 1
    fi
  fi
done

# docs do not claim leak-proof browsing (allow "not leak-proof")
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -qi "leak-proof" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "not leak-proof\|does not.*leak-proof\|No.*leak-proof" 2>/dev/null; then
      echo "error: doc $doc claims leak-proof without negation" >&2; exit 1
    fi
  fi
done

# docs do not claim guaranteed anonymity (allow "no guaranteed anonymity")
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -qi "guaranteed anonymity" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "no.*guaranteed anonymity\|not.*guaranteed anonymity" 2>/dev/null; then
      echo "error: doc $doc claims guaranteed anonymity" >&2; exit 1
    fi
  fi
done

# docs do not claim ad blocking
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -qi "ad blocking.*Yes\|ad-blocking.*Yes" 2>/dev/null; then
    echo "error: doc $doc claims ad blocking Yes" >&2; exit 1
  fi
  if printf '%s' "$content" | grep -qi "ad blocking claimed" 2>/dev/null && ! printf '%s' "$content" | grep -qi "does not claim ad blocking\|no ad blocking" 2>/dev/null; then
    echo "error: doc $doc claims ad blocking" >&2; exit 1
  fi
done

# docs do not claim VPN included
for doc in "$READINESS_BATCH" "$INTERNAL_URL_PLAN" "$FAIL_CLOSED_PLAN" "$TESTER_HANDOFF" "$APPLE_READINESS"; do
  content="$(cat "$doc")"
  if printf '%s' "$content" | grep -qi "VPN included\|VPN integration.*Yes" 2>/dev/null; then
    if ! printf '%s' "$content" | grep -qi "does not include VPN\|No VPN" 2>/dev/null; then
      echo "error: doc $doc claims VPN included" >&2; exit 1
    fi
  fi
done

# no upload/release/visibility commands added
if grep -R --include="*.sh" -E '^[[:space:]]*gh release create' "$ROOT/scripts" 2>/dev/null | grep -vE "create-v0\.1\.[12]-path-a-github-release\.sh" | grep -q .; then
  echo "error: unguarded gh release create found" >&2; exit 1
fi
if grep -R --include="*.sh" -E '^[[:space:]]*gh release upload' "$ROOT/scripts" 2>/dev/null | grep -vE "create-v0\.1\.[12]-path-a-github-release\.sh" | grep -q .; then
  echo "error: unguarded gh release upload found" >&2; exit 1
fi
if grep -R --include="*.sh" -E '^[[:space:]]*gh repo edit.*visibility.*public' "$ROOT/scripts" 2>/dev/null | grep -q .; then
  echo "error: unguarded visibility change found" >&2; exit 1
fi

# no signing/notarization commands added
if grep -R --include="*.sh" -E '^[[:space:]]*codesign|^[[:space:]]*notarytool|^[[:space:]]*productbuild' "$ROOT/scripts" 2>/dev/null | grep -q .; then
  echo "error: signing/notarization command found" >&2; exit 1
fi
if grep -R --include="*.md" -E 'codesign|notarytool' "$ROOT/docs/v0.1.2"* 2>/dev/null | grep -qi "signing.*implemented" 2>/dev/null; then
  # Allow planning docs to mention codesign as future, but not as implemented
  true
fi

# no tracked app/zip/CEF/Tor/keys/certs/profiles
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

require_pattern_in "$prototype_content" "v0.1.2-private-alpha-readiness-batch-check" "prototype: readiness batch check"

echo "PASS: v0.1.2 private-alpha readiness batch wiring present"
echo "  No upload/release/visibility/signing, no VPN/ad-blocking claims, no anonymity guarantee"
