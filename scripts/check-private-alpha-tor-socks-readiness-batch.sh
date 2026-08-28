#!/bin/sh
# CI-safe validator for docs/private-alpha-tor-socks-readiness-batch.md and scaffold.
# No Tor launch, no SOCKS probe, no network, no CEF, no browsing.

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
DOC="$ROOT/docs/private-alpha-tor-socks-readiness-batch.md"
PROTOTYPE="$ROOT/scripts/ltor-prototype.sh"
TEMPLATE="$ROOT/docs/private-alpha-tor-socks-readiness-record-template.md"
SCAFFOLD="$ROOT/crates/ltor-tor/src/private_alpha_tor_socks_readiness_scaffold.rs"
LIB="$ROOT/crates/ltor-tor/src/lib.rs"
PRIOR_TEMPLATE="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3-template.md"
PRIOR_RECORD="$ROOT/docs/private-alpha-tor-bootstrap-manual-run-record-3.md"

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

require_file "$DOC" "socks readiness batch doc"
require_file "$PROTOTYPE" "ltor-prototype"
require_file "$TEMPLATE" "socks record template"
require_file "$SCAFFOLD" "socks scaffold"
require_file "$LIB" "ltor-tor lib"
require_file "$PRIOR_TEMPLATE" "prior template"
require_file "$PRIOR_RECORD" "prior record 3"

doc_content="$(cat "$DOC")"
prototype_content="$(cat "$PROTOTYPE")"
scaffold_content="$(cat "$SCAFFOLD")"
lib_content="$(cat "$LIB")"

echo "==> L.T.O.R private-alpha Tor SOCKS readiness batch"
echo "Repository: $ROOT"
echo

require_heading "$doc_content" "# L.T.O.R Private-Alpha Tor SOCKS Readiness Batch"
require_heading "$doc_content" "## Status: SOCKS Readiness Batch COMPLETED — No Live Probe; SOCKS NOT PROBED"
require_heading "$doc_content" "## Preconditions and Status Guard (Task 1)"
require_heading "$doc_content" "## SOCKS Readiness Plan (Task 2)"
require_heading "$doc_content" "## SOCKS Readiness Scaffold (Task 3)"
require_heading "$doc_content" "## Synthetic Tests Only (Task 4)"
require_heading "$doc_content" "## Future Human-Attended SOCKS Record Template (Task 5)"
require_heading "$doc_content" "## Check Scripts and Prototype Commands (Task 6)"
require_heading "$doc_content" "## Cross-Reference Docs (Task 7)"
require_heading "$doc_content" "## Follow-Up Path (Task 8)"

for phrase in \
  "private alpha" \
  "experimental" \
  "not a public release" \
  "does not guarantee anonymity" \
  "not production ready" \
  "Manual validation required" \
  "Tor bootstrap was previously LIMITED OBSERVED only if manual-run-record-3 supports it" \
  "this branch prepares SOCKS readiness only" \
  "no live SOCKS probe was performed on this branch" \
  "SOCKS readiness remains NOT PROBED until the next human-attended record branch" \
  "control port remains NOT USED" \
  "CEF app remains NOT LAUNCHED" \
  "CEF proxy remains NOT PERFORMED" \
  "browsing/leak tests remain NOT RUN" \
  "external browsing remains gated/fail-closed" \
  "public release remains BLOCKED" \
  "repo remains private" \
  "downloadable app/release remains blocked until SOCKS readiness, CEF proxy, app smoke test, and packaging warnings are validated later" \
  "only allowed after" \
  "bootstrap_precondition_missing" \
  "127.0.0.1:9050" \
  "not browsing" \
  "not anonymity validation" \
  "not leak testing" \
  "not public-release readiness" \
  "only checks whether a repo-owned, gated Tor process can expose the expected local SOCKS endpoint after bootstrap" \
  "private-alpha-tor-socks-readiness-batch-check" \
  "private-alpha-tor-socks-readiness-record-template-check"
do
  require_pattern_in "$doc_content" "$phrase" "doc wording: $phrase"
done

require_pattern_in "$doc_content" "NOT PROBED" "NOT PROBED"
require_pattern_in "$doc_content" "NOT USED" "NOT USED"
require_pattern_in "$doc_content" "NOT LAUNCHED" "NOT LAUNCHED"
require_pattern_in "$doc_content" "NOT PERFORMED" "NOT PERFORMED"
require_pattern_in "$doc_content" "NOT RUN" "NOT RUN"
require_pattern_in "$doc_content" "GATED" "GATED"
require_pattern_in "$doc_content" "BLOCKED" "BLOCKED"

require_pattern_in "$prototype_content" "private-alpha-tor-socks-readiness-batch-check" "prototype batch check"
require_pattern_in "$prototype_content" "private-alpha-tor-socks-readiness-record-template-check" "prototype template check"

require_pattern_in "$lib_content" "private_alpha_tor_socks_readiness_scaffold" "lib must expose scaffold"
require_pattern_in "$scaffold_content" "does_not_probe_or_use_network" "scaffold must have network guard"
require_pattern_in "$scaffold_content" "is_socks_readiness_scaffold_inert_by_default" "scaffold must have inert check"
require_pattern_in "$scaffold_content" "bootstrap_precondition_missing" "scaffold must enforce bootstrap precondition"
require_pattern_in "$scaffold_content" "127.0.0.1:9050" "scaffold must plan 127.0.0.1:9050"

# Ensure scaffold never uses network / CEF (ignore test assertions that contain the strings literally)
if grep -q "TcpStream::" "$SCAFFOLD"; then echo "error: scaffold must not use TcpStream" >&2; exit 1; fi
if grep -q "^use std::net" "$SCAFFOLD"; then echo "error: scaffold must not use std::net" >&2; exit 1; fi
if grep -q "UdpSocket::" "$SCAFFOLD"; then echo "error: scaffold must not use UdpSocket" >&2; exit 1; fi

for forbidden in \
  "guaranteed anonymous" \
  "guarantees anonymity" \
  "production ready release" \
  "public release ready" \
  "socks readiness confirmed" \
  "browsing confirmed" \
  "anonymity confirmed"
do
  require_pattern_absent_in "$doc_content" "$forbidden" "overclaim: $forbidden"
done

echo
echo "OK: private-alpha Tor SOCKS readiness batch validated (CI-safe; no probe; SOCKS NOT PROBED; public release BLOCKED)."
