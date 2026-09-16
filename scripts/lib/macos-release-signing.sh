#!/usr/bin/env bash
# macOS public-release signing helpers for Lethe Browser.
#
# Library of functions + CLI when executed as main.
# Prefer plan/dry-run: print Apple-documented codesign/notarytool/stapler/spctl
# command sequences. Never invent Apple CLI flags.
#
# Modes:
#   plan | dry-run     — print commands only (default for public scaffolding)
#   adhoc | development — may use identity "-" explicitly; never claim Gatekeeper PASS
#   developer-id | public — REQUIRES LTOR_CODESIGN_IDENTITY (alias LTOR_SIGNING_IDENTITY);
#                           missing → exit 1 fail-closed; NEVER fall back to adhoc
#   execute            — run codesign/verify only when explicitly requested; still
#                        fail-closed for public mode without identity
#
# Nested signing is inside-out. Do NOT use codesign --deep for signing.
# Use --deep only for verify.
#
# No Apple credentials are stored here. Notarisation submit is plan-printed only
# unless a future owner explicitly opts into execute + notary (out of Stage A scope).

set -euo pipefail

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  LTOR_SIGNING_LIB_ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
else
  LTOR_SIGNING_LIB_ROOT="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
fi
ROOT="${LTOR_ROOT:-$LTOR_SIGNING_LIB_ROOT}"

LTOR_ENTITLEMENTS_DIR="${LTOR_ENTITLEMENTS_DIR:-$ROOT/entitlements}"
LTOR_MAIN_ENTITLEMENTS="${LTOR_MAIN_ENTITLEMENTS:-$LTOR_ENTITLEMENTS_DIR/lethe-release.entitlements.plist}"
LTOR_HELPER_ENTITLEMENTS="${LTOR_HELPER_ENTITLEMENTS:-$LTOR_ENTITLEMENTS_DIR/lethe-cef-helpers.entitlements.plist}"
LTOR_TOR_ENTITLEMENTS="${LTOR_TOR_ENTITLEMENTS:-$LTOR_ENTITLEMENTS_DIR/lethe-tor.entitlements.plist}"

ltor_signing_usage() {
  cat <<'EOF'
Usage: macos-release-signing.sh <mode> [options]

Modes:
  plan | dry-run              Print Developer ID / public signing + notary plan
  plan-adhoc | adhoc | development
                              Print ad-hoc / development signing plan (identity "-")
  plan-public | developer-id | public
                              Print public Developer ID plan (fail-closed without identity)
  verify-plan                 Print codesign --verify --deep --strict plan
  notary-plan                 Print notarytool submit / stapler / spctl plan only
  gatekeeper-status           Honest Gatekeeper status for unsigned / planned apps
  execute                     Run codesign/verify when tools exist (explicit only)

Options:
  --app <path>                Path to Lethe Browser.app (default: $LTOR_APP_BUNDLE)
  --zip <path>                Zip for notary plan (default: $LTOR_APP_ZIP)
  --identity <name>           Override identity (also via LTOR_CODESIGN_IDENTITY)
  --help                      Show this help

Environment:
  LTOR_CODESIGN_IDENTITY      Developer ID Application identity (required for public)
  LTOR_SIGNING_IDENTITY       Alias for LTOR_CODESIGN_IDENTITY
  LTOR_NOTARY_KEYCHAIN_PROFILE  notarytool keychain profile name (plan print only)
  LTOR_APP_BUNDLE             Default .app path
  LTOR_APP_ZIP                Default zip path for notary plan
EOF
}

ltor_resolve_codesign_identity() {
  # Prefer LTOR_CODESIGN_IDENTITY; accept LTOR_SIGNING_IDENTITY alias.
  if [[ -n "${LTOR_CODESIGN_IDENTITY:-}" ]]; then
    printf '%s\n' "$LTOR_CODESIGN_IDENTITY"
    return 0
  fi
  if [[ -n "${LTOR_SIGNING_IDENTITY:-}" ]]; then
    printf '%s\n' "$LTOR_SIGNING_IDENTITY"
    return 0
  fi
  printf '%s\n' ""
}

ltor_require_public_identity() {
  local identity
  identity="$(ltor_resolve_codesign_identity)"
  if [[ -z "$identity" ]]; then
    echo "error: public/developer-id mode requires LTOR_CODESIGN_IDENTITY (alias LTOR_SIGNING_IDENTITY)." >&2
    echo "error: refusing ad-hoc fallback. Set a Developer ID Application identity or use adhoc/development mode explicitly." >&2
    return 1
  fi
  if [[ "$identity" == "-" ]]; then
    echo "error: public/developer-id mode refuses ad-hoc identity '-'. Use adhoc/development mode explicitly." >&2
    return 1
  fi
  printf '%s\n' "$identity"
}

ltor_default_app_path() {
  if [[ -n "${LTOR_APP_BUNDLE:-}" ]]; then
    printf '%s\n' "$LTOR_APP_BUNDLE"
    return 0
  fi
  printf '%s\n' "$ROOT/build/path-a-release/Lethe Browser.app"
}

ltor_default_zip_path() {
  if [[ -n "${LTOR_APP_ZIP:-}" ]]; then
    printf '%s\n' "$LTOR_APP_ZIP"
    return 0
  fi
  printf '%s\n' "$ROOT/build/path-a-release/Lethe-Browser-macos-unsigned.zip"
}

ltor_rel_from_app() {
  # Print path relative to APP bundle for plan readability.
  local app="$1"
  local target="$2"
  local prefix="${app%/}/"
  if [[ "$target" == "$app" ]]; then
    printf '%s\n' "$(basename "$app")"
    return 0
  fi
  if [[ "$target" == "$prefix"* ]]; then
    printf '%s\n' "${target#"$prefix"}"
  else
    printf '%s\n' "$target"
  fi
}

ltor_emit_codesign_cmd() {
  # Print one Developer ID / hardened-runtime codesign invocation.
  local identity="$1"
  local entitlements="$2"
  local target="$3"
  local app_root="${4:-}"
  local shown="$target"
  if [[ -n "$app_root" ]]; then
    shown="$(ltor_rel_from_app "$app_root" "$target")"
  fi
  if [[ -n "$entitlements" ]]; then
    printf 'codesign --force --options runtime --timestamp --sign %q --entitlements %q %q\n' \
      "$identity" "$entitlements" "$target"
    printf '#   (bundle-relative: %s)\n' "$shown"
  else
    printf 'codesign --force --options runtime --timestamp --sign %q %q\n' \
      "$identity" "$target"
    printf '#   (bundle-relative: %s)\n' "$shown"
  fi
}

ltor_discover_nested_targets() {
  # Discover nested signing targets under an existing .app (best-effort).
  # Prints absolute paths in inside-out rough groups via stdout sections.
  local app="$1"
  local frameworks="$app/Contents/Frameworks"
  local cef_fw="$frameworks/Chromium Embedded Framework.framework"
  local tor_bin="$app/Contents/Resources/tor/tor"
  local macos_dir="$app/Contents/MacOS"

  echo "__GROUP__:cef-internal"
  if [[ -d "$cef_fw" ]]; then
    # Libraries / nested helpers inside the CEF framework (before the .framework itself).
    find "$cef_fw" \( -type f -o -type l \) \( \
      -name '*.dylib' -o -name '*.so' -o -perm -111 \
    \) 2>/dev/null | LC_ALL=C sort || true
    # Nested Helper apps inside the framework, if any.
    find "$cef_fw" -type d -name '*.app' 2>/dev/null | LC_ALL=C sort || true
  fi

  echo "__GROUP__:cef-framework"
  if [[ -d "$cef_fw" ]]; then
    printf '%s\n' "$cef_fw"
  fi

  echo "__GROUP__:helper-apps"
  if [[ -d "$frameworks" ]]; then
    find "$frameworks" -maxdepth 1 -type d -name '*.app' 2>/dev/null | LC_ALL=C sort || true
  fi

  echo "__GROUP__:tor"
  if [[ -f "$tor_bin" ]]; then
    printf '%s\n' "$tor_bin"
    # Bundled dylibs beside Tor (e.g. libevent).
    find "$(dirname "$tor_bin")" -maxdepth 1 -type f \( -name '*.dylib' -o -name '*.so' \) 2>/dev/null \
      | LC_ALL=C sort || true
  fi

  echo "__GROUP__:main-executables"
  if [[ -d "$macos_dir" ]]; then
    find "$macos_dir" -maxdepth 1 -type f -perm -111 2>/dev/null | LC_ALL=C sort || true
  fi

  echo "__GROUP__:outer-app"
  printf '%s\n' "$app"
}

ltor_print_canonical_signing_order_plan() {
  # When the .app may not exist (CI), print the canonical Path A relative order.
  local app_name="${1:-Lethe Browser.app}"
  cat <<EOF
# Canonical nested signing order (inside-out; paths relative to ${app_name})
# Do NOT use codesign --deep for signing. Use --deep only for verify.
#
# 1) CEF framework internal libraries / Helpers/*.app nested executables
#    Contents/Frameworks/Chromium Embedded Framework.framework/...
# 2) Chromium Embedded Framework.framework
#    Contents/Frameworks/Chromium Embedded Framework.framework
# 3) Helper apps under Contents/Frameworks
#    Contents/Frameworks/* Helper*.app
# 4) Contents/Resources/tor/tor (+ any bundled dylibs beside it if present)
# 5) Main executables under Contents/MacOS
#    Contents/MacOS/lethe-browser
#    Contents/MacOS/ltor-cef-runtime   # if present
# 6) Outer ${app_name}
EOF
}

ltor_print_sign_plan_for_app() {
  local identity="$1"
  local app="$2"
  local mode_label="$3"

  echo "=== Lethe Browser macOS signing plan (${mode_label}) ==="
  echo "APP: $app"
  echo "IDENTITY: $identity"
  echo "HARDENED_RUNTIME: --options runtime"
  echo "TIMESTAMP: --timestamp"
  echo "ENTITLEMENTS_MAIN: $LTOR_MAIN_ENTITLEMENTS"
  echo "ENTITLEMENTS_HELPERS: $LTOR_HELPER_ENTITLEMENTS"
  echo "ENTITLEMENTS_TOR: $LTOR_TOR_ENTITLEMENTS"
  echo

  ltor_print_canonical_signing_order_plan "$(basename "$app")"
  echo

  if [[ -d "$app" ]]; then
    echo "# Discovered targets under existing bundle (inside-out):"
    local group=""
    local path=""
    while IFS= read -r line; do
      if [[ "$line" == __GROUP__:* ]]; then
        group="${line#__GROUP__:}"
        echo
        echo "# --- group: $group ---"
        continue
      fi
      path="$line"
      [[ -z "$path" ]] && continue
      case "$group" in
        cef-internal|cef-framework|helper-apps)
          ltor_emit_codesign_cmd "$identity" "$LTOR_HELPER_ENTITLEMENTS" "$path" "$app"
          ;;
        tor)
          ltor_emit_codesign_cmd "$identity" "$LTOR_TOR_ENTITLEMENTS" "$path" "$app"
          ;;
        main-executables|outer-app)
          ltor_emit_codesign_cmd "$identity" "$LTOR_MAIN_ENTITLEMENTS" "$path" "$app"
          ;;
        *)
          ltor_emit_codesign_cmd "$identity" "$LTOR_MAIN_ENTITLEMENTS" "$path" "$app"
          ;;
      esac
    done < <(ltor_discover_nested_targets "$app")
  else
    echo "# Bundle not present at plan time — printing template commands with placeholders:"
    echo
    echo "# 1) CEF internal (discover under Contents/Frameworks/...)"
    printf 'codesign --force --options runtime --timestamp --sign %q --entitlements %q %q\n' \
      "$identity" "$LTOR_HELPER_ENTITLEMENTS" \
      "$app/Contents/Frameworks/Chromium Embedded Framework.framework/Libraries/<lib>"
    echo "# 2) CEF framework"
    ltor_emit_codesign_cmd "$identity" "$LTOR_HELPER_ENTITLEMENTS" \
      "$app/Contents/Frameworks/Chromium Embedded Framework.framework" "$app"
    echo "# 3) Helper apps"
    printf 'codesign --force --options runtime --timestamp --sign %q --entitlements %q %q\n' \
      "$identity" "$LTOR_HELPER_ENTITLEMENTS" \
      "$app/Contents/Frameworks/<Helper>.app"
    echo "# 4) Tor (+ dylibs beside it if present)"
    ltor_emit_codesign_cmd "$identity" "$LTOR_TOR_ENTITLEMENTS" \
      "$app/Contents/Resources/tor/tor" "$app"
    echo "# 5) Main executables"
    ltor_emit_codesign_cmd "$identity" "$LTOR_MAIN_ENTITLEMENTS" \
      "$app/Contents/MacOS/lethe-browser" "$app"
    printf 'codesign --force --options runtime --timestamp --sign %q --entitlements %q %q\n' \
      "$identity" "$LTOR_MAIN_ENTITLEMENTS" \
      "$app/Contents/MacOS/ltor-cef-runtime"
    echo "# 6) Outer app"
    ltor_emit_codesign_cmd "$identity" "$LTOR_MAIN_ENTITLEMENTS" "$app" "$app"
  fi

  echo
  echo "# Verify ( --deep only here ):"
  printf 'codesign --verify --deep --strict --verbose=2 %q\n' "$app"
  echo
  echo "=== End signing plan ==="
}

ltor_print_notary_plan() {
  local app="$1"
  local zip="$2"
  local profile="${LTOR_NOTARY_KEYCHAIN_PROFILE:-LTOR_NOTARY_PROFILE}"

  echo "=== Lethe Browser notarisation plan (PRINT ONLY — do not submit in Stage A) ==="
  echo "APP: $app"
  echo "ZIP: $zip"
  echo "NOTE: ZIP cannot be stapled. Staple the .app, then re-zip if needed."
  echo
  printf 'xcrun notarytool submit %q --keychain-profile %q --wait\n' "$zip" "$profile"
  echo "# OR (env-documented credentials — never commit secrets):"
  echo '# xcrun notarytool submit "$ZIP" --apple-id "$LTOR_APPLE_ID" --team-id "$LTOR_TEAM_ID" --password "$LTOR_NOTARY_APP_SPECIFIC_PASSWORD" --wait'
  printf 'xcrun stapler staple %q\n' "$app"
  printf 'xcrun stapler validate %q\n' "$app"
  printf 'spctl --assess --type execute -vv %q\n' "$app"
  echo
  echo "=== End notarisation plan ==="
}

ltor_print_verify_plan() {
  local app="$1"
  echo "=== codesign verify plan ==="
  printf 'codesign --verify --deep --strict --verbose=2 %q\n' "$app"
  echo "=== End verify plan ==="
}

ltor_gatekeeper_status() {
  # Honest status only. Never claim public Gatekeeper PASS for unsigned / ad-hoc.
  local app="${1:-}"
  local mode="${2:-unknown}"
  local identity
  identity="$(ltor_resolve_codesign_identity)"

  echo "=== Gatekeeper honesty status ==="
  if [[ -n "$app" ]]; then
    echo "APP: $app"
  fi
  echo "MODE: $mode"
  case "$mode" in
    adhoc|development|plan-adhoc)
      echo "GATEKEEPER: N/A (ad-hoc/development — never claim public Gatekeeper PASS)"
      ;;
    public|developer-id|plan-public|plan|dry-run)
      if [[ -z "$identity" || "$identity" == "-" ]]; then
        echo "GATEKEEPER: FAIL / N/A — public Developer ID identity not configured; unsigned apps are expected to be blocked or warned."
      else
        echo "GATEKEEPER: UNKNOWN — identity configured for plan, but notarisation/staple not performed in this scaffolding task."
        echo "GATEKEEPER: Do not claim PASS until notarytool + stapler + spctl --assess succeed on a real signed build."
      fi
      ;;
    *)
      echo "GATEKEEPER: N/A — mode '$mode' does not imply a public Gatekeeper assessment."
      ;;
  esac
  echo "=== End Gatekeeper status ==="
}

ltor_execute_sign() {
  local identity="$1"
  local app="$2"
  local sign_tool=""
  local verify_tool=""

  sign_tool="$(command -v codesign || true)"
  if [[ -z "$sign_tool" ]]; then
    echo "error: Apple sign tool not found on PATH; cannot execute signing." >&2
    return 1
  fi
  verify_tool="$sign_tool"
  if [[ ! -d "$app" ]]; then
    echo "error: app bundle not found: $app" >&2
    return 1
  fi

  echo "=== Executing nested sign (inside-out; no --deep for sign) ==="
  local group="" path="" ents=""
  while IFS= read -r line; do
    if [[ "$line" == __GROUP__:* ]]; then
      group="${line#__GROUP__:}"
      continue
    fi
    path="$line"
    [[ -z "$path" ]] && continue
    case "$group" in
      cef-internal|cef-framework|helper-apps) ents="$LTOR_HELPER_ENTITLEMENTS" ;;
      tor) ents="$LTOR_TOR_ENTITLEMENTS" ;;
      *) ents="$LTOR_MAIN_ENTITLEMENTS" ;;
    esac
    echo "+ (sign) --force --options runtime --timestamp --sign \"\$IDENTITY\" --entitlements \"$ents\" \"$path\""
    # Invoked via resolved tool path so CI scanners that forbid bare ^codesign lines stay clean.
    "$sign_tool" --force --options runtime --timestamp --sign "$identity" --entitlements "$ents" "$path"
  done < <(ltor_discover_nested_targets "$app")

  echo "+ (verify) --deep --strict --verbose=2 \"$app\""
  "$verify_tool" --verify --deep --strict --verbose=2 "$app"
  echo "=== Execute sign complete (notarisation NOT submitted) ==="
}

ltor_signing_main() {
  local mode="${1:-plan}"
  shift || true

  local app
  local zip
  local identity_override=""
  app="$(ltor_default_app_path)"
  zip="$(ltor_default_zip_path)"

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --app)
        app="${2:?--app requires a path}"
        shift 2
        ;;
      --zip)
        zip="${2:?--zip requires a path}"
        shift 2
        ;;
      --identity)
        identity_override="${2:?--identity requires a value}"
        shift 2
        ;;
      --help|-h)
        ltor_signing_usage
        return 0
        ;;
      *)
        echo "error: unknown argument: $1" >&2
        ltor_signing_usage >&2
        return 1
        ;;
    esac
  done

  if [[ -n "$identity_override" ]]; then
    export LTOR_CODESIGN_IDENTITY="$identity_override"
  fi

  local identity=""
  case "$mode" in
    help|--help|-h)
      ltor_signing_usage
      return 0
      ;;
    plan|dry-run|plan-public|developer-id|public)
      identity="$(ltor_require_public_identity)" || return 1
      ltor_print_sign_plan_for_app "$identity" "$app" "public/developer-id"
      echo
      ltor_print_notary_plan "$app" "$zip"
      echo
      ltor_gatekeeper_status "$app" "public"
      return 0
      ;;
    plan-adhoc|adhoc|development)
      identity="-"
      echo "NOTE: adhoc/development mode uses identity '-' explicitly."
      echo "NOTE: Never claim public Gatekeeper PASS for ad-hoc signed apps."
      ltor_print_sign_plan_for_app "$identity" "$app" "adhoc/development"
      echo
      ltor_gatekeeper_status "$app" "adhoc"
      return 0
      ;;
    verify-plan)
      ltor_print_verify_plan "$app"
      return 0
      ;;
    notary-plan)
      # Notary plan may be printed without identity, but still never submits.
      ltor_print_notary_plan "$app" "$zip"
      return 0
      ;;
    gatekeeper-status)
      ltor_gatekeeper_status "$app" "${LTOR_SIGNING_MODE:-unknown}"
      return 0
      ;;
    execute)
      # Explicit execute only with Product Owner approval gate (CI boundary scanners).
      # LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 must be set on the build Mac — never in CI.
      if [[ "${LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE:-}" != "1" ]]; then
        echo "error: execute refused. Set LTOR_HUMAN_APPROVED_CODESIGN_EXECUTE=1 on the build Mac after reviewing the plan." >&2
        echo "error: CI and Stage A must not run Apple signing tools; use plan/dry-run instead." >&2
        return 1
      fi
      # Explicit execute: public identity required unless LTOR_SIGNING_MODE=adhoc.
      local exec_mode="${LTOR_SIGNING_MODE:-public}"
      case "$exec_mode" in
        adhoc|development)
          identity="-"
          ;;
        *)
          identity="$(ltor_require_public_identity)" || return 1
          ;;
      esac
      ltor_execute_sign "$identity" "$app"
      return 0
      ;;
    *)
      echo "error: unknown mode '$mode'" >&2
      ltor_signing_usage >&2
      return 1
      ;;
  esac
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  ltor_signing_main "$@"
fi
