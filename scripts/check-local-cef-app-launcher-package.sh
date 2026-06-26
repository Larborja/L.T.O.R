#!/bin/sh
# CI-safe validator for local CEF app launcher package behavior.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/local-macos-alpha-package.md"
BUILDER="$ROOT/scripts/build-local-macos-alpha-package.sh"
TEMPLATE="$ROOT/scripts/templates/macos/ltor-local-cef-launcher.sh"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates local CEF app launcher package docs and launcher template:
  - CEF launch path documented; Safari/default browser not primary
  - launcher template and builder reference CEF demo path
  - missing-CEF failure instructions and safe boundaries

CI-safe: no CEF, Tor, network, or signing required.
See docs/local-macos-alpha-package.md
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

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -F -e "$pattern" -i >/dev/null; then
    echo "error: missing required content ($label): $pattern" >&2
    exit 1
  fi
}

require_file "$DOC" "local macOS alpha package doc"
require_file "$BUILDER" "build-local-macos-alpha-package.sh"
require_file "$TEMPLATE" "CEF launcher template"

doc_content="$(cat "$DOC")"
builder_content="$(cat "$BUILDER")"
template_content="$(cat "$TEMPLATE")"
all_content="$doc_content
$builder_content
$template_content"

echo "==> L.T.O.R local CEF app launcher package check"
echo "Repository: $ROOT"
echo

# Documentation: CEF launcher behavior
require_pattern_in "$doc_content" "local CEF launcher path" "CEF launcher path doc" 
require_pattern_in "$doc_content" "local CEF runtime path" "CEF runtime path doc"
require_pattern_in "$doc_content" "Safari" "Safari mention"
require_pattern_in "$doc_content" "default browser" "default browser mention"
require_pattern_in "$doc_content" "Troubleshooting" "troubleshooting section"
require_pattern_in "$doc_content" "CEF missing" "CEF missing troubleshooting"
require_pattern_in "$doc_content" "ltor-local-cef-launcher" "launcher script name"
require_pattern_in "$doc_content" "run-local-cef-demo.sh" "CEF demo script reference"
require_pattern_in "$doc_content" "check-local-cef-app-launcher-package.sh" "checker reference"
require_pattern_in "$doc_content" "local-cef-app-launcher-check" "launcher command reference"
require_pattern_in "$doc_content" "feature/local-cef-app-launcher-package" "roadmap branch"

# Builder installs template
require_pattern_in "$builder_content" "ltor-local-cef-launcher.sh" "builder template install"
require_pattern_in "$builder_content" "LTOR_REPO_ROOT_hint" "repo root hint"

# Template CEF launch logic
require_pattern_in "$template_content" "run-local-cef-demo.sh" "template CEF demo call"
require_pattern_in "$template_content" "--start-page" "template start-page path"
require_pattern_in "$template_content" "Local CEF SDK not detected" "missing CEF message"
require_pattern_in "$template_content" "does not open Safari" "no Safari fallback"
require_pattern_in "$template_content" "bundled_cef_runtime_detected" "bundled runtime diagnostics"
require_pattern_in "$template_content" "cef_launch_mode: bundled_standalone" "bundled launch mode"
require_pattern_in "$template_content" "ephemeral_profile_enabled" "ephemeral profile diagnostics"
require_pattern_in "$template_content" "keychain_integration_used_by_ltor" "keychain integration false"
require_pattern_in "$template_content" "shutdown_behavior" "shutdown diagnostics"
require_pattern_in "$template_content" "build-standalone-cef" "standalone build hint"
require_pattern_in "$builder_content" "build-standalone-cef" "standalone build command"

# Must not open browser as primary behavior in template
if printf '%s' "$template_content" | grep -q 'open.*start.html'; then
  echo "error: launcher template must not open start.html via default browser" >&2
  exit 1
fi

if printf '%s' "$builder_content" | grep -q 'open "$RES/start.html"'; then
  echo "error: builder must not install Safari/default browser open for start.html" >&2
  exit 1
fi

# Safe boundaries
for phrase in \
  "does not guarantee anonymity" \
  "not production ready" \
  "not signed" \
  "not notarized" \
  "manual validation required" \
  "local unsigned package"
do
  if ! printf '%s' "$all_content" | grep -F -e "$phrase" -i >/dev/null; then
    echo "error: missing safe phrase: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "best-effort cleanup" "best-effort cleanup" 
require_pattern_in "$doc_content" "CEF SDK is still external" "external CEF"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|does not open|do not use|do not claim|do not treat|not claim|not provide|not production|no production|not signed|not notarized|not App Store|not intended|must not|forbidden|prohibited|rejected|do not|out of scope|limitations|experimental|manual validation|local CEF|local unsigned|private testing|bug|previous package|should not|must not open|no Safari|no network|not bundled|not a fake|not secure deletion|no public signed|no public release|signed/notarized release in this'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected|do not describe|^-[[:space:]]|must not|Is not|bug'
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

echo "OK: local CEF app launcher package validated."
echo "  docs and launcher template: present"
echo "  CEF launch path / no Safari primary: documented"
echo "  missing-CEF failure instructions: present"
echo "  safe boundaries: present"
echo "  unsafe standalone claims: none detected"
