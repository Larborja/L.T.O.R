#!/bin/sh
# CI-safe validator for docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md and scaffold.
# No CEF launch, no proxy apply, no SOCKS probe, no network.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-cef-tor-proxy-gated-readiness-batch.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TEMPLATE="$ROOT/docs/private-alpha-cef-tor-proxy-record-template.md"
SCAFFOLD="$ROOT/crates/ltor-tor/src/private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold.rs"
LIB="$ROOT/crates/ltor-tor/src/lib.rs"
PRIOR_RECORD="$ROOT/docs/private-alpha-tor-socks-readiness-record.md"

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

require_file "$DOC" "CEF proxy gated readiness batch doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$TEMPLATE" "CEF proxy record template"
require_file "$SCAFFOLD" "CEF proxy batch scaffold"
require_file "$LIB" "ltor-tor lib"
require_file "$PRIOR_RECORD" "prior SOCKS record"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
scaffold_content="$(cat "$SCAFFOLD")"
lib_content="$(cat "$LIB")"

echo "==> Lethe Browser private-alpha CEF Tor-proxy gated readiness batch"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# Lethe Browser Private-Alpha CEF Tor-Proxy Gated Readiness Batch"
require_heading "$doc_content" "## Status: CEF Tor-Proxy Gated Readiness Batch COMPLETED — No CEF Launch, No Proxy Apply"
require_heading "$doc_content" "## Preconditions and Status Guard (Task 1)"
require_heading "$doc_content" "## CEF Proxy Readiness Plan (Task 2)"
require_heading "$doc_content" "## CEF Proxy Apply Scaffold (Task 3)"
require_heading "$doc_content" "## Synthetic Tests Only (Task 4)"
require_heading "$doc_content" "## Future CEF Proxy Record Template (Task 5)"
require_heading "$doc_content" "## Check Scripts and Prototype Commands (Task 6)"
require_heading "$doc_content" "## Cross-Reference Docs (Task 7)"
require_heading "$doc_content" "## Follow-Up Path (Task 8)"

for phrase in \
  "Lethe Browser" \
  "Cross the river of forgetfulness" \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "Tor bootstrap is LIMITED OBSERVED" \
  "SOCKS readiness is \`pass_socks_ready\` only if the previous record supports it" \
  "this branch prepares CEF Tor-proxy readiness only" \
  "no CEF app was launched on this branch" \
  "no live CEF proxy apply was performed on this branch" \
  "CEF proxy remains NOT PERFORMED until the next human-attended record branch" \
  "browsing/leak tests remain NOT RUN" \
  "external browsing remains gated/fail-closed" \
  "direct clearnet fallback remains disabled" \
  "proxy bypass remains disabled" \
  "control port remains NOT USED" \
  "public release remains BLOCKED" \
  "repo remains private" \
  "downloadable app/release remains blocked until CEF proxy readiness, app smoke test, and packaging warnings are validated later" \
  "only allowed after" \
  "pass_socks_ready" \
  "127.0.0.1:9050" \
  "not browsing" \
  "not anonymity validation" \
  "not leak testing" \
  "only prepares Lethe Browser to apply a local Tor SOCKS proxy configuration later" \
  "private-alpha-cef-tor-proxy-gated-readiness-batch-check" \
  "private-alpha-cef-tor-proxy-record-template-check"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "NOT PERFORMED" "NOT PERFORMED"
require_pattern_in "$doc_content" "NOT LAUNCHED" "NOT LAUNCHED"
require_pattern_in "$doc_content" "NOT USED" "NOT USED"
require_pattern_in "$doc_content" "NOT RUN" "NOT RUN"
require_pattern_in "$doc_content" "GATED" "GATED"
require_pattern_in "$doc_content" "BLOCKED" "BLOCKED"
require_pattern_in "$doc_content" "DISABLED" "DISABLED"

require_pattern_in "$prototype_content" "private-alpha-cef-tor-proxy-gated-readiness-batch-check" "prototype batch check"
require_pattern_in "$prototype_content" "private-alpha-cef-tor-proxy-record-template-check" "prototype template check"

require_pattern_in "$lib_content" "private_alpha_cef_tor_proxy_gated_readiness_batch_scaffold" "lib must expose CEF batch scaffold"
require_pattern_in "$scaffold_content" "does_not_apply_cef_proxy" "scaffold must have no-apply guard"
require_pattern_in "$scaffold_content" "is_cef_proxy_gated_readiness_inert_by_default" "scaffold must have inert check"
require_pattern_in "$scaffold_content" "socks_precondition_missing" "scaffold must enforce SOCKS precondition"
require_pattern_in "$scaffold_content" "bootstrap_precondition_missing" "scaffold must enforce bootstrap precondition"
require_pattern_in "$scaffold_content" "127.0.0.1:9050" "scaffold must reference SOCKS endpoint"

# Ensure scaffold never uses network / CEF mutation
if grep -q "TcpStream::" "$SCAFFOLD"; then echo "error: scaffold must not use TcpStream" >&2; exit 1; fi
if grep -q "^use std::net" "$SCAFFOLD"; then echo "error: scaffold must not use std::net" >&2; exit 1; fi
if grep -q "CefProxy::" "$SCAFFOLD" && grep -q "live_cef_proxy_applied: true" "$SCAFFOLD"; then echo "error: scaffold must not apply live CEF proxy" >&2; exit 1; fi

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "browsing confirmed" \
  "anonymity confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha CEF Tor-proxy gated readiness batch validated (CI-safe; no CEF launch, no proxy apply, no network; public release BLOCKED)."
