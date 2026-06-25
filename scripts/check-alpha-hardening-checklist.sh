#!/bin/sh
# CI-safe validator for docs/alpha-hardening-checklist.md.
# No CEF SDK, Tor, macOS, Xcode, network, signing, or notarization required.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/alpha-hardening-checklist.md"

usage() {
  cat <<EOF
Usage: $0 [--help]

Validates the alpha hardening checklist document:
  - required file and section headings
  - roadmap branches, doc references, script references
  - runtime scaffold and manual validation coverage
  - next-phase guidance and claim boundaries
  - no unsafe standalone overclaiming

CI-safe: no CEF, Tor, network, or signing required.
See docs/alpha-hardening-checklist.md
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

if [ ! -f "$DOC" ]; then
  echo "error: missing alpha hardening checklist: $DOC" >&2
  exit 1
fi

content="$(cat "$DOC")"

require_heading() {
  heading="$1"
  if ! printf '%s' "$content" | grep -q "^$heading$"; then
    echo "error: alpha hardening checklist missing required heading: $heading" >&2
    exit 1
  fi
}

require_pattern() {
  pattern="$1"
  label="$2"
  if ! printf '%s' "$content" | grep -qi "$pattern"; then
    echo "error: alpha hardening checklist missing required content: $label" >&2
    exit 1
  fi
}

echo "==> L.T.O.R alpha hardening checklist check"
echo "Document: $DOC"
echo

require_heading "# L.T.O.R Alpha Hardening Checklist"
require_heading "## Purpose"
require_heading "## Roadmap Completion Status"
require_heading "## Existing Runtime Scaffolds"
require_heading "## Documentation and Governance Coverage"
require_heading "## CI-Safe Validation Checklist"
require_heading "## Manual Runtime Validation Checklist"
require_heading "## Packaging Readiness Checklist"
require_heading "## Security and Privacy Claim Boundaries"
require_heading "## Known Limitations"
require_heading "## Exit Criteria for This Roadmap Phase"
require_heading "## Recommended Next Phase"
require_heading "## Future Hardening Work"

# Roadmap completion messaging
require_pattern "final listed milestone" "final roadmap milestone"
require_pattern "docs/scaffold roadmap is complete" "roadmap completion statement"
require_pattern "does not mean the browser is production ready" "not production ready clarification"
require_pattern "does not prove anonymity" "no anonymity proof"
require_pattern "does not prove leak-free behavior" "no leak-free proof"
require_pattern "does not prove fingerprint-proofing" "no fingerprint-proof proof"
require_pattern "does not provide secure deletion" "no secure deletion claim"
require_pattern "local runtime validation" "local runtime validation next phase"

# Completed branches
for branch in \
  feature/runtime-leak-validation-manual \
  feature/security-threat-model-alpha \
  feature/prototype-release-prep \
  feature/macos-packaging-scaffold \
  feature/open-source-governance-docs \
  feature/alpha-hardening-checklist
do
  if ! printf '%s' "$content" | grep -q "$branch"; then
    echo "error: alpha hardening checklist missing completed branch: $branch" >&2
    exit 1
  fi
done

# Documentation references
for ref in \
  README.md \
  runtime-integration.md \
  runtime-leak-validation.md \
  security-threat-model-alpha.md \
  prototype-release-prep.md \
  macos-packaging-scaffold.md \
  open-source-governance.md \
  CONTRIBUTING.md \
  CODE_OF_CONDUCT.md \
  SECURITY.md
do
  if ! printf '%s' "$content" | grep -q "$ref"; then
    echo "error: alpha hardening checklist missing doc reference: $ref" >&2
    exit 1
  fi
done

# CI-safe script references
for ref in \
  "cargo fmt --all --check" \
  "cargo test --workspace" \
  "ltor-prototype.sh check" \
  check-security-threat-model.sh \
  check-prototype-release-prep.sh \
  check-macos-packaging-scaffold.sh \
  check-open-source-governance.sh \
  run-runtime-leak-validation.sh \
  check-alpha-hardening-checklist.sh
do
  if ! printf '%s' "$content" | grep -q "$ref"; then
    echo "error: alpha hardening checklist missing script reference: $ref" >&2
    exit 1
  fi
done

# Runtime scaffold terms
for term in \
  "runtime integration" \
  "CEF start-page" \
  "start page" \
  "Tor readiness" \
  "proxy settings" \
  "navigation gate" \
  "download gate" \
  "permission gate" \
  "protocol gate" \
  "storage isolation" \
  "fingerprint runtime preferences" \
  "FingerprintRuntimePreferences" \
  "New Identity" \
  "runtime leak validation"
do
  if ! printf '%s' "$content" | grep -qi "$term"; then
    echo "error: alpha hardening checklist missing runtime scaffold term: $term" >&2
    exit 1
  fi
done

# Manual runtime validation terms
for term in \
  "Install/configure local CEF SDK" \
  "Install/configure local Tor" \
  "CEF window/start page" \
  "Tor readiness/proxy" \
  "manual leak validation" \
  "DNS/host resolver" \
  "clearnet fallback" \
  "WebRTC" \
  "navigation/download/permission/protocol" \
  "storage/cookie cleanup" \
  "New Identity cleanup" \
  "record limitations"
do
  if ! printf '%s' "$content" | grep -qi "$term"; then
    echo "error: alpha hardening checklist missing manual validation term: $term" >&2
    exit 1
  fi
done

require_pattern "not normal CI" "manual tasks not CI"

# Packaging readiness
for term in \
  "macOS packaging scaffold" \
  "gitignored" \
  "No generated build artifacts" \
  "No signed app" \
  "No notarized app" \
  "No DMG release" \
  "No Windows installer" \
  "No Linux package" \
  "App Store-ready" \
  "after runtime validation"
do
  if ! printf '%s' "$content" | grep -qi "$term"; then
    echo "error: alpha hardening checklist missing packaging term: $term" >&2
    exit 1
  fi
done

# Next phase
require_pattern "feature/local-alpha-runtime-validation" "next phase branch"
require_pattern "feature/local-macos-alpha-package" "packaging after validation branch"
require_pattern "unsigned macOS build" "unsigned local package sequence"
require_pattern "private/test GitHub release" "optional test release"

# Claim boundaries
for phrase in \
  "does not guarantee anonymity" \
  "does not claim leak-free behavior" \
  "does not claim fingerprint-proofing" \
  "does not provide secure deletion" \
  "does not claim to be untraceable" \
  "not production ready" \
  "not intended for high-risk browsing" \
  "not audited" \
  "not formally verified" \
  "signed or notarized release artifacts"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: alpha hardening checklist missing claim boundary: $phrase" >&2
    exit 1
  fi
done

# Known limitations
for phrase in \
  "CEF enforcement remains scaffolded" \
  "Tor runtime is not bundled" \
  "CEF SDK is not bundled" \
  "live network leak tests" \
  "manual runtime validation is required" \
  "best-effort cleanup" \
  "reduce fingerprinting surface" \
  "global passive adversaries" \
  "high-risk browsing" \
  "scaffolded, not a release package"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: alpha hardening checklist missing limitation: $phrase" >&2
    exit 1
  fi
done

# Exit criteria
for phrase in \
  "wired into \`./scripts/ltor-prototype.sh check\`" \
  "no vendored CEF" \
  "no vendored Tor" \
  "local alpha runtime validation"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: alpha hardening checklist missing exit criterion: $phrase" >&2
    exit 1
  fi
done

# Approved safe wording
for phrase in \
  "experimental prototype" \
  "Tor-first privacy browser prototype" \
  "reduces traceability" \
  "reduces accidental clearnet exposure" \
  "reduces fingerprinting surface" \
  "manual validation required" \
  "CI-safe" \
  "responsible disclosure"
do
  if ! printf '%s' "$content" | grep -qi "$phrase"; then
    echo "error: alpha hardening checklist missing approved phrase: $phrase" >&2
    exit 1
  fi
done

require_pattern "Rejected standalone claims" "rejected claims section"

is_negated_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'does not guarantee|does not claim|does not provide|does not prove|do not use|do not claim|do not perform|not claim|not provide|not production|no production|no signed|no notarized|no DMG|no Linux|no Windows|not signed|not notarized|not App Store|not intended|not audited|not formally|must not|forbidden|prohibited|rejected standalone|rejected examples|do not use these|example boundary|listing as rejected|out of scope|limitations|experimental|manual validation|responsible disclosure|best-effort|scaffold|placeholder|governance|not in scope'
}

is_prohibited_list_context() {
  line="$1"
  normalized="$(printf '%s' "$line" | tr -d '*`[]')"
  printf '%s' "$normalized" | grep -Eqi \
    'rejected standalone|do not use these|^-[[:space:]]|prohibited standalone|must not'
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
$content
EOF

if [ "$unsafe_found" -ne 0 ]; then
  exit 1
fi

echo "OK: alpha hardening checklist validated."
echo "  sections: present"
echo "  roadmap branches and references: present"
echo "  runtime and manual validation coverage: present"
echo "  claim boundaries and safe wording: present"
echo "  unsafe standalone claims: none detected"
