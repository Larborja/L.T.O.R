#!/bin/sh
# CI-safe validator for private-alpha release artifact and source-control boundaries.
# No artifact creation, no network, no Tor, no CEF launch.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
GITIGNORE="$ROOT/.gitignore"
WORKFLOW="$ROOT/.github/workflows/ci.yml"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"

require_file() {
  path="$1"; label="$2"
  if [ ! -f "$path" ]; then echo "error: missing $label: $path" >&2; exit 1; fi
}
require_pattern_in() {
  content="$1"; pattern="$2"; label="$3"
  if ! printf '%s' "$content" | grep -qiF -e "$pattern"; then echo "error: missing $label: $pattern" >&2; exit 1; fi
}

require_file "$GITIGNORE" ".gitignore"
require_file "$WORKFLOW" "CI workflow"
require_file "$PROTOTYPE" "ltor-prototype"

gitignore_content="$(cat "$GITIGNORE")"
workflow_content="$(cat "$WORKFLOW")"
prototype_content="$(cat "$PROTOTYPE")"

echo "==> Lethe Browser private-alpha release artifact boundaries"
echo "Repository: $ROOT"
echo

require_pattern_in "$gitignore_content" "build/" "gitignore build/"
require_pattern_in "$gitignore_content" "build/private-alpha-release-candidate/" "gitignore RC output"
require_pattern_in "$gitignore_content" "build/v0.1.1-path-a/" "gitignore Path A output"
require_pattern_in "$gitignore_content" "build/v0.1.2-path-a/" "gitignore Path A v0.1.2 output"
require_pattern_in "$gitignore_content" "third_party_local/cef/" "gitignore CEF SDK"

if ! command -v git >/dev/null 2>&1; then
  echo "note: git not available — skipping tracked-file scans" >&2
else
  tracked_files="$(git -C "$ROOT" ls-files 2>/dev/null || true)"

  # No tracked .app bundles
  app_hits="$(printf '%s\n' "$tracked_files" | grep -E '\.app(/|$)' || true)"
  if [ -n "$app_hits" ]; then
    echo "error: tracked .app bundle detected:" >&2
    printf '%s\n' "$app_hits" >&2
    exit 1
  fi

  # No tracked private-alpha zip artifacts (allow small PNG brand assets only)
  zip_hits="$(printf '%s\n' "$tracked_files" | grep -Ei '\.zip$|private-alpha.*\.zip' || true)"
  if [ -n "$zip_hits" ]; then
    echo "error: tracked zip artifact detected:" >&2
    printf '%s\n' "$zip_hits" >&2
    exit 1
  fi

  # No tracked dmg
  dmg_hits="$(printf '%s\n' "$tracked_files" | grep -Ei '\.dmg$' || true)"
  if [ -n "$dmg_hits" ]; then
    echo "error: tracked dmg artifact detected:" >&2
    printf '%s\n' "$dmg_hits" >&2
    exit 1
  fi

  is_bundled_binary_name() {
    case "$1" in
      tor|tor.exe|libtor.so|libtor.dylib) return 0 ;;
      libcef.so|libcef.dylib|libcef.dll|Chromium\ Embedded\ Framework) return 0 ;;
      cefclient|cefsimple|cef_sandbox) return 0 ;;
      *) return 1 ;;
    esac
  }

  binary_hits=""
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    base="$(basename "$f")"
    if is_bundled_binary_name "$base"; then
      binary_hits="${binary_hits}${f}
"
    fi
    case "$f" in
      */Chromium\ Embedded\ Framework.framework/*) binary_hits="${binary_hits}${f}
" ;;
      third_party_local/cef/*) binary_hits="${binary_hits}${f}
" ;;
    esac
  done <<EOF
$tracked_files
EOF

  if [ -n "$binary_hits" ]; then
    echo "error: possible Tor/CEF binary in tracked files:" >&2
    printf '%s' "$binary_hits" >&2
    exit 1
  fi

  # No staged generated RC artifacts
  if git -C "$ROOT" rev-parse --git-dir >/dev/null 2>&1; then
    staged_files="$(git -C "$ROOT" diff --cached --name-only 2>/dev/null || true)"
    staged_hits="$(printf '%s\n' "$staged_files" | grep -E '\.app(/|$)|private-alpha-release-candidate|Lethe-Browser-private-alpha.*\.zip|Chromium Embedded Framework|(^|/)tor$' || true)"
    if [ -n "$staged_hits" ]; then
      echo "error: staged generated artifact detected:" >&2
      printf '%s\n' "$staged_hits" >&2
      exit 1
    fi
  fi
fi

# No active gh release create in workflow or prototype as executable step
if printf '%s' "$workflow_content" | grep -qiE '^[[:space:]]*gh release create'; then
  echo "error: active gh release create in CI workflow" >&2
  exit 1
fi

is_safe_release_command_line() {
  line="$1"
  cmd="$2"
  trimmed="$(printf '%s' "$line" | sed 's/^[[:space:]]*//')"
  case "$trimmed" in
    \#*) return 0 ;;
  esac
  if printf '%s' "$line" | grep -Eqi 'forbidden|prohibited|must not|does not|no GitHub release|no upload|require_pattern_absent|grep.*-Eqi|grep.*-qiF|grep.*-qF'; then
    return 0
  fi
  if printf '%s' "$line" | grep -Fq "\"$cmd\"" || printf '%s' "$line" | grep -Fq "'$cmd'"; then
    return 0
  fi
  return 1
}

scan_scripts_for_active_command() {
  cmd="$1"
  violation=""
  while IFS= read -r script_path; do
    [ -n "$script_path" ] || continue
    case "$(basename "$script_path")" in
      create-v0.1.1-path-a-github-release.sh|create-v0.1.2-path-a-github-release.sh|create-v0.1.3-path-a-github-release.sh)
        if grep -qF 'LTOR_HUMAN_APPROVED_GITHUB_RELEASE_UPLOAD=1' "$script_path" 2>/dev/null; then
          continue
        fi
        ;;
      macos-release-signing.sh|macos-public-release-pipeline.sh)
        # Plan/dry-run scaffolding; live Apple tooling gated like Path A upload.
        if grep -qF 'LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1' "$script_path" 2>/dev/null; then
          continue
        fi
        ;;
    esac
    grep -qi "$cmd" "$script_path" 2>/dev/null || continue
    line_no=0
    while IFS= read -r line || [ -n "$line" ]; do
      line_no=$((line_no + 1))
      if printf '%s' "$line" | grep -qi "$cmd"; then
        if ! is_safe_release_command_line "$line" "$cmd"; then
          rel_path="${script_path#"$ROOT/"}"
          violation="${rel_path}:${line_no}: ${line}"
          break
        fi
      fi
    done < "$script_path"
    [ -z "$violation" ] || break
  done <<EOF
$(find "$ROOT/scripts" -type f ! -name 'check-*.sh' 2>/dev/null)
$(find "$ROOT/.github/workflows" -type f 2>/dev/null)
EOF
  if [ -n "$violation" ]; then
    echo "error: active release/signing command detected ($cmd):" >&2
    echo "       $violation" >&2
    exit 1
  fi
}

for active_cmd in "gh release create" "gh release upload" "gh repo edit" "codesign" "notarytool" "productsign"; do
  scan_scripts_for_active_command "$active_cmd"
done

require_pattern_in "$prototype_content" "private-alpha-release-artifact-boundaries-check" "prototype artifact check"
require_pattern_in "$prototype_content" "open-source-public-release-readiness-final-pass-check" "prototype readiness check"

echo
echo "OK: private-alpha release artifact boundaries validated (CI-safe; gitignored outputs; no tracked artifacts)."
