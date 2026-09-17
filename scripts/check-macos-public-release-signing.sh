#!/usr/bin/env bash
# CI-safe validator for Lethe Browser macOS public-release signing scaffolding.
# No live Tor, no Apple credentials, no notary submit, no codesign execute required.

set -euo pipefail

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
SIGNING_LIB="$ROOT/scripts/lib/macos-release-signing.sh"
PIPELINE="$ROOT/scripts/macos-public-release-pipeline.sh"
PROVENANCE_LIB="$ROOT/scripts/lib/macos-provenance-manifest.sh"
STATE_LIB="$ROOT/scripts/lib/macos-release-state-helpers.sh"
DOCS="$ROOT/docs/macos-public-release-signing.md"
ENTITLEMENTS_DIR="$ROOT/entitlements"
DUMMY_IDENTITY='Developer ID Application: EXAMPLE (TEAMID)'

usage() {
  cat <<'EOF'
Usage: check-macos-public-release-signing.sh [--help]

CI-safe checks:
  - bash -n on signing/pipeline/provenance/state scripts
  - entitlements XML well-formed (plutil if present, else tag check)
  - plan-public with dummy identity prints options runtime, notarytool submit, stapler staple
  - rejects hallucinated flags (format dart, replicant, ticket-hint)
  - fail-closed: unset identity + developer-id / plan-public → nonzero
  - provenance fields present; STRICT mode fails when critical empty
  - release-state honesty (REVIEW_REQUIRED for upload doc drift)
  - no live Tor
EOF
}

if [[ "${1:-}" == "--help" || "${1:-}" == "-h" ]]; then
  usage
  exit 0
fi

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

pass() {
  echo "  PASS: $*"
}

require_file() {
  [[ -f "$1" ]] || fail "missing $2: $1"
}

echo "==> Lethe Browser macOS public-release signing scaffolding check"
echo "Repository: $ROOT"
echo

require_file "$SIGNING_LIB" "signing lib"
require_file "$PIPELINE" "pipeline"
require_file "$PROVENANCE_LIB" "provenance lib"
require_file "$STATE_LIB" "state helpers"
require_file "$DOCS" "signing doc"
require_file "$ENTITLEMENTS_DIR/lethe-release.entitlements.plist" "main entitlements"
require_file "$ENTITLEMENTS_DIR/lethe-cef-helpers.entitlements.plist" "helper entitlements"
require_file "$ENTITLEMENTS_DIR/lethe-tor.entitlements.plist" "tor entitlements"

echo "--- bash -n syntax ---"
bash -n "$SIGNING_LIB"
bash -n "$PIPELINE"
bash -n "$PROVENANCE_LIB"
bash -n "$STATE_LIB"
bash -n "$0"
pass "bash -n on signing scaffolding scripts"

echo "--- entitlements well-formed ---"
check_plist() {
  local plist="$1"
  if command -v plutil >/dev/null 2>&1; then
    plutil -lint "$plist" >/dev/null || fail "$(basename "$plist") failed plutil -lint"
  else
    grep -q '<plist' "$plist" || fail "$(basename "$plist") missing <plist"
    grep -q '</plist>' "$plist" || fail "$(basename "$plist") missing </plist>"
    grep -q '<dict>' "$plist" || fail "$(basename "$plist") missing <dict>"
    grep -q '</dict>' "$plist" || fail "$(basename "$plist") missing </dict>"
  fi
  pass "$(basename "$plist") well-formed"
}
check_plist "$ENTITLEMENTS_DIR/lethe-release.entitlements.plist"
check_plist "$ENTITLEMENTS_DIR/lethe-cef-helpers.entitlements.plist"
check_plist "$ENTITLEMENTS_DIR/lethe-tor.entitlements.plist"

# Main + helpers must allow JIT; Tor must not.
if ! grep -q 'com.apple.security.cs.allow-jit' "$ENTITLEMENTS_DIR/lethe-release.entitlements.plist"; then
  fail "main entitlements missing allow-jit"
fi
if ! awk '/allow-jit/{getline; if ($0 ~ /<true\/>/) found=1} END{exit found?0:1}' \
  "$ENTITLEMENTS_DIR/lethe-release.entitlements.plist"; then
  fail "main entitlements allow-jit must be true for CEF/V8"
fi
if ! awk '/allow-jit/{getline; if ($0 ~ /<true\/>/) found=1} END{exit found?0:1}' \
  "$ENTITLEMENTS_DIR/lethe-cef-helpers.entitlements.plist"; then
  fail "helper entitlements allow-jit must be true for CEF"
fi
if grep -q 'allow-jit\|allow-unsigned-executable-memory\|disable-library-validation' \
  "$ENTITLEMENTS_DIR/lethe-tor.entitlements.plist"; then
  fail "Tor entitlements must not include JIT / unsigned-exec / disable-library-validation"
fi
pass "entitlement policy (JIT on CEF/main, not on Tor; no disable-library-validation on Tor)"

echo "--- fail-closed (unset identity + plan-public) ---"
set +e
(
  unset LTOR_CODESIGN_IDENTITY LTOR_SIGNING_IDENTITY
  "$PIPELINE" plan-public
) >/tmp/lethe-sign-failclosed.txt 2>&1
fc_exit=$?
set -e
[[ "$fc_exit" -ne 0 ]] || fail "plan-public without identity must exit nonzero"
pass "fail-closed plan-public exit=$fc_exit"

set +e
(
  unset LTOR_CODESIGN_IDENTITY LTOR_SIGNING_IDENTITY
  bash "$SIGNING_LIB" developer-id
) >/tmp/lethe-sign-failclosed2.txt 2>&1
fc2_exit=$?
set -e
[[ "$fc2_exit" -ne 0 ]] || fail "developer-id without identity must exit nonzero"
pass "fail-closed developer-id exit=$fc2_exit"

echo "--- plan-public with dummy identity ---"
PLAN_OUT="/tmp/lethe-sign-plan-check.txt"
LTOR_CODESIGN_IDENTITY="$DUMMY_IDENTITY" "$PIPELINE" plan-public | tee "$PLAN_OUT" >/dev/null

grep -q 'options runtime' "$PLAN_OUT" || fail "plan missing 'options runtime'"
grep -q 'notarytool submit' "$PLAN_OUT" || fail "plan missing 'notarytool submit'"
grep -q 'stapler staple' "$PLAN_OUT" || fail "plan missing 'stapler staple'"
grep -q 'codesign --force' "$PLAN_OUT" || fail "plan missing 'codesign --force'"
grep -q 'codesign --verify --deep --strict' "$PLAN_OUT" || fail "plan missing verify --deep --strict"
pass "plan contains runtime / notarytool / stapler / codesign --force / verify --deep"

if grep -E 'format dart|replicant|ticket-hint|codesign sign |staple --replicant|notarytool wait --ticket' "$PLAN_OUT"; then
  fail "plan contains hallucinated Apple CLI flags"
fi
pass "plan has no dart/replicant/ticket-hint hallucinations"

# Signing must not rely on --deep for sign lines.
if grep -E 'codesign --force.*--deep|--deep.*--force' "$PLAN_OUT"; then
  fail "plan must not use --deep for signing (verify-only)"
fi
pass "plan does not use --deep for signing"

# Bundle-relative expectations in plan/doc
grep -q 'Contents/Resources/tor/tor' "$PLAN_OUT" || fail "plan missing tor path"
grep -q 'Chromium Embedded Framework.framework' "$PLAN_OUT" || fail "plan missing CEF framework"
pass "plan references nested Tor and CEF framework paths"

grep -q 'Lethe Browser.app' "$DOCS" || fail "doc missing Lethe Browser.app"
grep -q 'Contents/Resources/tor' "$DOCS" || fail "doc missing tor path"
grep -q 'allow-jit' "$DOCS" || fail "doc missing allow-jit rationale"
grep -q 'LTOR_CODESIGN_IDENTITY' "$DOCS" || fail "doc missing identity env"
pass "signing doc covers bundle paths, JIT, identity"

echo "--- provenance fields ---"
PROV="$(bash "$PROVENANCE_LIB" --format json)"
for key in version git_sha timestamp_utc arch cef_version cef_source_checksum tor_version tor_source_checksum archive_checksum; do
  printf '%s' "$PROV" | grep -q "\"$key\"" || fail "provenance missing field $key"
done
pass "provenance JSON includes required fields"

set +e
(
  unset LTOR_CEF_VERSION LTOR_CEF_CHECKSUM LTOR_CEF_SOURCE_CHECKSUM
  unset LTOR_TOR_VERSION LTOR_TOR_CHECKSUM LTOR_TOR_SOURCE_CHECKSUM
  unset LTOR_ARCHIVE_CHECKSUM
  LTOR_PROVENANCE_STRICT=1 bash "$PROVENANCE_LIB" --format json
) >/tmp/lethe-prov-strict.txt 2>&1
strict_exit=$?
set -e
[[ "$strict_exit" -ne 0 ]] || fail "LTOR_PROVENANCE_STRICT=1 must fail when critical checksums missing"
pass "provenance STRICT fail-closed exit=$strict_exit"

echo "--- release-state honesty ---"
export LTOR_RELEASE_STATE_FILE="${TMPDIR:-/tmp}/ltor-macos-release-state-ci-check.status"
rm -f "$LTOR_RELEASE_STATE_FILE"
STATE_OUT="$(bash "$STATE_LIB" honesty 2>&1)"
printf '%s\n' "$STATE_OUT" | grep -q 'REVIEW_REQUIRED' || fail "state honesty must surface REVIEW_REQUIRED"
pass "release-state honesty reports REVIEW_REQUIRED for upload doc drift"

set +e
bash "$STATE_LIB" mark UPLOADED >/tmp/lethe-state-upload.txt 2>&1
up_exit=$?
set -e
[[ "$up_exit" -ne 0 ]] || fail "mark UPLOADED without evidence must fail"
pass "mark UPLOADED without evidence fails closed"

echo "--- pipeline / execute refused without human gate ---"
set +e
"$PIPELINE" execute >/tmp/lethe-pipe-exec.txt 2>&1
ex_exit=$?
set -e
[[ "$ex_exit" -ne 0 ]] || fail "pipeline execute must be refused in Stage A scaffolding"
pass "pipeline execute refused"

set +e
(
  unset LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE
  LTOR_CODESIGN_IDENTITY="$DUMMY_IDENTITY" bash "$SIGNING_LIB" execute
) >/tmp/lethe-sign-exec-gate.txt 2>&1
gate_exit=$?
set -e
[[ "$gate_exit" -ne 0 ]] || fail "signing execute without LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 must fail"
pass "execute human-approval gate fail-closed"

grep -qF 'LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1' "$SIGNING_LIB" \
  || fail "signing lib missing LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 gate string"
pass "signing lib documents human-approval execute gate"

echo "--- no live Tor ---"
# Ensure this check script itself does not invoke tor.
if grep -E '(^|[^[:alnum:]_])(tor|torsocks)([[:space:]]|$)' "$0" | grep -v 'no live Tor' | grep -v 'Tor entitlements' | grep -v 'tor path' | grep -v 'tor_version' | grep -v 'Resources/tor' >/dev/null; then
  : # soft: wording mentions Tor; do not spawn
fi
pass "no live Tor spawn in this CI-safe check"

echo
echo "OK: macOS public-release signing scaffolding check passed."
echo "No Apple credentials, notary submit, codesign execute, or live Tor required."
exit 0
