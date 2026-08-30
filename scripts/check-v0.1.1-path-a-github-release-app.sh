#!/bin/sh
# CI-safe validator for Lethe Browser v0.1.1 Path A GitHub Release app branch.
# No network, browser, Tor, CEF launch, app launch, upload, release, or visibility change.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DECISION="$ROOT/docs/v0.1.1-path-a-github-release-app.md"
BOUNDARIES="$ROOT/docs/v0.1.1-path-a-runtime-packaging-boundaries.md"
INSTALL_GUIDE="$ROOT/docs/v0.1.1-path-a-macos-install-open-guide.md"
RELEASE_NOTES="$ROOT/docs/v0.1.1-path-a-github-release-notes.md"
ARTIFACT_RECORD="$ROOT/docs/v0.1.1-path-a-local-artifact-record.md"
BUILD_SCRIPT="$ROOT/scripts/build-v0.1.1-path-a-release-app.sh"
UPLOAD_SCRIPT="$ROOT/scripts/create-v0.1.1-path-a-github-release.sh"
CHECK_SCRIPT="$ROOT/scripts/check-v0.1.1-path-a-github-release-app.sh"
ARTIFACT_CHECK="$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
README="$ROOT/README.md"
UI_APP="$ROOT/apps/desktop/ui/src/App.tsx"
UI_INDEX="$ROOT/apps/desktop/ui/index.html"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
WORKFLOW="$ROOT/.github/workflows/ci.yml"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_heading() {
  content="$1"; heading="$2"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then echo "error: missing heading: $heading" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}
require_pattern_absent_in() {
  content="$1"; pattern="$2"; label="$3"
  if printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: forbidden $label: $pattern" >&2; exit 1; fi
}

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|not claim|not production|no production|not intended|must not|forbidden|blocked|NOT RUN|NOT CREATED|NOT PERFORMED|DO NOT RUN|Path A|unsigned|unnotarized|intentionally absent|explicit human|not leak-proof|not for high-risk|not uploaded|no paid Apple|PREPARED|PENDING|TBD|requires explicit|may warn|Gatekeeper'
}

check_unsafe_line() {
  line="$1"; phrase="$2"
  if ! printf '%s' "$line" | grep -Eqi "$phrase"; then return 0; fi
  if is_negated_context "$line"; then return 0; fi
  echo "error: unsafe standalone claim ($phrase): $line" >&2
  return 1
}

require_file "$DECISION" "Path A decision doc"
require_file "$BOUNDARIES" "runtime boundaries doc"
require_file "$INSTALL_GUIDE" "install guide"
require_file "$RELEASE_NOTES" "release notes"
require_file "$ARTIFACT_RECORD" "artifact record"
require_file "$BUILD_SCRIPT" "build script"
require_file "$UPLOAD_SCRIPT" "upload script"
require_file "$README" "README"
require_file "$UI_APP" "App.tsx"
require_file "$UI_INDEX" "index.html"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$ARTIFACT_CHECK" "artifact boundaries check"
require_file "$WORKFLOW" "CI workflow"

decision_content="$(cat "$DECISION")"
boundaries_content="$(cat "$BOUNDARIES")"
install_content="$(cat "$INSTALL_GUIDE")"
notes_content="$(cat "$RELEASE_NOTES")"
record_content="$(cat "$ARTIFACT_RECORD")"
build_content="$(cat "$BUILD_SCRIPT")"
upload_content="$(cat "$UPLOAD_SCRIPT")"
prototype_content="$(cat "$PROTOTYPE")"
workflow_content="$(cat "$WORKFLOW")"
ui_brand_content="$(cat "$UI_APP")
$(cat "$UI_INDEX")"

echo "==> Lethe Browser v0.1.1 Path A GitHub Release app check"
echo "Repository: $ROOT"
echo

require_heading "$decision_content" "# Lethe Browser v0.1.1 Path A GitHub Release App"
require_heading "$decision_content" "## 1. Path A release decision"

for phrase in \
  "v0.1.1-private-alpha" \
  "Path A" \
  "unsigned" \
  "unnotarized" \
  "no paid Apple Developer account" \
  "does not guarantee anonymity" \
  "not production ready" \
  "build/v0.1.1-path-a/" \
  "Lethe Browser.app" \
  "Lethe-Browser-v0.1.1-private-alpha-macos-unsigned.zip" \
  "explicit human action" \
  "external browsing/leak tests" \
  "NOT RUN"
do
  require_pattern_in "$decision_content" "$phrase" "decision doc: $phrase"
done

require_pattern_in "$build_content" "--check-only" "build script: check-only"
require_pattern_in "$build_content" "--plan" "build script: plan"
require_pattern_in "$build_content" "--build" "build script: build"
require_pattern_in "$install_content" "right-click" "install guide: conservative open"
require_pattern_in "$install_content" "Do not disable Gatekeeper globally" "install guide: no gatekeeper disable"
require_pattern_in "$notes_content" "unsigned" "release notes: unsigned"
require_pattern_in "$notes_content" "unnotarized" "release notes: unnotarized"
require_pattern_in "$record_content" "path_a_v0_1_1" "artifact record: path_a category"
require_pattern_in "$upload_content" "LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1" "upload gate"
require_pattern_in "$upload_content" "gh release create" "upload script: gh release create"
require_pattern_in "$prototype_content" "v0.1.1-path-a-github-release-app-check" "prototype check"

# Upload script must not be invoked from CI or check scripts
if printf '%s' "$workflow_content" | grep -qF 'create-v0.1.1-path-a-github-release.sh'; then
  echo "error: CI workflow must not call upload script" >&2
  exit 1
fi
if printf '%s' "$CHECK_SCRIPT" | grep -qF 'create-v0.1.1-path-a-github-release.sh'; then
  echo "error: check script must not call upload script" >&2
  exit 1
fi
# Prototype may expose the safe preflight check, but must not expose actual upload command (create-v0.1.1-path-a-github-release)
if printf '%s' "$prototype_content" | grep -q 'create-v0.1.1-path-a-github-release'; then
  echo "error: prototype must not expose upload command" >&2
  exit 1
fi
# Also forbid any other path-a *upload* exposure except the allowed preflight check
if printf '%s' "$prototype_content" | grep -E 'path-a.*upload' | grep -qv 'release-upload-preflight' | grep -q .; then
  echo "error: prototype must not expose upload command" >&2
  exit 1
fi

require_pattern_in "$(cat "$ROOT/.gitignore")" "build/v0.1.1-path-a/" "gitignore path-a output"

for forbidden in LetheSec CyberHealthScore cyberhealthscore.app lethesec; do
  require_pattern_absent_in "$ui_brand_content" "$forbidden" "browser UI: $forbidden"
done

if command -v git >/dev/null 2>&1; then
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"
  for pattern in '\.pem$' '\.p12$' '\.key$' '\.mobileprovision$' 'id_rsa' 'id_ed25519'; do
    key_hits="$(printf '%s\n' "$tracked_files" | grep -Ei "$pattern" || true)"
    if [ -n "$key_hits" ]; then
      echo "error: possible private key/cert in tracked files:" >&2
      printf '%s\n' "$key_hits" >&2
      exit 1
    fi
  done
  staged_files="$(git -C "$ROOT" diff --cached --name-only 2>/dev/null || true)"
  staged_hits="$(printf '%s\n' "$staged_files" | grep -E '\.app(/|$)|build/v0\.1\.1-path-a/|Lethe-Browser-v0\.1\.1.*\.zip|Chromium Embedded Framework|(^|/)tor$|\.pem$|\.key$|\.p12$' || true)"
  if [ -n "$staged_hits" ]; then
    echo "error: staged artifact/key detected:" >&2
    printf '%s\n' "$staged_hits" >&2
    exit 1
  fi
  app_tracked="$(printf '%s\n' "$tracked_files" | grep -E '\.app(/|$)' || true)"
  if [ -n "$app_tracked" ]; then
    echo "error: tracked .app bundle:" >&2
    printf '%s\n' "$app_tracked" >&2
    exit 1
  fi
fi

unsafe_found=0
scan_content="$decision_content
$install_content
$notes_content
$record_content
$boundaries_content"
while IFS= read -r line || [ -n "$line" ]; do
  [ -n "$line" ] || continue
  for phrase in \
    'anonymous browser' \
    'guaranteed privacy' \
    'secure dark-web browser' \
    'safe for high-risk browsing' \
    'production-ready release' \
    'leak-proof browser' \
    'military-grade' \
    'fully secure'
  do
    if ! check_unsafe_line "$line" "$phrase"; then
      unsafe_found=1
    fi
  done
done <<EOF
$scan_content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo
echo "Running artifact boundary check..."
"$ARTIFACT_CHECK"

PACKAGED_RUNTIME_CHECK="$ROOT/scripts/check-v0.1.1-path-a-packaged-runtime-crash-fix.sh"
BLOCKER_FIX_CHECK="$ROOT/scripts/check-v0.1.1-path-a-release-blocker-fix.sh"
if [ -f "$BLOCKER_FIX_CHECK" ]; then
  echo
  echo "Note: release blocker fix check available at $BLOCKER_FIX_CHECK"
  echo "      Run ./scripts/ltor-prototype.sh v0.1.1-path-a-release-blocker-fix-check"
fi
if [ -f "$PACKAGED_RUNTIME_CHECK" ]; then
  echo
  echo "Note: packaged runtime/crash fix check available at $PACKAGED_RUNTIME_CHECK"
  echo "      Run ./scripts/ltor-prototype.sh v0.1.1-path-a-packaged-runtime-crash-fix-check"
fi

echo
echo "OK: v0.1.1 Path A GitHub Release app validated (CI-safe; unsigned/unnotarized warnings present; no upload; no release)."
