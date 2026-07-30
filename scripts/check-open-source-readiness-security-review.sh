#!/bin/sh
# CI-safe validator for open-source readiness security review.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
REVIEW_DOC="$ROOT/docs/open-source-readiness-security-review.md"
README="$ROOT/README.md"
SECURITY="$ROOT/SECURITY.md"
CONTRIBUTING="$ROOT/CONTRIBUTING.md"
CONDUCT="$ROOT/CODE_OF_CONDUCT.md"
GOV_DOC="$ROOT/docs/open-source-governance.md"
THREAT_MODEL="$ROOT/docs/security-threat-model-alpha.md"
ALPHA_HARDENING="$ROOT/docs/alpha-hardening-checklist.md"
TOR_RUNTIME_DOC="$ROOT/docs/tor-runtime.md"
CEF_ENFORCEMENT="$ROOT/docs/cef-enforcement-plan.md"
LOCAL_ALPHA="$ROOT/docs/local-alpha-runtime-validation.md"
ACTUAL_OPT_IN_RS="$ROOT/crates/ltor-tor/src/private_alpha_local_spawn_actual_opt_in_scaffold.rs"
CI_WORKFLOW="$ROOT/.github/workflows/ci.yml"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates open-source readiness security review documentation and conservative
repo boundaries. CI-safe: no CEF, Tor, network, or signing required.

See $REVIEW_DOC
EOF
}

if [ "${1:-}" = "--help" ] || [ "${1:-}" = "-h" ]; then
  usage
  exit 0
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
  label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: missing required heading ($label): $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$REVIEW_DOC" "open-source readiness security review doc"
require_file "$README" "README.md"
require_file "$SECURITY" "SECURITY.md"
require_file "$CONTRIBUTING" "CONTRIBUTING.md"
require_file "$CONDUCT" "CODE_OF_CONDUCT.md"
require_file "$GOV_DOC" "open-source governance doc"
require_file "$THREAT_MODEL" "security threat model"
require_file "$ALPHA_HARDENING" "alpha hardening checklist"
require_file "$TOR_RUNTIME_DOC" "tor runtime doc"
require_file "$CEF_ENFORCEMENT" "cef enforcement plan"
require_file "$LOCAL_ALPHA" "local alpha runtime validation"
require_file "$ACTUAL_OPT_IN_RS" "actual opt-in scaffold rust module"
require_file "$CI_WORKFLOW" "CI workflow"
require_file "$PROTOTYPE" "ltor-prototype script"

review_content="$(cat "$REVIEW_DOC")"
readme_content="$(cat "$README")"
ci_content="$(cat "$CI_WORKFLOW")"
prototype_content="$(cat "$PROTOTYPE")"
echo "==> L.T.O.R open-source readiness security review check"
echo "Repository: $ROOT"
echo

require_heading "$review_content" "# Open-Source Readiness Security Review" "review doc title"
require_heading "$review_content" "## Purpose" "review purpose"
require_heading "$review_content" "## This Checkpoint Does Not" "review boundaries"
require_heading "$review_content" "## Security Readiness Checklist" "readiness checklist"
require_heading "$review_content" "## CI Policy" "ci policy"
require_heading "$review_content" "## Public Release Status" "public release status"
require_heading "$review_content" "## Manual Notes Before Making the Repository Public" "manual notes"

for phrase in \
  "experimental" \
  "private alpha" \
  "Manual validation required" \
  "does not guarantee anonymity" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "make the repository public" \
  "change GitHub visibility" \
  "CEF-free, Tor-free, network-free, signing-free" \
  "no bundled Tor binaries" \
  "no bundled CEF SDK" \
  "not ready"
do
  require_pattern_in "$review_content" "$phrase" "review safe wording: $phrase"
done

for boundary in \
  "No secrets or tokens" \
  "No Keychain automation" \
  "No AppleScript" \
  "No live Tor launch" \
  "No Tor execution" \
  "No live CEF proxy apply" \
  "No external browsing unlock" \
  "No direct clearnet fallback" \
  "No proxy bypass"
do
  require_pattern_in "$review_content" "$boundary" "review boundary: $boundary"
done

require_pattern_in "$review_content" "open-source-readiness-security-review-check" "prototype check command"
require_pattern_in "$review_content" "feature/tor-runtime-private-alpha-live-spawn-planning" "next branch reference"
require_pattern_in "$review_content" "tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold" "actual opt-in scaffold reference"
require_pattern_in "$readme_content" "open-source-governance.md" "README governance reference"
require_pattern_in "$prototype_content" "open-source-readiness-security-review-check" "prototype command"

# CI remains offline-safe
for forbidden_ci in \
  "LTOR_ENABLE_LOCAL_CEF=ON" \
  "notarytool" \
  "codesign" \
  "tor --" \
  "curl http" \
  "wget "
do
  if printf '%s' "$ci_content" | grep -qi "$forbidden_ci"; then
    echo "error: CI workflow contains prohibited pattern: $forbidden_ci" >&2
    exit 1
  fi
done

require_pattern_in "$ci_content" "check-ui.sh" "CI UI check"
require_pattern_in "$ci_content" "check-rust.sh" "CI rust check"
require_pattern_in "$ci_content" "check-native-placeholder.sh" "CI native placeholder check"

# No bundled Tor/CEF binaries in tracked source paths (conservative; local unpack dirs excluded)
if find "$ROOT" \
  -path "$ROOT/.git" -prune -o \
  -path "$ROOT/target" -prune -o \
  -path "$ROOT/build" -prune -o \
  -path "$ROOT/node_modules" -prune -o \
  -path "$ROOT/third_party_local" -prune -o \
  -type f \( -name 'tor' -o -name 'tor.exe' -o -name 'libcef.so' -o -name 'libcef.dylib' -o -name 'Chromium Embedded Framework' \) \
  -print 2>/dev/null | grep -q .; then
  echo "error: possible bundled Tor or CEF binary detected in repository tree" >&2
  find "$ROOT" \
    -path "$ROOT/.git" -prune -o \
    -path "$ROOT/target" -prune -o \
    -path "$ROOT/build" -prune -o \
    -path "$ROOT/node_modules" -prune -o \
    -path "$ROOT/third_party_local" -prune -o \
    -type f \( -name 'tor' -o -name 'tor.exe' -o -name 'libcef.so' -o -name 'libcef.dylib' -o -name 'Chromium Embedded Framework' \) \
    -print 2>/dev/null
  exit 1
fi

is_bundled_binary_name() {
  base="$1"
  case "$base" in
    tor|tor.exe|libcef.so|libcef.dylib) return 0 ;;
    Chromium\ Embedded\ Framework) return 0 ;;
    *) return 1 ;;
  esac
}

tracked_binary_hits=""
while IFS= read -r f; do
  [ -n "$f" ] || continue
  if is_bundled_binary_name "$(basename "$f")"; then
    tracked_binary_hits="${tracked_binary_hits}${f}
"
  fi
done <<EOF
$(git -C "$ROOT" ls-files 2>/dev/null || true)
EOF

if [ -n "$tracked_binary_hits" ]; then
  echo "error: possible bundled Tor or CEF binary detected in git-tracked files" >&2
  printf '%s' "$tracked_binary_hits"
  exit 1
fi

# No forbidden automation invocations in scripts.
# Checker guard strings (require_pattern_absent_in, declarative forbidden lists,
# comments) are allowed; executable invocations are not.
is_safe_automation_reference_line() {
  line="$1"
  pattern="$2"

  # Absence guard: checker asserts another file must not contain the pattern.
  case "$line" in
    *require_pattern_absent_in*\"$pattern\"*) return 0 ;;
    *require_pattern_absent_in*\'$pattern\'*) return 0 ;;
  esac

  # Explicit guard label used by manual-close path planning checks.
  case "$line" in
    *"GUI automation guard:"*\"$pattern\"*) return 0 ;;
    *"GUI automation guard:"*$pattern*) return 0 ;;
  esac

  # Comment-only mention.
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//')"
  case "$trimmed" in
    \#*) return 0 ;;
  esac

  # Declarative forbidden-pattern list entry (quoted literal, not a command).
  case "$line" in
    *forbidden*|*prohibited*|*forbidden_auto*|*forbidden_in*)
      case "$line" in
        *\"$pattern\"*|*\'$pattern\'*) return 0 ;;
      esac
      ;;
  esac

  # Quoted list entry line (e.g. `  "osascript" \`) without invocation markers.
  if printf '%s' "$line" | grep -qE '^[[:space:]]*["'"'"']'"$pattern"'["'"'"'][[:space:]]*(\\)?[[:space:]]*$'; then
    return 0
  fi

  return 1
}

scan_scripts_for_forbidden_automation() {
  pattern="$1"
  violation=""

  while IFS= read -r script_path; do
    [ -n "$script_path" ] || continue
    grep -qi "$pattern" "$script_path" 2>/dev/null || continue
    line_no=0
    while IFS= read -r line || [ -n "$line" ]; do
      line_no=$((line_no + 1))
      if printf '%s' "$line" | grep -qi "$pattern"; then
        if ! is_safe_automation_reference_line "$line" "$pattern"; then
          rel_path="${script_path#"$ROOT/"}"
          violation="${rel_path}:${line_no}: ${line}"
          break
        fi
      fi
    done < "$script_path"
    [ -z "$violation" ] || break
  done <<EOF
$(find "$ROOT/scripts" -type f \
  ! -name 'check-open-source-readiness-security-review.sh' \
  ! -name 'check-open-source-ci-safety-audit.sh' \
  ! -name 'check-open-source-public-repo-final-review.sh' \
  2>/dev/null)
EOF

  if [ -n "$violation" ]; then
    echo "error: scripts contain prohibited automation invocation: $pattern" >&2
    echo "       $violation" >&2
    exit 1
  fi
}

for forbidden_auto in \
  "osascript" \
  "tell application" \
  "security find-generic-password" \
  "security add-generic-password" \
  "/usr/bin/lldb"
do
  scan_scripts_for_forbidden_automation "$forbidden_auto"
done

# Conservative secret pattern scan on tracked text (not exhaustive)
tracked_text=""
while IFS= read -r f; do
  [ -n "$f" ] || continue
  case "$f" in
    scripts/check-open-source-readiness-security-review.sh) continue ;;
    *.png|*.jpg|*.jpeg|*.gif|*.ico|*.zip|*.dmg) continue ;;
    *.app/*) continue ;;
  esac
  if [ -f "$ROOT/$f" ]; then
    tracked_text="${tracked_text}$(cat "$ROOT/$f")
"
  fi
done <<EOF
$(git -C "$ROOT" ls-files 2>/dev/null || true)
EOF

for secret_pattern in \
  'AKIA[0-9A-Z]\{16\}' \
  'ghp_[A-Za-z0-9]\{36\}' \
  'gho_[A-Za-z0-9]\{36\}' \
  'BEGIN RSA PRIVATE KEY' \
  'BEGIN OPENSSH PRIVATE KEY'
do
  if printf '%s' "$tracked_text" | grep -qE "$secret_pattern"; then
    echo "error: possible secret/token pattern detected in tracked files: $secret_pattern" >&2
    exit 1
  fi
done

# Actual opt-in scaffold remains diagnostics-only
require_pattern_in "$(cat "$ACTUAL_OPT_IN_RS")" "diagnostics/check-only" "actual opt-in diagnostics-only"
require_pattern_in "$(cat "$ACTUAL_OPT_IN_RS")" "!scaffold.tor_private_alpha_local_spawn_actual_opt_in_live_path_reachable_by_default" "actual opt-in live path not reachable by default"

echo "OK: open-source readiness security review validated."
echo "  review document: present"
echo "  governance and security docs: present"
echo "  CI workflow: offline-safe"
echo "  bundled Tor/CEF binaries: none detected in tracked paths (third_party_local excluded)"
echo "  forbidden automation in scripts: none detected"
echo "  obvious secret patterns in tracked files: none detected"
echo
echo "Note: this check is CI-safe — no Tor execution, spawn, connect, CEF apply, network, or signing."
