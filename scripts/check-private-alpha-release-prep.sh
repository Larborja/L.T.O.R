#!/bin/sh
# CI-safe validator for private alpha release prep docs and templates.
# No macOS, Xcode, CEF, Tor, network, GitHub API, gh, signing, tags, or uploads.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-release-prep.md"
NOTES="$ROOT/docs/templates/private-alpha-release-notes.md"
CHECKLIST="$ROOT/docs/templates/private-alpha-artifact-checklist.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates private alpha release prep documents and templates:
  - required headings, template fields, command references
  - private/unsigned boundaries and safe wording
  - no unsafe standalone overclaiming

CI-safe: no network, GitHub API, gh, tags, uploads, or signing required.
See docs/private-alpha-release-prep.md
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

require_heading() {
  content="$1"
  heading="$2"
  doc_label="$3"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: $doc_label missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern_in() {
  content="$1"
  pattern="$2"
  label="$3"
  doc_label="$4"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: $doc_label missing required content: $label" >&2
    exit 1
  fi
}

require_field_in() {
  content="$1"
  field="$2"
  label="$3"
  if ! printf '%s' "$content" | grep -q "$field"; then
    echo "error: template missing field: $label" >&2
    exit 1
  fi
}

require_file "$DOC" "private alpha release prep doc"
require_file "$NOTES" "release notes template"
require_file "$CHECKLIST" "artifact checklist template"

doc_content="$(cat "$DOC")"
notes_content="$(cat "$NOTES")"
checklist_content="$(cat "$CHECKLIST")"
all_content="$doc_content
$notes_content
$checklist_content"

echo "==> L.T.O.R private alpha release prep check"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private Alpha Release Prep" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Purpose" "private-alpha-release-prep.md"
require_heading "$doc_content" "## What This Release Prep Is and Is Not" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Private Repository Assumption" "private-alpha-release-prep.md"
require_heading "$doc_content" "## CI-Safe Checks" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Manual Release Preparation Sequence (v0.1.1)" "v0.1.1 manual sequence"
require_heading "$doc_content" "## Release Artifact Expectations" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Required Validation Before Upload" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Private GitHub Release Checklist" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Release Notes Requirements" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Artifact Naming Convention" "private-alpha-release-prep.md"
require_heading "$doc_content" "## macOS Unsigned App Warning" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Tester Instructions" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Security and Privacy Claim Boundaries" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Known Limitations" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Failure Handling" "private-alpha-release-prep.md"
require_heading "$doc_content" "## Recommended Next Phase" "private-alpha-release-prep.md"

# Release prep messaging
require_pattern_in "$doc_content" "private alpha" "private alpha statement" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "private repository" "private repo" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "make the project public" "not public open-source" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "create a public release" "not public release" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "upload artifacts automatically" "no auto upload" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "create tags automatically" "no auto tags" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "call GitHub" "no GitHub API" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "not signed" "not signed" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "not notarized" "not notarized" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "not App Store ready" "not App Store ready" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "not production ready" "not production ready" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "does not guarantee anonymity" "no anonymity guarantee" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "does not prove leak-free behavior" "no leak-free proof" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "does not prove fingerprint-proofing" "no fingerprint proof" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "does not provide secure deletion" "no secure deletion" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "private testing only" "private testing only" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "right-click" "macOS open warning" "private-alpha-release-prep.md"

# Private repo assumptions
require_pattern_in "$doc_content" "repository is currently" "repo private" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "Do not include secrets/tokens" "no secrets in notes" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "Do not upload CEF SDK or Tor binaries" "no CEF Tor upload" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "not a separate security boundary" "private access not security boundary" "private-alpha-release-prep.md"

# Artifacts
require_pattern_in "$doc_content" "LTOR-macOS-private-alpha-unsigned.zip" "artifact zip name" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "LTOR-macOS-private-alpha-unsigned.dmg" "optional dmg name" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "sha256" "checksum reference" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "build-local-macos-alpha-package.sh" "local package builder" "private-alpha-release-prep.md"

# Validation commands
for cmd in \
  "ltor-prototype.sh check" \
  "check-local-macos-alpha-package.sh" \
  "check-local-alpha-runtime-validation.sh" \
  "run-local-alpha-runtime-validation.sh" \
  "build-local-macos-alpha-package.sh --zip" \
  "cargo fmt --all --check" \
  "cargo test --workspace"
do
  if ! printf '%s' "$doc_content" | grep -q "$cmd"; then
    echo "error: private alpha release prep missing command reference: $cmd" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "not-run" "not-run clarification" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "check-private-alpha-release-prep.sh" "checker script" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "private-alpha-release-check" "launcher check" "private-alpha-release-prep.md"

# Doc references
for ref in \
  "local-macos-alpha-package.md" \
  "local-alpha-runtime-validation.md" \
  "prototype-release-prep.md" \
  "private-alpha-release-notes.md" \
  "private-alpha-artifact-checklist.md"
do
  if ! printf '%s' "$all_content" | grep -q "$ref"; then
    echo "error: missing doc/template reference: $ref" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "v0.1.1-private-alpha" "v0.1.1 release name" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "L.T.O.R v0.1.1 Private Alpha" "v0.1.1 release title" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "build-standalone-cef" "standalone CEF build step" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "LTOR_INCLUDE_LOCAL_CEF_BUNDLE=1" "bundled CEF artifact step" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "Do not commit" "do not commit generated outputs" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "pre-release manually" "manual pre-release upload" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "generated outputs remain gitignored" "gitignored outputs" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "feature/linux-alpha-package-scaffold" "linux next phase" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "feature/windows-alpha-package-scaffold" "windows next phase" "private-alpha-release-prep.md"

# Release notes template fields
for field in \
  "private alpha" \
  "trusted testers only" \
  "Artifact list" \
  "Validation summary" \
  "Installation and opening" \
  "Known limitations" \
  "Tester feedback" \
  "Claim boundary reminder" \
  "No-overclaim warning"
do
  require_field_in "$notes_content" "$field" "$field (release notes)"
done

require_pattern_in "$notes_content" "v0.1.1-private-alpha" "v0.1.1 release name" "private-alpha-release-notes.md"
require_pattern_in "$notes_content" "L.T.O.R v0.1.1 Private Alpha" "v0.1.1 release title" "private-alpha-release-notes.md"
require_pattern_in "$notes_content" "keychain_integration_used_by_ltor" "keychain integration false" "private-alpha-release-notes.md"
require_pattern_in "$notes_content" "Tor not launched" "Tor not launched" "private-alpha-release-notes.md"
require_pattern_in "$notes_content" "external browsing" "external browsing boundary" "private-alpha-release-notes.md"
for phrase in \
  "experimental prototype" \
  "local unsigned macOS test artifact" \
  "manual validation required" \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "not signed" \
  "not notarized"
do
  if ! printf '%s' "$notes_content" | grep -qi "$phrase"; then
    echo "error: release notes template missing safe phrase: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$checklist_content" "v0.1.1-private-alpha" "v0.1.1 release name" "private-alpha-artifact-checklist.md"
require_pattern_in "$checklist_content" "Checksum verified" "checksum verified field" "private-alpha-artifact-checklist.md"
require_pattern_in "$checklist_content" "generated outputs" "generated outputs ignored" "private-alpha-artifact-checklist.md"
for field in \
  "Release date" \
  "Release tag/name placeholder" \
  "Git commit" \
  "Repo visibility checked" \
  "Artifact path" \
  "Artifact filename" \
  "Artifact size" \
  "Checksum if generated" \
  "Generated by command" \
  "Validation commands run" \
  "CEF detected/not detected" \
  "Tor detected/not detected" \
  "Local runtime validation result" \
  "Local package result" \
  "Secrets/tokens check" \
  "CEF/Tor vendoring check" \
  "Signing/notarization status" \
  "Known limitations" \
  "Approval to upload to private release"
do
  require_field_in "$checklist_content" "$field" "$field (checklist)"
done

# Claim boundaries across all docs
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "private alpha"
do
  if ! printf '%s' "$all_content" | grep -qi "$phrase"; then
    echo "error: docs missing claim boundary: $phrase" >&2
    exit 1
  fi
done

require_pattern_in "$doc_content" "best-effort cleanup" "best-effort cleanup" "private-alpha-release-prep.md"
require_pattern_in "$doc_content" "manual validation required" "manual validation" "private-alpha-release-prep.md"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|does not make|does not create|does not upload|does not call|do not use|do not claim|do not describe|do not upload|not claim|not provide|not production|no production|no signed|no notarized|no public|not signed|not notarized|not App Store|not intended|not audited|not formally|must not|forbidden|prohibited|rejected|do not|out of scope|limitations|experimental|manual validation|private alpha|private testing|local unsigned|local test|what this release prep is not|is not|no-overclaim|no anonymity|no leak-free|no fingerprint|no secure deletion|not bundled|not a public'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'no-overclaim|do not describe|^-[[:space:]]|must not|Is not|Do not'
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

echo "OK: private alpha release prep validated."
echo "  document and templates: present"
echo "  headings and references: present"
echo "  template fields and safe wording: present"
echo "  private/unsigned boundaries: present"
echo "  unsafe standalone claims: none detected"
