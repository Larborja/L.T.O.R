#!/usr/bin/env bash
# Provenance manifest writer for Lethe Browser macOS public releases.
#
# Writes JSON (default) or text with required build identity fields.
# When LTOR_PROVENANCE_STRICT=1, exit non-zero if critical fields are missing.
#
# Critical fields: version, git_sha, timestamp_utc, arch,
#                  cef_version, cef_source_checksum, tor_version, tor_source_checksum,
#                  archive_checksum
#
# Does not require codesign, notarytool, Tor runtime, or network.

set -euo pipefail

ROOT="${LTOR_ROOT:-$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)}"
PROJECT_ROOT="${LTOR_PROJECT_ROOT:-$ROOT}"

FORMAT="json"
OUT_PATH=""

usage() {
  cat <<'EOF'
Usage: macos-provenance-manifest.sh [--format json|text] [--out PATH]

Environment overrides:
  LTOR_VERSION LTOR_GIT_SHA LTOR_ARCH
  LTOR_CEF_VERSION LTOR_CEF_CHECKSUM / LTOR_CEF_SOURCE_CHECKSUM
  LTOR_TOR_VERSION LTOR_TOR_CHECKSUM / LTOR_TOR_SOURCE_CHECKSUM
  LTOR_ARCHIVE_CHECKSUM
  LTOR_PROVENANCE_STRICT=1  — fail if critical fields empty/unknown
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --format)
      FORMAT="${2:?--format requires json|text}"
      shift 2
      ;;
    --out)
      OUT_PATH="${2:?--out requires a path}"
      shift 2
      ;;
    --help|-h)
      usage
      exit 0
      ;;
    *)
      echo "error: unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

VERSION="${LTOR_VERSION:-}"
if [[ -z "$VERSION" && -f "$PROJECT_ROOT/Cargo.toml" ]]; then
  VERSION="$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$PROJECT_ROOT/Cargo.toml" | head -n1 || true)"
fi
VERSION="${VERSION:-unknown}"

GIT_SHA="${LTOR_GIT_SHA:-}"
if [[ -z "$GIT_SHA" ]]; then
  GIT_SHA="$(git -C "$PROJECT_ROOT" rev-parse HEAD 2>/dev/null || true)"
fi
GIT_SHA="${GIT_SHA:-unknown}"

TIMESTAMP_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ 2>/dev/null || echo '')"
TIMESTAMP_UTC="${TIMESTAMP_UTC:-unavailable}"

ARCH="${LTOR_ARCH:-$(uname -m 2>/dev/null || echo unknown)}"

CEF_VERSION="${LTOR_CEF_VERSION:-unknown}"
CEF_CHECKSUM="${LTOR_CEF_SOURCE_CHECKSUM:-${LTOR_CEF_CHECKSUM:-}}"
TOR_VERSION="${LTOR_TOR_VERSION:-unknown}"
TOR_CHECKSUM="${LTOR_TOR_SOURCE_CHECKSUM:-${LTOR_TOR_CHECKSUM:-}}"
ARCHIVE_CHECKSUM="${LTOR_ARCHIVE_CHECKSUM:-}"

ltor_provenance_missing_critical() {
  local missing=()
  [[ -z "$VERSION" || "$VERSION" == "unknown" ]] && missing+=("version")
  [[ -z "$GIT_SHA" || "$GIT_SHA" == "unknown" ]] && missing+=("git_sha")
  [[ -z "$TIMESTAMP_UTC" || "$TIMESTAMP_UTC" == "unavailable" ]] && missing+=("timestamp_utc")
  [[ -z "$ARCH" || "$ARCH" == "unknown" ]] && missing+=("arch")
  [[ -z "$CEF_VERSION" || "$CEF_VERSION" == "unknown" ]] && missing+=("cef_version")
  [[ -z "$CEF_CHECKSUM" ]] && missing+=("cef_source_checksum")
  [[ -z "$TOR_VERSION" || "$TOR_VERSION" == "unknown" ]] && missing+=("tor_version")
  [[ -z "$TOR_CHECKSUM" ]] && missing+=("tor_source_checksum")
  [[ -z "$ARCHIVE_CHECKSUM" ]] && missing+=("archive_checksum")
  if [[ ${#missing[@]} -gt 0 ]]; then
    printf '%s\n' "${missing[@]}"
    return 0
  fi
  return 1
}

if [[ "${LTOR_PROVENANCE_STRICT:-0}" == "1" ]]; then
  if missing_list="$(ltor_provenance_missing_critical)"; then
    echo "error: LTOR_PROVENANCE_STRICT=1 and critical provenance fields missing:" >&2
    printf '  - %s\n' $missing_list >&2
    exit 1
  fi
fi

json_escape() {
  # Minimal escape for provenance values (no nested quotes expected from env).
  printf '%s' "$1" | sed 's/\\/\\\\/g; s/"/\\"/g'
}

render_json() {
  cat <<EOF
{
  "version": "$(json_escape "$VERSION")",
  "git_sha": "$(json_escape "$GIT_SHA")",
  "timestamp_utc": "$(json_escape "$TIMESTAMP_UTC")",
  "arch": "$(json_escape "$ARCH")",
  "cef_version": "$(json_escape "$CEF_VERSION")",
  "cef_source_checksum": "$(json_escape "$CEF_CHECKSUM")",
  "tor_version": "$(json_escape "$TOR_VERSION")",
  "tor_source_checksum": "$(json_escape "$TOR_CHECKSUM")",
  "archive_checksum": "$(json_escape "$ARCHIVE_CHECKSUM")"
}
EOF
}

render_text() {
  cat <<EOF
version=$VERSION
git_sha=$GIT_SHA
timestamp_utc=$TIMESTAMP_UTC
arch=$ARCH
cef_version=$CEF_VERSION
cef_source_checksum=$CEF_CHECKSUM
tor_version=$TOR_VERSION
tor_source_checksum=$TOR_CHECKSUM
archive_checksum=$ARCHIVE_CHECKSUM
EOF
}

body=""
case "$FORMAT" in
  json) body="$(render_json)" ;;
  text) body="$(render_text)" ;;
  *)
    echo "error: unsupported format: $FORMAT (use json|text)" >&2
    exit 1
    ;;
esac

if [[ -n "$OUT_PATH" ]]; then
  mkdir -p "$(dirname -- "$OUT_PATH")"
  printf '%s\n' "$body" >"$OUT_PATH"
  echo "Wrote provenance manifest: $OUT_PATH" >&2
fi

printf '%s\n' "$body"
