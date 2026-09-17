#!/bin/sh
# Unified L.T.O.R prototype app launcher.
# Coordinates local demo, native/UI dashboards, and CEF/Tor dry-run checks.
# Does not require CEF SDK, Tor, backend services, or a database.
# Not a replacement for scripts/check-all.sh (CI validation).

set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
# shellcheck source=scripts/lib/demo-common.sh
. "$ROOT/scripts/lib/demo-common.sh"
# shellcheck source=scripts/lib/prototype-common.sh
. "$ROOT/scripts/lib/prototype-common.sh"

usage() {
  cat <<EOF
Usage: $0 <command>

Commands:
  status, --status       Print prototype capability summary (default)
  check, --check         Run CI-safe demo dry-runs (no UI dev server)
  storage, --storage     Print storage isolation runtime report (CI-safe)
  fingerprint, --fingerprint  Print fingerprint runtime preferences report (CI-safe)
  leak-check, --leak-check, leaks, --leaks  Print runtime leak validation report (CI-safe)
  threat-model, --threat-model, security, --security  Print alpha security threat model excerpt
  release-prep, --release-prep  Print prototype release prep excerpt (CI-safe)
  macos-packaging, --macos-packaging  Validate macOS packaging scaffold doc (CI-safe)
  macos-public-release-signing-check, --macos-public-release-signing-check  Validate macOS public-release signing scaffolding (CI-safe)
  package-macos-scaffold, --package-macos-scaffold  Generate local macOS scaffold placeholders
  governance, --governance  Validate open-source governance docs (CI-safe)
  open-source-readiness-security-review-check, --open-source-readiness-security-review-check  Validate open-source readiness security review (CI-safe)
  open-source-readiness-docs-cleanup-check, --open-source-readiness-docs-cleanup-check  Validate open-source readiness docs cleanup (CI-safe)
  open-source-license-and-disclaimer-check, --open-source-license-and-disclaimer-check  Validate open-source license and disclaimer readiness (CI-safe)
  open-source-ci-safety-audit-check, --open-source-ci-safety-audit-check  Validate open-source CI safety audit (CI-safe)
  open-source-public-repo-final-review-check, --open-source-public-repo-final-review-check  Validate final open-source public repo readiness (CI-safe)
  alpha-hardening, --alpha-hardening  Validate alpha hardening checklist (CI-safe)
  local-alpha-check, --local-alpha-check  Validate local alpha runtime validation docs (CI-safe)
  local-alpha-plan, --local-alpha-plan  Print local alpha runtime validation manual plan
  local-alpha-detect, --local-alpha-detect  Detect local CEF SDK and Tor presence (informational)
  local-macos-package-check, --local-macos-package-check  Validate local macOS alpha package docs (CI-safe)
  local-cef-app-launcher-check, --local-cef-app-launcher-check  Validate local CEF app launcher package (CI-safe)
  brand-icons-check, --brand-icons-check  Validate brand icon assets (CI-safe)
  generate-brand-icons, --generate-brand-icons  Generate brand icon PNG variants (local; uses sips)
  local-macos-package-plan, --local-macos-package-plan  Print local unsigned macOS package build plan
  build-local-macos-app, --build-local-macos-app  Build local unsigned L.T.O.R.app (opt-in)
  zip-local-macos-app, --zip-local-macos-app  Create local unsigned macOS alpha zip (opt-in)
  clean-local-macos-package, --clean-local-macos-package  Remove build/local-macos-alpha-package/
  private-alpha-release-check, --private-alpha-release-check  Validate private alpha release prep (CI-safe)
  private-alpha-artifact-check, --private-alpha-artifact-check  Validate private alpha artifact workflow (CI-safe)
  private-alpha-artifact-plan, --private-alpha-artifact-plan  Print private alpha artifact build plan
  build-private-alpha-artifact, --build-private-alpha-artifact  Stage private alpha release artifacts (opt-in)
  private-alpha-release-notes, --private-alpha-release-notes  Print private alpha release notes template
  private-alpha-artifact-checklist, --private-alpha-artifact-checklist  Print artifact checklist template
  private-alpha-validation-report, --private-alpha-validation-report  Print manual bundled CEF validation report template
  tor-supervision-plan-check, --tor-supervision-plan-check  Validate Tor runtime supervision plan (CI-safe)
  tor-binary-detection-check, --tor-binary-detection-check  Validate passive Tor detection scaffold (CI-safe)
  tor-runtime-local-binary-detection-check, --tor-runtime-local-binary-detection-check  Validate local Tor binary detection (CI-safe)
  tor-runtime-opt-in-process-supervision-check, --tor-runtime-opt-in-process-supervision-check  Validate opt-in Tor process supervision (CI-safe)
  tor-runtime-readiness-from-local-process-check, --tor-runtime-readiness-from-local-process-check  Validate Tor readiness-from-local-process (CI-safe)
  tor-runtime-opt-in-launch-execution-gate-check, --tor-runtime-opt-in-launch-execution-gate-check  Validate opt-in Tor launch execution gate (CI-safe)
  tor-runtime-manual-launch-dry-run-report-check, --tor-runtime-manual-launch-dry-run-report-check  Validate Tor manual launch dry-run report (CI-safe)
  tor-runtime-manual-launch-opt-in-wire-up-check, --tor-runtime-manual-launch-opt-in-wire-up-check  Validate Tor manual launch opt-in wire-up (CI-safe)
  tor-runtime-private-alpha-launch-plan-review-check, --tor-runtime-private-alpha-launch-plan-review-check  Validate private-alpha Tor launch plan review (CI-safe)
  tor-runtime-private-alpha-local-execution-design-check, --tor-runtime-private-alpha-local-execution-design-check  Validate private-alpha Tor local execution design (CI-safe)
  tor-runtime-private-alpha-local-execution-gate-check, --tor-runtime-private-alpha-local-execution-gate-check  Validate private-alpha Tor local execution gate (CI-safe)
  tor-runtime-private-alpha-local-spawn-dry-run-check, --tor-runtime-private-alpha-local-spawn-dry-run-check  Validate private-alpha Tor local spawn dry-run (CI-safe)
  tor-runtime-private-alpha-local-spawn-opt-in-implementation-check, --tor-runtime-private-alpha-local-spawn-opt-in-implementation-check  Validate private-alpha Tor local spawn opt-in implementation (CI-safe)
  tor-runtime-private-alpha-local-spawn-manual-command-check, --tor-runtime-private-alpha-local-spawn-manual-command-check  Validate private-alpha Tor local spawn manual command (CI-safe)
  tor-runtime-private-alpha-local-spawn-manual-command-review-check, --tor-runtime-private-alpha-local-spawn-manual-command-review-check  Validate private-alpha Tor local spawn manual command review (CI-safe)
  tor-runtime-private-alpha-local-spawn-preflight-checks-check, --tor-runtime-private-alpha-local-spawn-preflight-checks-check  Validate private-alpha Tor local spawn preflight checks (CI-safe)
  tor-runtime-private-alpha-local-spawn-live-guard-review-check, --tor-runtime-private-alpha-local-spawn-live-guard-review-check  Validate private-alpha Tor local spawn live-guard review (CI-safe)
  tor-runtime-private-alpha-local-spawn-final-manual-review-check, --tor-runtime-private-alpha-local-spawn-final-manual-review-check  Validate private-alpha Tor local spawn final manual review (CI-safe)
  tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check, --tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check  Validate private-alpha Tor local spawn actual opt-in scaffold (CI-safe)
  tor-runtime-private-alpha-local-spawn-live-code-review-check, --tor-runtime-private-alpha-local-spawn-live-code-review-check  Validate private-alpha Tor local spawn live code review (CI-safe)
  tor-runtime-private-alpha-live-spawn-planning-check, --tor-runtime-private-alpha-live-spawn-planning-check  Validate private-alpha live Tor spawn planning (CI-safe)
  tor-runtime-private-alpha-live-spawn-implementation-gate-check, --tor-runtime-private-alpha-live-spawn-implementation-gate-check  Validate private-alpha live Tor spawn implementation gate (CI-safe)
  tor-runtime-private-alpha-local-process-spawn-opt-in-check, --tor-runtime-private-alpha-local-process-spawn-opt-in-check  Validate private-alpha local Tor process spawn opt-in scaffold (CI-safe)
  tor-runtime-private-alpha-process-handle-lifecycle-check, --tor-runtime-private-alpha-process-handle-lifecycle-check  Validate private-alpha Tor process handle lifecycle scaffold (CI-safe)
  tor-runtime-private-alpha-stdout-stderr-capture-check, --tor-runtime-private-alpha-stdout-stderr-capture-check  Validate private-alpha Tor stdout/stderr capture scaffold (CI-safe)
  tor-runtime-private-alpha-bootstrap-progress-parser-check, --tor-runtime-private-alpha-bootstrap-progress-parser-check  Validate private-alpha Tor bootstrap progress parser scaffold (CI-safe)
  tor-runtime-private-alpha-readiness-from-bootstrap-check, --tor-runtime-private-alpha-readiness-from-bootstrap-check  Validate private-alpha Tor readiness-from-bootstrap scaffold (CI-safe)
  tor-runtime-private-alpha-shutdown-cleanup-check, --tor-runtime-private-alpha-shutdown-cleanup-check  Validate private-alpha Tor shutdown cleanup scaffold (CI-safe)
  tor-runtime-private-alpha-live-launch-manual-validation-check, --tor-runtime-private-alpha-live-launch-manual-validation-check  Validate private-alpha Tor live launch manual validation checkpoint (CI-safe)
  tor-runtime-private-alpha-live-spawn-execution-opt-in-check, --tor-runtime-private-alpha-live-spawn-execution-opt-in-check  Validate private-alpha Tor live spawn execution opt-in gate (CI-safe)
  tor-runtime-private-alpha-live-spawn-execution-implementation-check, --tor-runtime-private-alpha-live-spawn-execution-implementation-check  Validate private-alpha Tor live spawn execution implementation (CI-safe)
  tor-runtime-private-alpha-live-process-handle-capture-check, --tor-runtime-private-alpha-live-process-handle-capture-check  Validate private-alpha Tor live process handle capture (CI-safe)
  tor-runtime-private-alpha-live-output-capture-check, --tor-runtime-private-alpha-live-output-capture-check  Validate private-alpha Tor live output capture (CI-safe)
  tor-runtime-private-alpha-live-bootstrap-readiness-check, --tor-runtime-private-alpha-live-bootstrap-readiness-check  Validate private-alpha Tor live bootstrap readiness (CI-safe)
  tor-runtime-private-alpha-live-shutdown-cleanup-check, --tor-runtime-private-alpha-live-shutdown-cleanup-check  Validate private-alpha Tor live shutdown cleanup (CI-safe)
  tor-bootstrap-readiness-check, --tor-bootstrap-readiness-check  Validate Tor bootstrap readiness scaffold (CI-safe)
  cef-tor-proxy-settings-check, --cef-tor-proxy-settings-check  Validate CEF Tor proxy settings scaffold (CI-safe)
  tor-readiness-gated-runtime-check, --tor-readiness-gated-runtime-check  Validate Tor-readiness gated runtime scaffold (CI-safe)
  tor-runtime-opt-in-local-launch-check, --tor-runtime-opt-in-local-launch-check  Validate opt-in local Tor launch scaffold (CI-safe)
  tor-runtime-opt-in-launch-command-check, --tor-runtime-opt-in-launch-command-check  Validate opt-in Tor launch command scaffold (CI-safe)
  tor-runtime-manual-validation-plan-check, --tor-runtime-manual-validation-plan-check  Validate Tor runtime manual validation plan (CI-safe)
  tor-runtime-readiness-status-check, --tor-runtime-readiness-status-check  Validate Tor runtime readiness status (CI-safe)
  cef-proxy-apply-readiness-guard-check, --cef-proxy-apply-readiness-guard-check  Validate CEF proxy-apply readiness guard (CI-safe)
  cef-proxy-apply-dry-run-report-check, --cef-proxy-apply-dry-run-report-check  Validate CEF proxy-apply dry-run report (CI-safe)
  cef-proxy-apply-opt-in-manual-path-check, --cef-proxy-apply-opt-in-manual-path-check  Validate CEF proxy-apply opt-in/manual path (CI-safe)
  cef-tor-proxy-apply-gated-live-readiness-check, --cef-tor-proxy-apply-gated-live-readiness-check  Validate CEF Tor proxy-apply gated live readiness (CI-safe)
  cef-external-browsing-tor-gated-unlock-check, --cef-external-browsing-tor-gated-unlock-check  Validate CEF external browsing Tor-gated unlock (CI-safe)
  private-alpha-tor-browsing-smoke-test-check, --private-alpha-tor-browsing-smoke-test-check  Validate private-alpha Tor browsing smoke test (CI-safe)
  private-alpha-network-leak-manual-validation-check, --private-alpha-network-leak-manual-validation-check  Validate private-alpha network leak manual validation (CI-safe)
  private-alpha-tor-runtime-safety-review-check, --private-alpha-tor-runtime-safety-review-check  Validate private-alpha Tor runtime safety review (CI-safe)
  macos-private-alpha-tor-enabled-package-check, --macos-private-alpha-tor-enabled-package-check  Validate macOS private-alpha Tor-enabled package planning (CI-safe)
  private-alpha-local-package-manual-validation-check, --private-alpha-local-package-manual-validation-check  Validate private-alpha local package manual validation (CI-safe)
  private-alpha-usage-docs-check, --private-alpha-usage-docs-check  Validate private-alpha usage documentation (CI-safe)
  private-alpha-release-readiness-review-check, --private-alpha-release-readiness-review-check  Validate private-alpha release-readiness review (CI-safe)
  private-alpha-distribution-blockers-check, --private-alpha-distribution-blockers-check  Validate private-alpha distribution blockers checklist (CI-safe)
  private-alpha-final-review-notes-check, --private-alpha-final-review-notes-check  Validate private-alpha final review notes (CI-safe)
  private-alpha-local-package-runbook-check, --private-alpha-local-package-runbook-check  Validate private-alpha local package runbook (CI-safe)
  private-alpha-local-package-validation-results-check, --private-alpha-local-package-validation-results-check  Validate private-alpha local package validation-results scaffold (CI-safe)
  private-alpha-local-package-first-run-notes-check, --private-alpha-local-package-first-run-notes-check  Validate private-alpha local package first-run notes scaffold (CI-safe)
  private-alpha-local-app-confirmation-check, --private-alpha-local-app-confirmation-check  Validate private-alpha local app confirmation checkpoint (CI-safe)
  private-alpha-manual-run-attempt-check, --private-alpha-manual-run-attempt-check  Validate private-alpha manual run attempt checkpoint (CI-safe)
  private-alpha-manual-run-results-check, --private-alpha-manual-run-results-check  Validate private-alpha manual run results (CI-safe)
  private-alpha-local-env-setup-guide-check, --private-alpha-local-env-setup-guide-check  Validate private-alpha local env setup guide (CI-safe)
  private-alpha-local-env-validation-results-check, --private-alpha-local-env-validation-results-check  Validate private-alpha local env validation results (CI-safe)
  private-alpha-local-cef-env-wire-up-check, --private-alpha-local-cef-env-wire-up-check  Validate private-alpha local CEF env wire-up (CI-safe)
  private-alpha-local-tor-env-wire-up-check, --private-alpha-local-tor-env-wire-up-check  Validate private-alpha local Tor env wire-up (CI-safe)
  private-alpha-local-env-recheck-check, --private-alpha-local-env-recheck-check  Validate private-alpha local env recheck (CI-safe)
  private-alpha-local-env-blocker-resolution-plan-check, --private-alpha-local-env-blocker-resolution-plan-check  Validate private-alpha local env blocker-resolution plan (CI-safe)
  private-alpha-local-env-blocker-follow-up-check, --private-alpha-local-env-blocker-follow-up-check  Validate private-alpha local env blocker follow-up (CI-safe)
  private-alpha-local-prereq-install-notes-check, --private-alpha-local-prereq-install-notes-check  Validate private-alpha local prereq install notes (CI-safe)
  private-alpha-local-prereq-blocked-record-check, --private-alpha-local-prereq-blocked-record-check  Validate private-alpha local prereq blocked record (CI-safe)
  private-alpha-local-prereq-local-setup-guide-check, --private-alpha-local-prereq-local-setup-guide-check  Validate private-alpha local prereq local setup guide (CI-safe)
  private-alpha-local-prereq-setup-status-record-check, --private-alpha-local-prereq-setup-status-record-check  Validate private-alpha local prereq setup status record (CI-safe)
  private-alpha-local-prereq-manual-action-checklist-check, --private-alpha-local-prereq-manual-action-checklist-check  Validate private-alpha local prereq manual action checklist (CI-safe)
  private-alpha-local-prereq-action-status-record-check, --private-alpha-local-prereq-action-status-record-check  Validate private-alpha local prereq action status record (CI-safe)
  private-alpha-local-prereq-final-blocked-summary-check, --private-alpha-local-prereq-final-blocked-summary-check  Validate private-alpha local prereq final blocked summary (CI-safe)
  private-alpha-local-prereq-recheck-check, --private-alpha-local-prereq-recheck-check  Validate private-alpha local prereq recheck (CI-safe)
  private-alpha-local-app-run-retry-check, --private-alpha-local-app-run-retry-check  Validate private-alpha local app-run retry (CI-safe)
  private-alpha-app-run-retry-keychain-failure-record-check, --private-alpha-app-run-retry-keychain-failure-record-check  Validate private-alpha app-run retry keychain failure record (CI-safe)
  cef-keychain-safe-storage-avoidance-check, --cef-keychain-safe-storage-avoidance-check  Validate CEF Keychain / Chromium Safe Storage avoidance scaffold (CI-safe)
  private-alpha-app-run-retry-after-keychain-avoidance-check, --private-alpha-app-run-retry-after-keychain-avoidance-check  Validate private-alpha app-run retry after keychain avoidance (CI-safe)
  private-alpha-local-first-window-confirmation-check, --private-alpha-local-first-window-confirmation-check  Validate private-alpha local first-window confirmation status (CI-safe)
  private-alpha-manual-close-path-plan-check, --private-alpha-manual-close-path-plan-check  Validate private-alpha manual-close path plan + local script mode (CI-safe)
  private-alpha-attended-manual-close-run-check, --private-alpha-attended-manual-close-run-check  Validate private-alpha attended manual-close run status (CI-safe)
  private-alpha-local-first-window-confirmation-summary-check, --private-alpha-local-first-window-confirmation-summary-check  Validate private-alpha local first-window confirmation summary (CI-safe)
  private-alpha-tor-launch-readiness-review-check, --private-alpha-tor-launch-readiness-review-check  Validate private-alpha Tor launch readiness review (CI-safe)
  private-alpha-tor-launch-manual-opt-in-plan-check, --private-alpha-tor-launch-manual-opt-in-plan-check  Validate private-alpha Tor launch manual opt-in plan (CI-safe)
  private-alpha-tor-launch-manual-opt-in-attempt-check, --private-alpha-tor-launch-manual-opt-in-attempt-check  Validate private-alpha Tor launch manual opt-in attempt record (CI-safe)
  private-alpha-tor-launch-opt-in-gate-hardening-check, --private-alpha-tor-launch-opt-in-gate-hardening-check  Validate private-alpha Tor launch opt-in gate hardening (CI-safe)
  private-alpha-tor-launch-gated-live-attempt-check, --private-alpha-tor-launch-gated-live-attempt-check  Validate private-alpha Tor launch gated live attempt harness (CI-safe)
  private-alpha-tor-launch-live-attempt-record-check, --private-alpha-tor-launch-live-attempt-record-check  Validate private-alpha Tor launch live attempt record (CI-safe)
  private-alpha-tor-launch-minimal-success-record-check, --private-alpha-tor-launch-minimal-success-record-check  Validate private-alpha Tor launch minimal success record (CI-safe)
  private-alpha-tor-bootstrap-readiness-plan-check, --private-alpha-tor-bootstrap-readiness-plan-check  Validate private-alpha Tor bootstrap readiness plan (CI-safe)
  private-alpha-tor-daemon-lifecycle-scaffold-check, --private-alpha-tor-daemon-lifecycle-scaffold-check  Validate private-alpha Tor daemon lifecycle scaffold (CI-safe)
  private-alpha-tor-bootstrap-manual-attempt-plan-check, --private-alpha-tor-bootstrap-manual-attempt-plan-check  Validate private-alpha Tor bootstrap manual attempt plan (CI-safe)
  private-alpha-tor-bootstrap-output-capture-scaffold-check, --private-alpha-tor-bootstrap-output-capture-scaffold-check  Validate private-alpha Tor bootstrap output-capture scaffold (CI-safe)
  private-alpha-tor-daemon-shutdown-cleanup-scaffold-check, --private-alpha-tor-daemon-shutdown-cleanup-scaffold-check  Validate private-alpha Tor daemon shutdown/cleanup scaffold (CI-safe)
  private-alpha-tor-bootstrap-attempt-harness-scaffold-check, --private-alpha-tor-bootstrap-attempt-harness-scaffold-check  Validate private-alpha Tor bootstrap attempt harness scaffold (CI-safe)
  private-alpha-tor-bootstrap-harness-manual-run-plan-check, --private-alpha-tor-bootstrap-harness-manual-run-plan-check  Validate private-alpha Tor bootstrap harness manual run plan (CI-safe)
  private-alpha-tor-bootstrap-live-enable-scaffold-check, --private-alpha-tor-bootstrap-live-enable-scaffold-check  Validate private-alpha Tor bootstrap live-enable scaffold (CI-safe)
  private-alpha-tor-bootstrap-manual-run-record-check, --private-alpha-tor-bootstrap-manual-run-record-check  Validate private-alpha Tor bootstrap manual run record (CI-safe)
  private-alpha-tor-bootstrap-manual-run-record-2-check, --private-alpha-tor-bootstrap-manual-run-record-2-check  Validate private-alpha Tor bootstrap manual run record 2 (CI-safe)
  private-alpha-tor-bootstrap-live-run-command-scaffold-check, --private-alpha-tor-bootstrap-live-run-command-scaffold-check  Validate private-alpha Tor bootstrap live-run command scaffold (CI-safe)
  private-alpha-tor-bootstrap-live-run-execution-scaffold-check, --private-alpha-tor-bootstrap-live-run-execution-scaffold-check  Validate private-alpha Tor bootstrap live-run execution scaffold (CI-safe)
  private-alpha-tor-bootstrap-observe-failure-record-check, --private-alpha-tor-bootstrap-observe-failure-record-check  Validate private-alpha Tor bootstrap observe failure record (CI-safe)
  private-alpha-tor-bootstrap-observation-batch-check, --private-alpha-tor-bootstrap-observation-batch-check  Validate private-alpha Tor bootstrap observation batch (CI-safe)
  private-alpha-tor-bootstrap-manual-run-record-3-template-check, --private-alpha-tor-bootstrap-manual-run-record-3-template-check  Validate private-alpha Tor bootstrap manual run record 3 template (CI-safe)
  private-alpha-tor-bootstrap-manual-run-record-3-check, --private-alpha-tor-bootstrap-manual-run-record-3-check  Validate private-alpha Tor bootstrap manual run record 3 (CI-safe)
  private-alpha-tor-socks-readiness-batch-check, --private-alpha-tor-socks-readiness-batch-check  Validate private-alpha Tor SOCKS readiness batch (CI-safe)
  private-alpha-tor-socks-readiness-record-template-check, --private-alpha-tor-socks-readiness-record-template-check  Validate private-alpha Tor SOCKS readiness record template (CI-safe)
  private-alpha-tor-socks-readiness-record-check, --private-alpha-tor-socks-readiness-record-check  Validate private-alpha Tor SOCKS readiness record (CI-safe)
  private-alpha-cef-tor-proxy-gated-readiness-batch-check, --private-alpha-cef-tor-proxy-gated-readiness-batch-check  Validate private-alpha CEF Tor-proxy gated readiness batch (CI-safe)
  private-alpha-cef-tor-proxy-record-template-check, --private-alpha-cef-tor-proxy-record-template-check  Validate private-alpha CEF Tor-proxy record template (CI-safe)
  private-alpha-cef-tor-proxy-readiness-record-check, --private-alpha-cef-tor-proxy-readiness-record-check  Validate private-alpha CEF Tor-proxy readiness record (CI-safe)
  private-alpha-local-app-tor-proxy-smoke-batch-check, --private-alpha-local-app-tor-proxy-smoke-batch-check  Validate private-alpha local app Tor-proxy smoke batch (CI-safe)
  private-alpha-local-app-tor-proxy-smoke-record-template-check, --private-alpha-local-app-tor-proxy-smoke-record-template-check  Validate private-alpha local app Tor-proxy smoke record template (CI-safe)
  private-alpha-local-app-tor-proxy-smoke-record-check, --private-alpha-local-app-tor-proxy-smoke-record-check  Validate private-alpha local app Tor-proxy smoke record (CI-safe)
  private-alpha-standalone-packaging-warning-batch-check, --private-alpha-standalone-packaging-warning-batch-check  Validate private-alpha standalone packaging warning batch (CI-safe)
  private-alpha-local-release-candidate-build-batch-check, --private-alpha-local-release-candidate-build-batch-check  Validate private-alpha local RC build batch (CI-safe)
  private-alpha-local-release-candidate-build-record-template-check, --private-alpha-local-release-candidate-build-record-template-check  Validate private-alpha local RC build record template (CI-safe)
  private-alpha-local-release-candidate-build-record-check, --private-alpha-local-release-candidate-build-record-check  Validate private-alpha local RC build record (CI-safe)
  private-alpha-release-safety-audit-batch-check, --private-alpha-release-safety-audit-batch-check  Validate private-alpha release safety audit batch (CI-safe)
  private-alpha-release-artifact-boundaries-check, --private-alpha-release-artifact-boundaries-check  Validate private-alpha release artifact boundaries (CI-safe)
  lethe-browser-public-identity-check, --lethe-browser-public-identity-check  Validate Lethe Browser public identity (CI-safe)
  lethe-browser-brand-assets-check, --lethe-browser-brand-assets-check  Validate Lethe Browser Figma brand assets (CI-safe)
  lethe-browser-release-branding-final-pass-check, --lethe-browser-release-branding-final-pass-check  Validate Lethe Browser release branding final pass (CI-safe)
  open-source-public-release-readiness-final-pass-check, --open-source-public-release-readiness-final-pass-check  Validate open-source/public-release readiness final pass (CI-safe)
  private-alpha-github-release-draft-checklist-check, --private-alpha-github-release-draft-checklist-check  Validate private-alpha GitHub release draft checklist (CI-safe)
  repo-public-visibility-preflight-check, --repo-public-visibility-preflight-check  Validate repo-public visibility preflight (CI-safe)
  private-alpha-morning-release-readiness-review-check, --private-alpha-morning-release-readiness-review-check  Validate morning release readiness review (CI-safe)
  v0.1.1-path-a-github-release-app-check, --v0.1.1-path-a-github-release-app-check  Validate v0.1.1 Path A GitHub Release app docs/scripts (CI-safe)
  v0.1.1-path-a-packaged-runtime-crash-fix-check, --v0.1.1-path-a-packaged-runtime-crash-fix-check  Validate v0.1.1 Path A packaged runtime/crash fix (CI-safe)
  v0.1.1-path-a-release-blocker-fix-check, --v0.1.1-path-a-release-blocker-fix-check  Validate v0.1.1 Path A release blocker fix (CI-safe)
  v0.1.1-path-a-tor-routed-browsing-unlock-check, --v0.1.1-path-a-tor-routed-browsing-unlock-check  Validate v0.1.1 Path A Tor-routed browsing unlock (CI-safe)
  v0.1.1-path-a-cef-proxy-pending-fix-check, --v0.1.1-path-a-cef-proxy-pending-fix-check  Validate v0.1.1 Path A CEF proxy pending fix (CI-safe)
  v0.1.1-path-a-proxy-connection-failed-fix-check, --v0.1.1-path-a-proxy-connection-failed-fix-check  Validate v0.1.1 Path A proxy connection failed fix (CI-safe)
  v0.1.1-path-a-new-tab-search-navigation-fix-check, --v0.1.1-path-a-new-tab-search-navigation-fix-check  Validate v0.1.1 Path A new tab and search navigation fix (CI-safe)
  v0.1.1-path-a-supported-proxy-syntax-fix-check, --v0.1.1-path-a-supported-proxy-syntax-fix-check  Validate v0.1.1 Path A supported proxy syntax fix (CI-safe)
  v0.1.1-path-a-actual-navigation-dispatch-fix-check, --v0.1.1-path-a-actual-navigation-dispatch-fix-check  Validate v0.1.1 Path A actual navigation dispatch fix (CI-safe)
  v0.1.1-path-a-readiness-state-machine-fix-check, --v0.1.1-path-a-readiness-state-machine-fix-check  Validate v0.1.1 Path A readiness state machine fix (CI-safe)
  v0.1.1-path-a-browser-shell-navigation-fix-check, --v0.1.1-path-a-browser-shell-navigation-fix-check  Validate v0.1.1 Path A browser shell navigation fix (CI-safe)
  v0.1.1-path-a-search-refresh-submit-fix-check, --v0.1.1-path-a-search-refresh-submit-fix-check  Validate v0.1.1 Path A search refresh submit fix (CI-safe)
  v0.1.1-path-a-search-submit-fix-check, --v0.1.1-path-a-search-submit-fix-check  Validate v0.1.1 Path A search submit fix (CI-safe)
  v0.1.1-path-a-cef-socks-connectivity-fix-check, --v0.1.1-path-a-cef-socks-connectivity-fix-check  Validate v0.1.1 Path A CEF SOCKS connectivity fix (CI-safe)
  v0.1.1-path-a-appkit-unexpected-quit-fix-check, --v0.1.1-path-a-appkit-unexpected-quit-fix-check  Validate v0.1.1 Path A AppKit unexpected quit fix (CI-safe)
  v0.1.1-path-a-home-search-and-new-tab-fix-check, --v0.1.1-path-a-home-search-and-new-tab-fix-check  Validate v0.1.1 Path A home search and new tab fix (CI-safe)
  v0.1.1-path-a-home-search-new-tab-clipboard-fix-check, --v0.1.1-path-a-home-search-new-tab-clipboard-fix-check  Validate v0.1.1 Path A home search new tab clipboard fix (CI-safe)
  v0.1.1-path-a-release-upload-preflight-check, --v0.1.1-path-a-release-upload-preflight-check  Validate v0.1.1 Path A release upload preflight (CI-safe)
  v0.1.1-path-b-controlled-leak-and-release-validation-check, --v0.1.1-path-b-controlled-leak-and-release-validation-check  Validate v0.1.1 Path B controlled leak and release validation (CI-safe)
  v0.1.1-path-b-status-recovery-blocker-check, --v0.1.1-path-b-status-recovery-blocker-check  Validate v0.1.1 Path B status recovery blocker (CI-safe)
  v0.1.1-path-b-artifact-sha-check, --v0.1.1-path-b-artifact-sha-check  Validate v0.1.1 Path B artifact SHA supersession (CI-safe)
  v0.1.1-path-b-manual-leak-test-record-check, --v0.1.1-path-b-manual-leak-test-record-check  Validate v0.1.1 Path B manual leak-test record (CI-safe)
  v0.1.1-path-b-manual-leak-test-results-check, --v0.1.1-path-b-manual-leak-test-results-check  Validate v0.1.1 Path B manual leak-test results (partial, CI-safe)
  v0.1.1-path-a-github-release-post-upload-verification-check, --v0.1.1-path-a-github-release-post-upload-verification-check  Validate v0.1.1 GitHub Release post-upload verification (CI-safe)
  v0.1.2-private-alpha-readiness-batch-check, --v0.1.2-private-alpha-readiness-batch-check  Validate v0.1.2 private-alpha readiness batch (CI-safe)
  v0.1.2-path-a-github-release-app-check, --v0.1.2-path-a-github-release-app-check  Validate v0.1.2 Path A GitHub Release app docs/scripts (CI-safe)
  v0.1.3-path-a-github-release-app-check, --v0.1.3-path-a-github-release-app-check  Validate v0.1.3 Path A GitHub Release app docs/scripts (CI-safe)
  v0.1.3-lethe-home-internal-url-check, --v0.1.3-lethe-home-internal-url-check  Validate v0.1.3 lethe://home SECURE scheme + bounded docs (CI-safe)
  v0.1.4-macos-native-menu-bar-check, --v0.1.4-macos-native-menu-bar-check  Validate v0.1.4 native macOS menu bar (CI-safe)
  v0.1.4-ephemeral-profile-lifecycle-check, --v0.1.4-ephemeral-profile-lifecycle-check  Validate v0.1.4 disposable Chromium profile lifecycle (CI-safe)
  v0.1.1-path-a-github-release-app-plan, --v0.1.1-path-a-github-release-app-plan  Print v0.1.1 Path A release app build plan (no build)
  v0.1.2-path-a-github-release-app-plan, --v0.1.2-path-a-github-release-app-plan  Print v0.1.2 Path A release app build plan (no build)
  v0.1.3-path-a-github-release-app-plan, --v0.1.3-path-a-github-release-app-plan  Print v0.1.3 Path A release app build plan (no build)
  cef-navigation-policy-hooks-check, --cef-navigation-policy-hooks-check  Validate CEF navigation policy hooks scaffold (CI-safe)
  cef-download-permission-policy-check, --cef-download-permission-policy-check  Validate CEF download permission policy scaffold (CI-safe)
  cef-popup-window-policy-check, --cef-popup-window-policy-check  Validate CEF popup/new-window policy scaffold (CI-safe)
  cef-javascript-dialog-policy-check, --cef-javascript-dialog-policy-check  Validate CEF JavaScript dialog policy scaffold (CI-safe)
  cef-context-menu-policy-check, --cef-context-menu-policy-check  Validate CEF context menu policy scaffold (CI-safe)
  cef-devtools-policy-check, --cef-devtools-policy-check  Validate CEF DevTools/inspection policy scaffold (CI-safe)
  cef-clipboard-policy-check, --cef-clipboard-policy-check  Validate CEF clipboard policy scaffold (CI-safe)
  cef-file-dialog-policy-check, --cef-file-dialog-policy-check  Validate CEF file dialog policy scaffold (CI-safe)
  cef-permission-request-policy-check, --cef-permission-request-policy-check  Validate CEF permission request policy scaffold (CI-safe)
  cef-media-device-policy-check, --cef-media-device-policy-check  Validate CEF media device policy scaffold (CI-safe)
  cef-printing-policy-check, --cef-printing-policy-check  Validate CEF printing policy scaffold (CI-safe)
  cef-ssl-certificate-policy-check, --cef-ssl-certificate-policy-check  Validate CEF SSL/certificate policy scaffold (CI-safe)
  cef-request-resource-policy-check, --cef-request-resource-policy-check  Validate CEF request/resource policy scaffold (CI-safe)
  cef-cookie-policy-check, --cef-cookie-policy-check  Validate CEF cookie policy scaffold (CI-safe)
  cef-cache-storage-policy-check, --cef-cache-storage-policy-check  Validate CEF cache/storage policy scaffold (CI-safe)
  cef-service-worker-policy-check, --cef-service-worker-policy-check  Validate CEF service-worker policy scaffold (CI-safe)
  cef-extension-policy-check, --cef-extension-policy-check  Validate CEF extension policy scaffold (CI-safe)
  integration, --integration  Print local runtime integration report
  native, --native       Run native placeholder status dashboard
  ui, --ui           Run React UI dashboard (starts Vite dev server)
  all, --all         Run native dashboard excerpt, then UI dev server
  help, --help       Show this help

Examples:
  ./scripts/ltor-prototype.sh status
  ./scripts/ltor-prototype.sh check
  ./scripts/ltor-prototype.sh integration
  ./scripts/ltor-prototype.sh all

Reuses: run-local-demo.sh, run-local-cef-demo.sh, run-local-tor-demo.sh
See docs/local-demo.md
EOF
}

normalize_command() {
  case "$1" in
    status | --status)
      printf '%s\n' status
      ;;
    check | --check)
      printf '%s\n' check
      ;;
    storage | --storage)
      printf '%s\n' storage
      ;;
    fingerprint | --fingerprint)
      printf '%s\n' fingerprint
      ;;
    leak-check | --leak-check | leaks | --leaks)
      printf '%s\n' leak-check
      ;;
    threat-model | --threat-model | security | --security)
      printf '%s\n' threat-model
      ;;
    release-prep | --release-prep)
      printf '%s\n' release-prep
      ;;
    macos-packaging | --macos-packaging)
      printf '%s\n' macos-packaging
      ;;
    macos-public-release-signing-check | --macos-public-release-signing-check)
      printf '%s\n' macos-public-release-signing-check
      ;;
    package-macos-scaffold | --package-macos-scaffold)
      printf '%s\n' package-macos-scaffold
      ;;
    governance | --governance)
      printf '%s\n' governance
      ;;
    open-source-readiness-security-review-check | --open-source-readiness-security-review-check)
      printf '%s\n' open-source-readiness-security-review-check
      ;;
    open-source-readiness-docs-cleanup-check | --open-source-readiness-docs-cleanup-check)
      printf '%s\n' open-source-readiness-docs-cleanup-check
      ;;
    open-source-license-and-disclaimer-check | --open-source-license-and-disclaimer-check)
      printf '%s\n' open-source-license-and-disclaimer-check
      ;;
    open-source-ci-safety-audit-check | --open-source-ci-safety-audit-check)
      printf '%s\n' open-source-ci-safety-audit-check
      ;;
    open-source-public-repo-final-review-check | --open-source-public-repo-final-review-check)
      printf '%s\n' open-source-public-repo-final-review-check
      ;;
    alpha-hardening | --alpha-hardening)
      printf '%s\n' alpha-hardening
      ;;
    local-alpha-check | --local-alpha-check)
      printf '%s\n' local-alpha-check
      ;;
    local-alpha-plan | --local-alpha-plan)
      printf '%s\n' local-alpha-plan
      ;;
    local-alpha-detect | --local-alpha-detect)
      printf '%s\n' local-alpha-detect
      ;;
    local-macos-package-check | --local-macos-package-check)
      printf '%s\n' local-macos-package-check
      ;;
    local-cef-app-launcher-check | --local-cef-app-launcher-check)
      printf '%s\n' local-cef-app-launcher-check
      ;;
    brand-icons-check | --brand-icons-check)
      printf '%s\n' brand-icons-check
      ;;
    generate-brand-icons | --generate-brand-icons)
      printf '%s\n' generate-brand-icons
      ;;
    local-macos-package-plan | --local-macos-package-plan)
      printf '%s\n' local-macos-package-plan
      ;;
    build-local-macos-app | --build-local-macos-app)
      printf '%s\n' build-local-macos-app
      ;;
    zip-local-macos-app | --zip-local-macos-app)
      printf '%s\n' zip-local-macos-app
      ;;
    clean-local-macos-package | --clean-local-macos-package)
      printf '%s\n' clean-local-macos-package
      ;;
    private-alpha-release-check | --private-alpha-release-check)
      printf '%s\n' private-alpha-release-check
      ;;
    private-alpha-artifact-check | --private-alpha-artifact-check)
      printf '%s\n' private-alpha-artifact-check
      ;;
    private-alpha-artifact-plan | --private-alpha-artifact-plan)
      printf '%s\n' private-alpha-artifact-plan
      ;;
    build-private-alpha-artifact | --build-private-alpha-artifact)
      printf '%s\n' build-private-alpha-artifact
      ;;
    private-alpha-release-notes | --private-alpha-release-notes)
      printf '%s\n' private-alpha-release-notes
      ;;
    private-alpha-artifact-checklist | --private-alpha-artifact-checklist)
      printf '%s\n' private-alpha-artifact-checklist
      ;;
    private-alpha-validation-report | --private-alpha-validation-report)
      printf '%s\n' private-alpha-validation-report
      ;;
    tor-supervision-plan-check | --tor-supervision-plan-check)
      printf '%s\n' tor-supervision-plan-check
      ;;
    tor-binary-detection-check | --tor-binary-detection-check)
      printf '%s\n' tor-binary-detection-check
      ;;
    tor-runtime-local-binary-detection-check | --tor-runtime-local-binary-detection-check)
      printf '%s\n' tor-runtime-local-binary-detection-check
      ;;
    tor-runtime-opt-in-process-supervision-check | --tor-runtime-opt-in-process-supervision-check)
      printf '%s\n' tor-runtime-opt-in-process-supervision-check
      ;;
    tor-runtime-readiness-from-local-process-check | --tor-runtime-readiness-from-local-process-check)
      printf '%s\n' tor-runtime-readiness-from-local-process-check
      ;;
    tor-runtime-opt-in-launch-execution-gate-check | --tor-runtime-opt-in-launch-execution-gate-check)
      printf '%s\n' tor-runtime-opt-in-launch-execution-gate-check
      ;;
    tor-runtime-manual-launch-dry-run-report-check | --tor-runtime-manual-launch-dry-run-report-check)
      printf '%s\n' tor-runtime-manual-launch-dry-run-report-check
      ;;
    tor-runtime-manual-launch-opt-in-wire-up-check | --tor-runtime-manual-launch-opt-in-wire-up-check)
      printf '%s\n' tor-runtime-manual-launch-opt-in-wire-up-check
      ;;
    tor-runtime-private-alpha-launch-plan-review-check | --tor-runtime-private-alpha-launch-plan-review-check)
      printf '%s\n' tor-runtime-private-alpha-launch-plan-review-check
      ;;
    tor-runtime-private-alpha-local-execution-design-check | --tor-runtime-private-alpha-local-execution-design-check)
      printf '%s\n' tor-runtime-private-alpha-local-execution-design-check
      ;;
    tor-runtime-private-alpha-local-execution-gate-check | --tor-runtime-private-alpha-local-execution-gate-check)
      printf '%s\n' tor-runtime-private-alpha-local-execution-gate-check
      ;;
    tor-runtime-private-alpha-local-spawn-dry-run-check | --tor-runtime-private-alpha-local-spawn-dry-run-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-dry-run-check
      ;;
    tor-runtime-private-alpha-local-spawn-opt-in-implementation-check | --tor-runtime-private-alpha-local-spawn-opt-in-implementation-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-opt-in-implementation-check
      ;;
    tor-runtime-private-alpha-local-spawn-manual-command-check | --tor-runtime-private-alpha-local-spawn-manual-command-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-manual-command-check
      ;;
    tor-runtime-private-alpha-local-spawn-manual-command-review-check | --tor-runtime-private-alpha-local-spawn-manual-command-review-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-manual-command-review-check
      ;;
    tor-runtime-private-alpha-local-spawn-preflight-checks-check | --tor-runtime-private-alpha-local-spawn-preflight-checks-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-preflight-checks-check
      ;;
    tor-runtime-private-alpha-local-spawn-live-guard-review-check | --tor-runtime-private-alpha-local-spawn-live-guard-review-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-live-guard-review-check
      ;;
    tor-runtime-private-alpha-local-spawn-final-manual-review-check | --tor-runtime-private-alpha-local-spawn-final-manual-review-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-final-manual-review-check
      ;;
    tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check | --tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check
      ;;
    tor-runtime-private-alpha-local-spawn-live-code-review-check | --tor-runtime-private-alpha-local-spawn-live-code-review-check)
      printf '%s\n' tor-runtime-private-alpha-local-spawn-live-code-review-check
      ;;
    tor-runtime-private-alpha-live-spawn-planning-check | --tor-runtime-private-alpha-live-spawn-planning-check)
      printf '%s\n' tor-runtime-private-alpha-live-spawn-planning-check
      ;;
    tor-runtime-private-alpha-live-spawn-implementation-gate-check | --tor-runtime-private-alpha-live-spawn-implementation-gate-check)
      printf '%s\n' tor-runtime-private-alpha-live-spawn-implementation-gate-check
      ;;
    tor-runtime-private-alpha-local-process-spawn-opt-in-check | --tor-runtime-private-alpha-local-process-spawn-opt-in-check)
      printf '%s\n' tor-runtime-private-alpha-local-process-spawn-opt-in-check
      ;;
    tor-runtime-private-alpha-process-handle-lifecycle-check | --tor-runtime-private-alpha-process-handle-lifecycle-check)
      printf '%s\n' tor-runtime-private-alpha-process-handle-lifecycle-check
      ;;
    tor-runtime-private-alpha-stdout-stderr-capture-check | --tor-runtime-private-alpha-stdout-stderr-capture-check)
      printf '%s\n' tor-runtime-private-alpha-stdout-stderr-capture-check
      ;;
    tor-runtime-private-alpha-bootstrap-progress-parser-check | --tor-runtime-private-alpha-bootstrap-progress-parser-check)
      printf '%s\n' tor-runtime-private-alpha-bootstrap-progress-parser-check
      ;;
    tor-runtime-private-alpha-readiness-from-bootstrap-check | --tor-runtime-private-alpha-readiness-from-bootstrap-check)
      printf '%s\n' tor-runtime-private-alpha-readiness-from-bootstrap-check
      ;;
    tor-runtime-private-alpha-shutdown-cleanup-check | --tor-runtime-private-alpha-shutdown-cleanup-check)
      printf '%s\n' tor-runtime-private-alpha-shutdown-cleanup-check
      ;;
    tor-runtime-private-alpha-live-launch-manual-validation-check | --tor-runtime-private-alpha-live-launch-manual-validation-check)
      printf '%s\n' tor-runtime-private-alpha-live-launch-manual-validation-check
      ;;
    tor-runtime-private-alpha-live-spawn-execution-opt-in-check | --tor-runtime-private-alpha-live-spawn-execution-opt-in-check)
      printf '%s\n' tor-runtime-private-alpha-live-spawn-execution-opt-in-check
      ;;
    tor-runtime-private-alpha-live-spawn-execution-implementation-check | --tor-runtime-private-alpha-live-spawn-execution-implementation-check)
      printf '%s\n' tor-runtime-private-alpha-live-spawn-execution-implementation-check
      ;;
    tor-runtime-private-alpha-live-process-handle-capture-check | --tor-runtime-private-alpha-live-process-handle-capture-check)
      printf '%s\n' tor-runtime-private-alpha-live-process-handle-capture-check
      ;;
    tor-runtime-private-alpha-live-output-capture-check | --tor-runtime-private-alpha-live-output-capture-check)
      printf '%s\n' tor-runtime-private-alpha-live-output-capture-check
      ;;
    tor-runtime-private-alpha-live-bootstrap-readiness-check | --tor-runtime-private-alpha-live-bootstrap-readiness-check)
      printf '%s\n' tor-runtime-private-alpha-live-bootstrap-readiness-check
      ;;
    tor-runtime-private-alpha-live-shutdown-cleanup-check | --tor-runtime-private-alpha-live-shutdown-cleanup-check)
      printf '%s\n' tor-runtime-private-alpha-live-shutdown-cleanup-check
      ;;
    tor-bootstrap-readiness-check | --tor-bootstrap-readiness-check)
      printf '%s\n' tor-bootstrap-readiness-check
      ;;
    cef-tor-proxy-settings-check | --cef-tor-proxy-settings-check)
      printf '%s\n' cef-tor-proxy-settings-check
      ;;
    tor-readiness-gated-runtime-check | --tor-readiness-gated-runtime-check)
      printf '%s\n' tor-readiness-gated-runtime-check
      ;;
    tor-runtime-opt-in-local-launch-check | --tor-runtime-opt-in-local-launch-check)
      printf '%s\n' tor-runtime-opt-in-local-launch-check
      ;;
    tor-runtime-opt-in-launch-command-check | --tor-runtime-opt-in-launch-command-check)
      printf '%s\n' tor-runtime-opt-in-launch-command-check
      ;;
    tor-runtime-manual-validation-plan-check | --tor-runtime-manual-validation-plan-check)
      printf '%s\n' tor-runtime-manual-validation-plan-check
      ;;
    tor-runtime-readiness-status-check | --tor-runtime-readiness-status-check)
      printf '%s\n' tor-runtime-readiness-status-check
      ;;
    cef-proxy-apply-readiness-guard-check | --cef-proxy-apply-readiness-guard-check)
      printf '%s\n' cef-proxy-apply-readiness-guard-check
      ;;
    cef-proxy-apply-dry-run-report-check | --cef-proxy-apply-dry-run-report-check)
      printf '%s\n' cef-proxy-apply-dry-run-report-check
      ;;
    cef-proxy-apply-opt-in-manual-path-check | --cef-proxy-apply-opt-in-manual-path-check)
      printf '%s\n' cef-proxy-apply-opt-in-manual-path-check
      ;;
    cef-tor-proxy-apply-gated-live-readiness-check | --cef-tor-proxy-apply-gated-live-readiness-check)
      printf '%s\n' cef-tor-proxy-apply-gated-live-readiness-check
      ;;
    cef-external-browsing-tor-gated-unlock-check | --cef-external-browsing-tor-gated-unlock-check)
      printf '%s\n' cef-external-browsing-tor-gated-unlock-check
      ;;
    private-alpha-tor-browsing-smoke-test-check | --private-alpha-tor-browsing-smoke-test-check)
      printf '%s\n' private-alpha-tor-browsing-smoke-test-check
      ;;
    private-alpha-network-leak-manual-validation-check | --private-alpha-network-leak-manual-validation-check)
      printf '%s\n' private-alpha-network-leak-manual-validation-check
      ;;
    private-alpha-tor-runtime-safety-review-check | --private-alpha-tor-runtime-safety-review-check)
      printf '%s\n' private-alpha-tor-runtime-safety-review-check
      ;;
    macos-private-alpha-tor-enabled-package-check | --macos-private-alpha-tor-enabled-package-check)
      printf '%s\n' macos-private-alpha-tor-enabled-package-check
      ;;
    private-alpha-local-package-manual-validation-check | --private-alpha-local-package-manual-validation-check)
      printf '%s\n' private-alpha-local-package-manual-validation-check
      ;;
    private-alpha-usage-docs-check | --private-alpha-usage-docs-check)
      printf '%s\n' private-alpha-usage-docs-check
      ;;
    private-alpha-release-readiness-review-check | --private-alpha-release-readiness-review-check)
      printf '%s\n' private-alpha-release-readiness-review-check
      ;;
    private-alpha-distribution-blockers-check | --private-alpha-distribution-blockers-check)
      printf '%s\n' private-alpha-distribution-blockers-check
      ;;
    private-alpha-final-review-notes-check | --private-alpha-final-review-notes-check)
      printf '%s\n' private-alpha-final-review-notes-check
      ;;
    private-alpha-local-package-runbook-check | --private-alpha-local-package-runbook-check)
      printf '%s\n' private-alpha-local-package-runbook-check
      ;;
    private-alpha-local-package-validation-results-check | --private-alpha-local-package-validation-results-check)
      printf '%s\n' private-alpha-local-package-validation-results-check
      ;;
    private-alpha-local-package-first-run-notes-check | --private-alpha-local-package-first-run-notes-check)
      printf '%s\n' private-alpha-local-package-first-run-notes-check
      ;;
    private-alpha-local-app-confirmation-check | --private-alpha-local-app-confirmation-check)
      printf '%s\n' private-alpha-local-app-confirmation-check
      ;;
    private-alpha-manual-run-attempt-check | --private-alpha-manual-run-attempt-check)
      printf '%s\n' private-alpha-manual-run-attempt-check
      ;;
    private-alpha-manual-run-results-check | --private-alpha-manual-run-results-check)
      printf '%s\n' private-alpha-manual-run-results-check
      ;;
    private-alpha-local-env-setup-guide-check | --private-alpha-local-env-setup-guide-check)
      printf '%s\n' private-alpha-local-env-setup-guide-check
      ;;
    private-alpha-local-env-validation-results-check | --private-alpha-local-env-validation-results-check)
      printf '%s\n' private-alpha-local-env-validation-results-check
      ;;
    private-alpha-local-cef-env-wire-up-check | --private-alpha-local-cef-env-wire-up-check)
      printf '%s\n' private-alpha-local-cef-env-wire-up-check
      ;;
    private-alpha-local-tor-env-wire-up-check | --private-alpha-local-tor-env-wire-up-check)
      printf '%s\n' private-alpha-local-tor-env-wire-up-check
      ;;
    private-alpha-local-env-recheck-check | --private-alpha-local-env-recheck-check)
      printf '%s\n' private-alpha-local-env-recheck-check
      ;;
    private-alpha-local-env-blocker-resolution-plan-check | --private-alpha-local-env-blocker-resolution-plan-check)
      printf '%s\n' private-alpha-local-env-blocker-resolution-plan-check
      ;;
    private-alpha-local-env-blocker-follow-up-check | --private-alpha-local-env-blocker-follow-up-check)
      printf '%s\n' private-alpha-local-env-blocker-follow-up-check
      ;;
    private-alpha-local-prereq-install-notes-check | --private-alpha-local-prereq-install-notes-check)
      printf '%s\n' private-alpha-local-prereq-install-notes-check
      ;;
    private-alpha-local-prereq-blocked-record-check | --private-alpha-local-prereq-blocked-record-check)
      printf '%s\n' private-alpha-local-prereq-blocked-record-check
      ;;
    private-alpha-local-prereq-local-setup-guide-check | --private-alpha-local-prereq-local-setup-guide-check)
      printf '%s\n' private-alpha-local-prereq-local-setup-guide-check
      ;;
    private-alpha-local-prereq-setup-status-record-check | --private-alpha-local-prereq-setup-status-record-check)
      printf '%s\n' private-alpha-local-prereq-setup-status-record-check
      ;;
    private-alpha-local-prereq-manual-action-checklist-check | --private-alpha-local-prereq-manual-action-checklist-check)
      printf '%s\n' private-alpha-local-prereq-manual-action-checklist-check
      ;;
    private-alpha-local-prereq-action-status-record-check | --private-alpha-local-prereq-action-status-record-check)
      printf '%s\n' private-alpha-local-prereq-action-status-record-check
      ;;
    private-alpha-local-prereq-final-blocked-summary-check | --private-alpha-local-prereq-final-blocked-summary-check)
      printf '%s\n' private-alpha-local-prereq-final-blocked-summary-check
      ;;
    private-alpha-local-prereq-recheck-check | --private-alpha-local-prereq-recheck-check)
      printf '%s\n' private-alpha-local-prereq-recheck-check
      ;;
    private-alpha-local-app-run-retry-check | --private-alpha-local-app-run-retry-check)
      printf '%s\n' private-alpha-local-app-run-retry-check
      ;;
    private-alpha-app-run-retry-keychain-failure-record-check | --private-alpha-app-run-retry-keychain-failure-record-check)
      printf '%s\n' private-alpha-app-run-retry-keychain-failure-record-check
      ;;
    cef-keychain-safe-storage-avoidance-check | --cef-keychain-safe-storage-avoidance-check)
      printf '%s\n' cef-keychain-safe-storage-avoidance-check
      ;;
    private-alpha-app-run-retry-after-keychain-avoidance-check | --private-alpha-app-run-retry-after-keychain-avoidance-check)
      printf '%s\n' private-alpha-app-run-retry-after-keychain-avoidance-check
      ;;
    private-alpha-local-first-window-confirmation-check | --private-alpha-local-first-window-confirmation-check)
      printf '%s\n' private-alpha-local-first-window-confirmation-check
      ;;
    private-alpha-manual-close-path-plan-check | --private-alpha-manual-close-path-plan-check)
      printf '%s\n' private-alpha-manual-close-path-plan-check
      ;;
    private-alpha-attended-manual-close-run-check | --private-alpha-attended-manual-close-run-check)
      printf '%s\n' private-alpha-attended-manual-close-run-check
      ;;
    private-alpha-local-first-window-confirmation-summary-check | --private-alpha-local-first-window-confirmation-summary-check)
      printf '%s\n' private-alpha-local-first-window-confirmation-summary-check
      ;;
    private-alpha-tor-launch-readiness-review-check | --private-alpha-tor-launch-readiness-review-check)
      printf '%s\n' private-alpha-tor-launch-readiness-review-check
      ;;
    private-alpha-tor-launch-manual-opt-in-plan-check | --private-alpha-tor-launch-manual-opt-in-plan-check)
      printf '%s\n' private-alpha-tor-launch-manual-opt-in-plan-check
      ;;
    private-alpha-tor-launch-manual-opt-in-attempt-check | --private-alpha-tor-launch-manual-opt-in-attempt-check)
      printf '%s\n' private-alpha-tor-launch-manual-opt-in-attempt-check
      ;;
    private-alpha-tor-launch-opt-in-gate-hardening-check | --private-alpha-tor-launch-opt-in-gate-hardening-check)
      printf '%s\n' private-alpha-tor-launch-opt-in-gate-hardening-check
      ;;
    private-alpha-tor-launch-gated-live-attempt-check | --private-alpha-tor-launch-gated-live-attempt-check)
      printf '%s\n' private-alpha-tor-launch-gated-live-attempt-check
      ;;
    private-alpha-tor-launch-live-attempt-record-check | --private-alpha-tor-launch-live-attempt-record-check)
      printf '%s\n' private-alpha-tor-launch-live-attempt-record-check
      ;;
    private-alpha-tor-launch-minimal-success-record-check | --private-alpha-tor-launch-minimal-success-record-check)
      printf '%s\n' private-alpha-tor-launch-minimal-success-record-check
      ;;
    private-alpha-tor-bootstrap-readiness-plan-check | --private-alpha-tor-bootstrap-readiness-plan-check)
      printf '%s\n' private-alpha-tor-bootstrap-readiness-plan-check
      ;;
    private-alpha-tor-daemon-lifecycle-scaffold-check | --private-alpha-tor-daemon-lifecycle-scaffold-check)
      printf '%s\n' private-alpha-tor-daemon-lifecycle-scaffold-check
      ;;
    private-alpha-tor-bootstrap-manual-attempt-plan-check | --private-alpha-tor-bootstrap-manual-attempt-plan-check)
      printf '%s\n' private-alpha-tor-bootstrap-manual-attempt-plan-check
      ;;
    private-alpha-tor-bootstrap-output-capture-scaffold-check | --private-alpha-tor-bootstrap-output-capture-scaffold-check)
      printf '%s\n' private-alpha-tor-bootstrap-output-capture-scaffold-check
      ;;
    private-alpha-tor-daemon-shutdown-cleanup-scaffold-check | --private-alpha-tor-daemon-shutdown-cleanup-scaffold-check)
      printf '%s\n' private-alpha-tor-daemon-shutdown-cleanup-scaffold-check
      ;;
    private-alpha-tor-bootstrap-attempt-harness-scaffold-check | --private-alpha-tor-bootstrap-attempt-harness-scaffold-check)
      printf '%s\n' private-alpha-tor-bootstrap-attempt-harness-scaffold-check
      ;;
    private-alpha-tor-bootstrap-harness-manual-run-plan-check | --private-alpha-tor-bootstrap-harness-manual-run-plan-check)
      printf '%s\n' private-alpha-tor-bootstrap-harness-manual-run-plan-check
      ;;
    private-alpha-tor-bootstrap-live-enable-scaffold-check | --private-alpha-tor-bootstrap-live-enable-scaffold-check)
      printf '%s\n' private-alpha-tor-bootstrap-live-enable-scaffold-check
      ;;
    private-alpha-tor-bootstrap-manual-run-record-check | --private-alpha-tor-bootstrap-manual-run-record-check)
      printf '%s\n' private-alpha-tor-bootstrap-manual-run-record-check
      ;;
    private-alpha-tor-bootstrap-manual-run-record-2-check | --private-alpha-tor-bootstrap-manual-run-record-2-check)
      printf '%s\n' private-alpha-tor-bootstrap-manual-run-record-2-check
      ;;
    private-alpha-tor-bootstrap-live-run-command-scaffold-check | --private-alpha-tor-bootstrap-live-run-command-scaffold-check)
      printf '%s\n' private-alpha-tor-bootstrap-live-run-command-scaffold-check
      ;;
    private-alpha-tor-bootstrap-live-run-execution-scaffold-check | --private-alpha-tor-bootstrap-live-run-execution-scaffold-check)
      printf '%s\n' private-alpha-tor-bootstrap-live-run-execution-scaffold-check
      ;;
    private-alpha-tor-bootstrap-observe-failure-record-check | --private-alpha-tor-bootstrap-observe-failure-record-check)
      printf '%s\n' private-alpha-tor-bootstrap-observe-failure-record-check
      ;;
    private-alpha-tor-bootstrap-observation-batch-check | --private-alpha-tor-bootstrap-observation-batch-check)
      printf '%s\n' private-alpha-tor-bootstrap-observation-batch-check
      ;;
    private-alpha-tor-bootstrap-manual-run-record-3-template-check | --private-alpha-tor-bootstrap-manual-run-record-3-template-check)
      printf '%s\n' private-alpha-tor-bootstrap-manual-run-record-3-template-check
      ;;
    private-alpha-tor-bootstrap-manual-run-record-3-check | --private-alpha-tor-bootstrap-manual-run-record-3-check)
      printf '%s\n' private-alpha-tor-bootstrap-manual-run-record-3-check
      ;;
    private-alpha-tor-socks-readiness-batch-check | --private-alpha-tor-socks-readiness-batch-check)
      printf '%s\n' private-alpha-tor-socks-readiness-batch-check
      ;;
    private-alpha-tor-socks-readiness-record-template-check | --private-alpha-tor-socks-readiness-record-template-check)
      printf '%s\n' private-alpha-tor-socks-readiness-record-template-check
      ;;
    private-alpha-tor-socks-readiness-record-check | --private-alpha-tor-socks-readiness-record-check)
      printf '%s\n' private-alpha-tor-socks-readiness-record-check
      ;;
    private-alpha-cef-tor-proxy-gated-readiness-batch-check | --private-alpha-cef-tor-proxy-gated-readiness-batch-check)
      printf '%s\n' private-alpha-cef-tor-proxy-gated-readiness-batch-check
      ;;
    private-alpha-cef-tor-proxy-record-template-check | --private-alpha-cef-tor-proxy-record-template-check)
      printf '%s\n' private-alpha-cef-tor-proxy-record-template-check
      ;;
    private-alpha-cef-tor-proxy-readiness-record-check | --private-alpha-cef-tor-proxy-readiness-record-check)
      printf '%s\n' private-alpha-cef-tor-proxy-readiness-record-check
      ;;
    private-alpha-local-app-tor-proxy-smoke-batch-check | --private-alpha-local-app-tor-proxy-smoke-batch-check)
      printf '%s\n' private-alpha-local-app-tor-proxy-smoke-batch-check
      ;;
    private-alpha-local-app-tor-proxy-smoke-record-template-check | --private-alpha-local-app-tor-proxy-smoke-record-template-check)
      printf '%s\n' private-alpha-local-app-tor-proxy-smoke-record-template-check
      ;;
    private-alpha-local-app-tor-proxy-smoke-record-check | --private-alpha-local-app-tor-proxy-smoke-record-check)
      printf '%s\n' private-alpha-local-app-tor-proxy-smoke-record-check
      ;;
    private-alpha-standalone-packaging-warning-batch-check | --private-alpha-standalone-packaging-warning-batch-check)
      printf '%s\n' private-alpha-standalone-packaging-warning-batch-check
      ;;
    private-alpha-local-release-candidate-build-batch-check | --private-alpha-local-release-candidate-build-batch-check)
      printf '%s\n' private-alpha-local-release-candidate-build-batch-check
      ;;
    private-alpha-local-release-candidate-build-record-template-check | --private-alpha-local-release-candidate-build-record-template-check)
      printf '%s\n' private-alpha-local-release-candidate-build-record-template-check
      ;;
    private-alpha-local-release-candidate-build-record-check | --private-alpha-local-release-candidate-build-record-check)
      printf '%s\n' private-alpha-local-release-candidate-build-record-check
      ;;
    private-alpha-release-safety-audit-batch-check | --private-alpha-release-safety-audit-batch-check)
      printf '%s\n' private-alpha-release-safety-audit-batch-check
      ;;
    private-alpha-release-artifact-boundaries-check | --private-alpha-release-artifact-boundaries-check)
      printf '%s\n' private-alpha-release-artifact-boundaries-check
      ;;
    lethe-browser-public-identity-check | --lethe-browser-public-identity-check)
      printf '%s\n' lethe-browser-public-identity-check
      ;;
    lethe-browser-brand-assets-check | --lethe-browser-brand-assets-check)
      printf '%s\n' lethe-browser-brand-assets-check
      ;;
    lethe-browser-release-branding-final-pass-check | --lethe-browser-release-branding-final-pass-check)
      printf '%s\n' lethe-browser-release-branding-final-pass-check
      ;;
    open-source-public-release-readiness-final-pass-check | --open-source-public-release-readiness-final-pass-check)
      printf '%s\n' open-source-public-release-readiness-final-pass-check
      ;;
    private-alpha-github-release-draft-checklist-check | --private-alpha-github-release-draft-checklist-check)
      printf '%s\n' private-alpha-github-release-draft-checklist-check
      ;;
    repo-public-visibility-preflight-check | --repo-public-visibility-preflight-check)
      printf '%s\n' repo-public-visibility-preflight-check
      ;;
    private-alpha-morning-release-readiness-review-check | --private-alpha-morning-release-readiness-review-check)
      printf '%s\n' private-alpha-morning-release-readiness-review-check
      ;;
    v0.1.1-path-a-github-release-app-check | --v0.1.1-path-a-github-release-app-check)
      printf '%s\n' v0.1.1-path-a-github-release-app-check
      ;;
    v0.1.1-path-a-packaged-runtime-crash-fix-check | --v0.1.1-path-a-packaged-runtime-crash-fix-check)
      printf '%s\n' v0.1.1-path-a-packaged-runtime-crash-fix-check
      ;;
    v0.1.1-path-a-release-blocker-fix-check | --v0.1.1-path-a-release-blocker-fix-check)
      printf '%s\n' v0.1.1-path-a-release-blocker-fix-check
      ;;
    v0.1.1-path-a-tor-routed-browsing-unlock-check | --v0.1.1-path-a-tor-routed-browsing-unlock-check)
      printf '%s\n' v0.1.1-path-a-tor-routed-browsing-unlock-check
      ;;
    v0.1.1-path-a-cef-proxy-pending-fix-check | --v0.1.1-path-a-cef-proxy-pending-fix-check)
      printf '%s\n' v0.1.1-path-a-cef-proxy-pending-fix-check
      ;;
    v0.1.1-path-a-proxy-connection-failed-fix-check | --v0.1.1-path-a-proxy-connection-failed-fix-check)
      printf '%s\n' v0.1.1-path-a-proxy-connection-failed-fix-check
      ;;
    v0.1.1-path-a-new-tab-search-navigation-fix-check | --v0.1.1-path-a-new-tab-search-navigation-fix-check)
      printf '%s\n' v0.1.1-path-a-new-tab-search-navigation-fix-check
      ;;
    v0.1.1-path-a-supported-proxy-syntax-fix-check | --v0.1.1-path-a-supported-proxy-syntax-fix-check)
      printf '%s\n' v0.1.1-path-a-supported-proxy-syntax-fix-check
      ;;
    v0.1.1-path-a-actual-navigation-dispatch-fix-check | --v0.1.1-path-a-actual-navigation-dispatch-fix-check)
      printf '%s\n' v0.1.1-path-a-actual-navigation-dispatch-fix-check
      ;;
    v0.1.1-path-a-readiness-state-machine-fix-check | --v0.1.1-path-a-readiness-state-machine-fix-check)
      printf '%s\n' v0.1.1-path-a-readiness-state-machine-fix-check
      ;;
    v0.1.1-path-a-browser-shell-navigation-fix-check | --v0.1.1-path-a-browser-shell-navigation-fix-check)
      printf '%s\n' v0.1.1-path-a-browser-shell-navigation-fix-check
      ;;
    v0.1.1-path-a-search-refresh-submit-fix-check | --v0.1.1-path-a-search-refresh-submit-fix-check)
      printf '%s\n' v0.1.1-path-a-search-refresh-submit-fix-check
      ;;
    v0.1.1-path-a-search-submit-fix-check | --v0.1.1-path-a-search-submit-fix-check)
      printf '%s\n' v0.1.1-path-a-search-submit-fix-check
      ;;
    v0.1.1-path-a-cef-socks-connectivity-fix-check | --v0.1.1-path-a-cef-socks-connectivity-fix-check)
      printf '%s\n' v0.1.1-path-a-cef-socks-connectivity-fix-check
      ;;
    v0.1.1-path-a-appkit-unexpected-quit-fix-check | --v0.1.1-path-a-appkit-unexpected-quit-fix-check)
      printf '%s\n' v0.1.1-path-a-appkit-unexpected-quit-fix-check
      ;;
    v0.1.1-path-a-home-search-and-new-tab-fix-check | --v0.1.1-path-a-home-search-and-new-tab-fix-check)
      printf '%s\n' v0.1.1-path-a-home-search-and-new-tab-fix-check
      ;;
    v0.1.1-path-a-home-search-new-tab-clipboard-fix-check | --v0.1.1-path-a-home-search-new-tab-clipboard-fix-check)
      printf '%s\n' v0.1.1-path-a-home-search-new-tab-clipboard-fix-check
      ;;
    v0.1.1-path-a-release-upload-preflight-check | --v0.1.1-path-a-release-upload-preflight-check)
      printf '%s\n' v0.1.1-path-a-release-upload-preflight-check
      ;;
    v0.1.1-path-b-controlled-leak-and-release-validation-check | --v0.1.1-path-b-controlled-leak-and-release-validation-check)
      printf '%s\n' v0.1.1-path-b-controlled-leak-and-release-validation-check
      ;;
    v0.1.1-path-b-status-recovery-blocker-check | --v0.1.1-path-b-status-recovery-blocker-check)
      printf '%s\n' v0.1.1-path-b-status-recovery-blocker-check
      ;;
    v0.1.1-path-b-artifact-sha-check | --v0.1.1-path-b-artifact-sha-check)
      printf '%s\n' v0.1.1-path-b-artifact-sha-check
      ;;
    v0.1.1-path-b-manual-leak-test-record-check | --v0.1.1-path-b-manual-leak-test-record-check)
      printf '%s\n' v0.1.1-path-b-manual-leak-test-record-check
      ;;
    v0.1.1-path-b-manual-leak-test-results-check | --v0.1.1-path-b-manual-leak-test-results-check)
      printf '%s\n' v0.1.1-path-b-manual-leak-test-results-check
      ;;
    v0.1.1-path-a-github-release-post-upload-verification-check | --v0.1.1-path-a-github-release-post-upload-verification-check)
      printf '%s\n' v0.1.1-path-a-github-release-post-upload-verification-check
      ;;
    v0.1.2-private-alpha-readiness-batch-check | --v0.1.2-private-alpha-readiness-batch-check)
      printf '%s\n' v0.1.2-private-alpha-readiness-batch-check
      ;;
    v0.1.2-path-a-github-release-app-check | --v0.1.2-path-a-github-release-app-check)
      printf '%s\n' v0.1.2-path-a-github-release-app-check
      ;;
    v0.1.3-path-a-github-release-app-check | --v0.1.3-path-a-github-release-app-check)
      printf '%s\n' v0.1.3-path-a-github-release-app-check
      ;;
    v0.1.3-lethe-home-internal-url-check | --v0.1.3-lethe-home-internal-url-check)
      printf '%s\n' v0.1.3-lethe-home-internal-url-check
      ;;
    v0.1.4-macos-native-menu-bar-check | --v0.1.4-macos-native-menu-bar-check)
      printf '%s\n' v0.1.4-macos-native-menu-bar-check
      ;;
    v0.1.4-ephemeral-profile-lifecycle-check | --v0.1.4-ephemeral-profile-lifecycle-check)
      printf '%s\n' v0.1.4-ephemeral-profile-lifecycle-check
      ;;
    v0.1.1-path-a-github-release-app-plan | --v0.1.1-path-a-github-release-app-plan)
      printf '%s\n' v0.1.1-path-a-github-release-app-plan
      ;;
    v0.1.2-path-a-github-release-app-plan | --v0.1.2-path-a-github-release-app-plan)
      printf '%s\n' v0.1.2-path-a-github-release-app-plan
      ;;
    v0.1.3-path-a-github-release-app-plan | --v0.1.3-path-a-github-release-app-plan)
      printf '%s\n' v0.1.3-path-a-github-release-app-plan
      ;;
    cef-navigation-policy-hooks-check | --cef-navigation-policy-hooks-check)
      printf '%s\n' cef-navigation-policy-hooks-check
      ;;
    cef-download-permission-policy-check | --cef-download-permission-policy-check)
      printf '%s\n' cef-download-permission-policy-check
      ;;
    cef-popup-window-policy-check | --cef-popup-window-policy-check)
      printf '%s\n' cef-popup-window-policy-check
      ;;
    cef-javascript-dialog-policy-check | --cef-javascript-dialog-policy-check)
      printf '%s\n' cef-javascript-dialog-policy-check
      ;;
    cef-context-menu-policy-check | --cef-context-menu-policy-check)
      printf '%s\n' cef-context-menu-policy-check
      ;;
    cef-devtools-policy-check | --cef-devtools-policy-check)
      printf '%s\n' cef-devtools-policy-check
      ;;
    cef-clipboard-policy-check | --cef-clipboard-policy-check)
      printf '%s\n' cef-clipboard-policy-check
      ;;
    cef-file-dialog-policy-check | --cef-file-dialog-policy-check)
      printf '%s\n' cef-file-dialog-policy-check
      ;;
    cef-permission-request-policy-check | --cef-permission-request-policy-check)
      printf '%s\n' cef-permission-request-policy-check
      ;;
    cef-media-device-policy-check | --cef-media-device-policy-check)
      printf '%s\n' cef-media-device-policy-check
      ;;
    cef-printing-policy-check | --cef-printing-policy-check)
      printf '%s\n' cef-printing-policy-check
      ;;
    cef-ssl-certificate-policy-check | --cef-ssl-certificate-policy-check)
      printf '%s\n' cef-ssl-certificate-policy-check
      ;;
    cef-request-resource-policy-check | --cef-request-resource-policy-check)
      printf '%s\n' cef-request-resource-policy-check
      ;;
    cef-cookie-policy-check | --cef-cookie-policy-check)
      printf '%s\n' cef-cookie-policy-check
      ;;
    cef-cache-storage-policy-check | --cef-cache-storage-policy-check)
      printf '%s\n' cef-cache-storage-policy-check
      ;;
    cef-service-worker-policy-check | --cef-service-worker-policy-check)
      printf '%s\n' cef-service-worker-policy-check
      ;;
    cef-extension-policy-check | --cef-extension-policy-check)
      printf '%s\n' cef-extension-policy-check
      ;;
    integration | --integration)
      printf '%s\n' integration
      ;;
    native | --native)
      printf '%s\n' native
      ;;
    ui | --ui)
      printf '%s\n' ui
      ;;
    all | --all)
      printf '%s\n' all
      ;;
    help | --help | -h)
      printf '%s\n' help
      ;;
    *)
      return 1
      ;;
  esac
}

COMMAND=""

if [ "$#" -eq 0 ]; then
  COMMAND="status"
else
  if ! COMMAND="$(normalize_command "$1")"; then
    echo "error: unknown command: $1" >&2
    usage >&2
    exit 1
  fi
fi

run_check() {
  FAILED=0

  run_step() {
    name="$1"
    shift

    echo ""
    echo "============================================================"
    echo "$name"
    echo "============================================================"
    if "$@"; then
      echo "PASSED: $name"
    else
      echo "FAILED: $name" >&2
      FAILED=1
    fi
  }

  echo "L.T.O.R prototype check (CI-safe dry-runs)"
  echo "Repository: $ROOT"
  echo "No CEF SDK, Tor spawn, backend, or database required."
  echo "This does not start the UI dev server."

  run_step "Local demo prerequisites" "$ROOT/scripts/run-local-demo.sh" --check-only
  run_step "Local CEF runtime dry-run" "$ROOT/scripts/run-local-cef-demo.sh" --check-only
  run_step "Local Tor runtime dry-run" "$ROOT/scripts/run-local-tor-demo.sh" --check-only
  run_step "Storage isolation dry-run" "$ROOT/scripts/run-local-storage-demo.sh" --check-only
  run_step "Fingerprint runtime preferences dry-run" "$ROOT/scripts/run-local-fingerprint-demo.sh" --check-only
  run_step "Runtime leak validation dry-run" "$ROOT/scripts/run-runtime-leak-validation.sh" --check-only
  run_step "Alpha security threat model" "$ROOT/scripts/check-security-threat-model.sh"
  run_step "Prototype release prep" "$ROOT/scripts/check-prototype-release-prep.sh"
  run_step "macOS packaging scaffold" "$ROOT/scripts/check-macos-packaging-scaffold.sh"
  run_step "macOS public-release signing" "$ROOT/scripts/check-macos-public-release-signing.sh"
  run_step "Open-source governance" "$ROOT/scripts/check-open-source-governance.sh"
  run_step "Open-source readiness security review" "$ROOT/scripts/check-open-source-readiness-security-review.sh"
  run_step "Open-source readiness docs cleanup" "$ROOT/scripts/check-open-source-readiness-docs-cleanup.sh"
  run_step "Open-source license and disclaimer" "$ROOT/scripts/check-open-source-license-and-disclaimer.sh"
  run_step "Open-source CI safety audit" "$ROOT/scripts/check-open-source-ci-safety-audit.sh"
  run_step "Open-source public repo final review" "$ROOT/scripts/check-open-source-public-repo-final-review.sh"
  run_step "Alpha hardening checklist" "$ROOT/scripts/check-alpha-hardening-checklist.sh"
  run_step "Local alpha runtime validation" "$ROOT/scripts/run-local-alpha-runtime-validation.sh" --check-only
  run_step "Local macOS alpha package" "$ROOT/scripts/build-local-macos-alpha-package.sh" --check-only
  run_step "Local CEF app launcher package" "$ROOT/scripts/check-local-cef-app-launcher-package.sh"
  run_step "Brand icon assets" "$ROOT/scripts/check-brand-icon-assets.sh"
  run_step "Private alpha release prep" "$ROOT/scripts/check-private-alpha-release-prep.sh"
  run_step "Private alpha release artifact" "$ROOT/scripts/check-private-alpha-artifact.sh"
  run_step "Tor runtime supervision plan" "$ROOT/scripts/check-tor-runtime-supervision-plan.sh"
  run_step "Runtime integration report" "$ROOT/scripts/run-local-runtime-integration.sh" --check-only

  echo ""
  if [ "$FAILED" -ne 0 ]; then
    echo "One or more prototype checks failed." >&2
    exit 1
  fi

  echo "All prototype checks passed."
  echo "Run dashboards: ./scripts/ltor-prototype.sh all"
  echo "Full CI validation: ./scripts/check-all.sh"
}

case "$COMMAND" in
  status)
    ltor_print_prototype_status "$ROOT"
    ;;
  check)
    run_check
    ;;
  storage)
    exec "$ROOT/scripts/run-local-storage-demo.sh" --summary
    ;;
  fingerprint)
    exec "$ROOT/scripts/run-local-fingerprint-demo.sh" --summary
    ;;
  leak-check)
    exec "$ROOT/scripts/run-runtime-leak-validation.sh" --summary
    ;;
  threat-model)
    sed -n '1,80p' "$ROOT/docs/security-threat-model-alpha.md"
    echo ""
    echo "Full document: docs/security-threat-model-alpha.md"
    echo "Validate: ./scripts/check-security-threat-model.sh"
    ;;
  release-prep)
    sed -n '1,90p' "$ROOT/docs/prototype-release-prep.md"
    echo ""
    echo "Full document: docs/prototype-release-prep.md"
    echo "Validate: ./scripts/check-prototype-release-prep.sh"
    ;;
  macos-packaging)
    exec "$ROOT/scripts/check-macos-packaging-scaffold.sh"
    ;;
  macos-public-release-signing-check)
    exec "$ROOT/scripts/check-macos-public-release-signing.sh"
    ;;
  package-macos-scaffold)
    exec "$ROOT/scripts/package-macos-scaffold.sh"
    ;;
  governance)
    exec "$ROOT/scripts/check-open-source-governance.sh"
    ;;
  open-source-readiness-security-review-check)
    exec "$ROOT/scripts/check-open-source-readiness-security-review.sh"
    ;;
  open-source-readiness-docs-cleanup-check)
    exec "$ROOT/scripts/check-open-source-readiness-docs-cleanup.sh"
    ;;
  open-source-license-and-disclaimer-check)
    exec "$ROOT/scripts/check-open-source-license-and-disclaimer.sh"
    ;;
  open-source-ci-safety-audit-check)
    exec "$ROOT/scripts/check-open-source-ci-safety-audit.sh"
    ;;
  open-source-public-repo-final-review-check)
    exec "$ROOT/scripts/check-open-source-public-repo-final-review.sh"
    ;;
  alpha-hardening)
    exec "$ROOT/scripts/check-alpha-hardening-checklist.sh"
    ;;
  local-alpha-check)
    exec "$ROOT/scripts/run-local-alpha-runtime-validation.sh" --check-only
    ;;
  local-alpha-plan)
    exec "$ROOT/scripts/run-local-alpha-runtime-validation.sh" --manual-plan
    ;;
  local-alpha-detect)
    exec "$ROOT/scripts/run-local-alpha-runtime-validation.sh" --detect
    ;;
  local-macos-package-check)
    exec "$ROOT/scripts/build-local-macos-alpha-package.sh" --check-only
    ;;
  local-cef-app-launcher-check)
    exec "$ROOT/scripts/check-local-cef-app-launcher-package.sh"
    ;;
  brand-icons-check)
    exec "$ROOT/scripts/check-brand-icon-assets.sh"
    ;;
  generate-brand-icons)
    exec "$ROOT/scripts/generate-brand-icon-assets.sh"
    ;;
  local-macos-package-plan)
    exec "$ROOT/scripts/build-local-macos-alpha-package.sh" --plan
    ;;
  build-local-macos-app)
    exec "$ROOT/scripts/build-local-macos-alpha-package.sh" --build-app
    ;;
  zip-local-macos-app)
    exec "$ROOT/scripts/build-local-macos-alpha-package.sh" --zip
    ;;
  clean-local-macos-package)
    exec "$ROOT/scripts/build-local-macos-alpha-package.sh" --clean
    ;;
  private-alpha-release-check)
    exec "$ROOT/scripts/check-private-alpha-release-prep.sh"
    ;;
  private-alpha-artifact-check)
    exec "$ROOT/scripts/check-private-alpha-artifact.sh"
    ;;
  private-alpha-artifact-plan)
    exec "$ROOT/scripts/build-private-alpha-artifact.sh" --plan
    ;;
  build-private-alpha-artifact)
    exec "$ROOT/scripts/build-private-alpha-artifact.sh" --build
    ;;
  private-alpha-release-notes)
    template="$ROOT/docs/templates/private-alpha-release-notes.md"
    if [ ! -f "$template" ]; then
      echo "error: missing release notes template: $template" >&2
      exit 1
    fi
    echo "$template"
    echo ""
    echo "Private alpha release notes template — copy and customize for manual private GitHub Release."
    echo "Does not guarantee anonymity. Not production ready. Not signed. Not notarized."
    ;;
  private-alpha-artifact-checklist)
    template="$ROOT/docs/templates/private-alpha-artifact-checklist.md"
    if [ ! -f "$template" ]; then
      echo "error: missing artifact checklist template: $template" >&2
      exit 1
    fi
    echo "$template"
    echo ""
    echo "Private alpha artifact checklist — complete before manual upload to private GitHub Release."
    echo "No automated upload. No tags created by repo scripts."
    ;;
  private-alpha-validation-report)
    template="$ROOT/docs/templates/private-alpha-validation-report.md"
    if [ ! -f "$template" ]; then
      echo "error: missing private alpha validation report template: $template" >&2
      exit 1
    fi
    echo "$template"
    echo ""
    echo "Manual bundled CEF private-alpha validation report — copy and fill after manual terminal launch."
    echo "Does not guarantee anonymity. Not production ready. Deny Chromium Safe Storage if prompted."
    ;;
  tor-supervision-plan-check)
    exec "$ROOT/scripts/check-tor-runtime-supervision-plan.sh"
    ;;
  tor-binary-detection-check)
    exec "$ROOT/scripts/check-tor-runtime-supervision-plan.sh"
    ;;
  tor-runtime-local-binary-detection-check)
    exec "$ROOT/scripts/check-tor-runtime-local-binary-detection.sh"
    ;;
  tor-runtime-opt-in-process-supervision-check)
    exec "$ROOT/scripts/check-tor-runtime-opt-in-process-supervision.sh"
    ;;
  tor-runtime-readiness-from-local-process-check)
    exec "$ROOT/scripts/check-tor-runtime-readiness-from-local-process.sh"
    ;;
  tor-runtime-opt-in-launch-execution-gate-check)
    exec "$ROOT/scripts/check-tor-runtime-opt-in-launch-execution-gate.sh"
    ;;
  tor-runtime-manual-launch-dry-run-report-check)
    exec "$ROOT/scripts/check-tor-runtime-manual-launch-dry-run-report.sh"
    ;;
  tor-runtime-manual-launch-opt-in-wire-up-check)
    exec "$ROOT/scripts/check-tor-runtime-manual-launch-opt-in-wire-up.sh"
    ;;
  tor-runtime-private-alpha-launch-plan-review-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-launch-plan-review.sh"
    ;;
  tor-runtime-private-alpha-local-execution-design-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-execution-design.sh"
    ;;
  tor-runtime-private-alpha-local-execution-gate-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-execution-gate.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-dry-run-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-dry-run.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-opt-in-implementation-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-opt-in-implementation.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-manual-command-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-manual-command.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-manual-command-review-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-manual-command-review.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-preflight-checks-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-preflight-checks.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-live-guard-review-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-live-guard-review.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-final-manual-review-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-final-manual-review.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-actual-opt-in-scaffold.sh"
    ;;
  tor-runtime-private-alpha-local-spawn-live-code-review-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-spawn-live-code-review.sh"
    ;;
  tor-runtime-private-alpha-live-spawn-planning-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-spawn-planning.sh"
    ;;
  tor-runtime-private-alpha-live-spawn-implementation-gate-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-spawn-implementation-gate.sh"
    ;;
  tor-runtime-private-alpha-local-process-spawn-opt-in-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-local-process-spawn-opt-in.sh"
    ;;
  tor-runtime-private-alpha-process-handle-lifecycle-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-process-handle-lifecycle.sh"
    ;;
  tor-runtime-private-alpha-stdout-stderr-capture-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-stdout-stderr-capture.sh"
    ;;
  tor-runtime-private-alpha-bootstrap-progress-parser-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-bootstrap-progress-parser.sh"
    ;;
  tor-runtime-private-alpha-readiness-from-bootstrap-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-readiness-from-bootstrap.sh"
    ;;
  tor-runtime-private-alpha-shutdown-cleanup-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-shutdown-cleanup.sh"
    ;;
  tor-runtime-private-alpha-live-launch-manual-validation-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-launch-manual-validation.sh"
    ;;
  tor-runtime-private-alpha-live-spawn-execution-opt-in-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-spawn-execution-opt-in.sh"
    ;;
  tor-runtime-private-alpha-live-spawn-execution-implementation-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-spawn-execution-implementation.sh"
    ;;
  tor-runtime-private-alpha-live-process-handle-capture-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-process-handle-capture.sh"
    ;;
  tor-runtime-private-alpha-live-output-capture-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-output-capture.sh"
    ;;
  tor-runtime-private-alpha-live-bootstrap-readiness-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-bootstrap-readiness.sh"
    ;;
  tor-runtime-private-alpha-live-shutdown-cleanup-check)
    exec "$ROOT/scripts/check-tor-runtime-private-alpha-live-shutdown-cleanup.sh"
    ;;
  tor-bootstrap-readiness-check)
    exec "$ROOT/scripts/check-tor-runtime-supervision-plan.sh"
    ;;
  cef-tor-proxy-settings-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  tor-readiness-gated-runtime-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  tor-runtime-opt-in-local-launch-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  tor-runtime-opt-in-launch-command-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  tor-runtime-manual-validation-plan-check)
    exec "$ROOT/scripts/check-tor-runtime-manual-validation-plan.sh"
    ;;
  tor-runtime-readiness-status-check)
    exec "$ROOT/scripts/check-tor-runtime-readiness-status.sh"
    ;;
  cef-proxy-apply-readiness-guard-check)
    exec "$ROOT/scripts/check-cef-proxy-apply-readiness-guard.sh"
    ;;
  cef-proxy-apply-dry-run-report-check)
    exec "$ROOT/scripts/check-cef-proxy-apply-dry-run-report.sh"
    ;;
  cef-proxy-apply-opt-in-manual-path-check)
    exec "$ROOT/scripts/check-cef-proxy-apply-opt-in-manual-path.sh"
    ;;
  cef-tor-proxy-apply-gated-live-readiness-check)
    exec "$ROOT/scripts/check-cef-tor-proxy-apply-gated-live-readiness.sh"
    ;;
  cef-external-browsing-tor-gated-unlock-check)
    exec "$ROOT/scripts/check-cef-external-browsing-tor-gated-unlock.sh"
    ;;
  private-alpha-tor-browsing-smoke-test-check)
    exec "$ROOT/scripts/check-private-alpha-tor-browsing-smoke-test.sh"
    ;;
  private-alpha-network-leak-manual-validation-check)
    exec "$ROOT/scripts/check-private-alpha-network-leak-manual-validation.sh"
    ;;
  private-alpha-tor-runtime-safety-review-check)
    exec "$ROOT/scripts/check-private-alpha-tor-runtime-safety-review.sh"
    ;;
  macos-private-alpha-tor-enabled-package-check)
    exec "$ROOT/scripts/check-macos-private-alpha-tor-enabled-package.sh"
    ;;
  private-alpha-local-package-manual-validation-check)
    exec "$ROOT/scripts/check-private-alpha-local-package-manual-validation.sh"
    ;;
  private-alpha-usage-docs-check)
    exec "$ROOT/scripts/check-private-alpha-usage-docs.sh"
    ;;
  private-alpha-release-readiness-review-check)
    exec "$ROOT/scripts/check-private-alpha-release-readiness-review.sh"
    ;;
  private-alpha-distribution-blockers-check)
    exec "$ROOT/scripts/check-private-alpha-distribution-blockers.sh"
    ;;
  private-alpha-final-review-notes-check)
    exec "$ROOT/scripts/check-private-alpha-final-review-notes.sh"
    ;;
  private-alpha-local-package-runbook-check)
    exec "$ROOT/scripts/check-private-alpha-local-package-runbook.sh"
    ;;
  private-alpha-local-package-validation-results-check)
    exec "$ROOT/scripts/check-private-alpha-local-package-validation-results.sh"
    ;;
  private-alpha-local-package-first-run-notes-check)
    exec "$ROOT/scripts/check-private-alpha-local-package-first-run-notes.sh"
    ;;
  private-alpha-local-app-confirmation-check)
    exec "$ROOT/scripts/check-private-alpha-local-app-confirmation.sh"
    ;;
  private-alpha-manual-run-attempt-check)
    exec "$ROOT/scripts/check-private-alpha-manual-run-attempt.sh"
    ;;
  private-alpha-manual-run-results-check)
    exec "$ROOT/scripts/check-private-alpha-manual-run-results.sh"
    ;;
  private-alpha-local-env-setup-guide-check)
    exec "$ROOT/scripts/check-private-alpha-local-env-setup-guide.sh"
    ;;
  private-alpha-local-env-validation-results-check)
    exec "$ROOT/scripts/check-private-alpha-local-env-validation-results.sh"
    ;;
  private-alpha-local-cef-env-wire-up-check)
    exec "$ROOT/scripts/check-private-alpha-local-cef-env-wire-up.sh"
    ;;
  private-alpha-local-tor-env-wire-up-check)
    exec "$ROOT/scripts/check-private-alpha-local-tor-env-wire-up.sh"
    ;;
  private-alpha-local-env-recheck-check)
    exec "$ROOT/scripts/check-private-alpha-local-env-recheck.sh"
    ;;
  private-alpha-local-env-blocker-resolution-plan-check)
    exec "$ROOT/scripts/check-private-alpha-local-env-blocker-resolution-plan.sh"
    ;;
  private-alpha-local-env-blocker-follow-up-check)
    exec "$ROOT/scripts/check-private-alpha-local-env-blocker-follow-up.sh"
    ;;
  private-alpha-local-prereq-install-notes-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-install-notes.sh"
    ;;
  private-alpha-local-prereq-blocked-record-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-blocked-record.sh"
    ;;
  private-alpha-local-prereq-local-setup-guide-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-local-setup-guide.sh"
    ;;
  private-alpha-local-prereq-setup-status-record-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-setup-status-record.sh"
    ;;
  private-alpha-local-prereq-manual-action-checklist-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-manual-action-checklist.sh"
    ;;
  private-alpha-local-prereq-action-status-record-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-action-status-record.sh"
    ;;
  private-alpha-local-prereq-final-blocked-summary-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-final-blocked-summary.sh"
    ;;
  private-alpha-local-prereq-recheck-check)
    exec "$ROOT/scripts/check-private-alpha-local-prereq-recheck.sh"
    ;;
  private-alpha-local-app-run-retry-check)
    exec "$ROOT/scripts/check-private-alpha-local-app-run-retry.sh"
    ;;
  private-alpha-app-run-retry-keychain-failure-record-check)
    exec "$ROOT/scripts/check-private-alpha-app-run-retry-keychain-failure-record.sh"
    ;;
  cef-keychain-safe-storage-avoidance-check)
    exec "$ROOT/scripts/check-cef-keychain-safe-storage-avoidance.sh"
    ;;
  private-alpha-app-run-retry-after-keychain-avoidance-check)
    exec "$ROOT/scripts/check-private-alpha-app-run-retry-after-keychain-avoidance.sh"
    ;;
  private-alpha-local-first-window-confirmation-check)
    exec "$ROOT/scripts/check-private-alpha-local-first-window-confirmation.sh"
    ;;
  private-alpha-manual-close-path-plan-check)
    exec "$ROOT/scripts/check-private-alpha-manual-close-path-plan.sh"
    ;;
  private-alpha-attended-manual-close-run-check)
    exec "$ROOT/scripts/check-private-alpha-attended-manual-close-run.sh"
    ;;
  private-alpha-local-first-window-confirmation-summary-check)
    exec "$ROOT/scripts/check-private-alpha-local-first-window-confirmation-summary.sh"
    ;;
  private-alpha-tor-launch-readiness-review-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-readiness-review.sh"
    ;;
  private-alpha-tor-launch-manual-opt-in-plan-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-manual-opt-in-plan.sh"
    ;;
  private-alpha-tor-launch-manual-opt-in-attempt-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-manual-opt-in-attempt.sh"
    ;;
  private-alpha-tor-launch-opt-in-gate-hardening-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-opt-in-gate-hardening.sh"
    ;;
  private-alpha-tor-launch-gated-live-attempt-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-gated-live-attempt.sh"
    ;;
  private-alpha-tor-launch-live-attempt-record-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-live-attempt-record.sh"
    ;;
  private-alpha-tor-launch-minimal-success-record-check)
    exec "$ROOT/scripts/check-private-alpha-tor-launch-minimal-success-record.sh"
    ;;
  private-alpha-tor-bootstrap-readiness-plan-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-readiness-plan.sh"
    ;;
  private-alpha-tor-daemon-lifecycle-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-daemon-lifecycle-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-manual-attempt-plan-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-attempt-plan.sh"
    ;;
  private-alpha-tor-bootstrap-output-capture-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-output-capture-scaffold.sh"
    ;;
  private-alpha-tor-daemon-shutdown-cleanup-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-daemon-shutdown-cleanup-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-attempt-harness-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-attempt-harness-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-harness-manual-run-plan-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-harness-manual-run-plan.sh"
    ;;
  private-alpha-tor-bootstrap-live-enable-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-live-enable-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-manual-run-record-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-run-record.sh"
    ;;
  private-alpha-tor-bootstrap-manual-run-record-2-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-run-record-2.sh"
    ;;
  private-alpha-tor-bootstrap-live-run-command-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-live-run-command-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-live-run-execution-scaffold-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-live-run-execution-scaffold.sh"
    ;;
  private-alpha-tor-bootstrap-observe-failure-record-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-observe-failure-record.sh"
    ;;
  private-alpha-tor-bootstrap-observation-batch-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-observation-batch.sh"
    ;;
  private-alpha-tor-bootstrap-manual-run-record-3-template-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-run-record-3-template.sh"
    ;;
  private-alpha-tor-bootstrap-manual-run-record-3-check)
    exec "$ROOT/scripts/check-private-alpha-tor-bootstrap-manual-run-record-3.sh"
    ;;
  private-alpha-tor-socks-readiness-batch-check)
    exec "$ROOT/scripts/check-private-alpha-tor-socks-readiness-batch.sh"
    ;;
  private-alpha-tor-socks-readiness-record-template-check)
    exec "$ROOT/scripts/check-private-alpha-tor-socks-readiness-record-template.sh"
    ;;
  private-alpha-tor-socks-readiness-record-check)
    exec "$ROOT/scripts/check-private-alpha-tor-socks-readiness-record.sh"
    ;;
  private-alpha-cef-tor-proxy-gated-readiness-batch-check)
    exec "$ROOT/scripts/check-private-alpha-cef-tor-proxy-gated-readiness-batch.sh"
    ;;
  private-alpha-cef-tor-proxy-record-template-check)
    exec "$ROOT/scripts/check-private-alpha-cef-tor-proxy-record-template.sh"
    ;;
  private-alpha-cef-tor-proxy-readiness-record-check)
    exec "$ROOT/scripts/check-private-alpha-cef-tor-proxy-readiness-record.sh"
    ;;
  private-alpha-local-app-tor-proxy-smoke-batch-check)
    exec "$ROOT/scripts/check-private-alpha-local-app-tor-proxy-smoke-batch.sh"
    ;;
  private-alpha-local-app-tor-proxy-smoke-record-template-check)
    exec "$ROOT/scripts/check-private-alpha-local-app-tor-proxy-smoke-record-template.sh"
    ;;
  private-alpha-local-app-tor-proxy-smoke-record-check)
    exec "$ROOT/scripts/check-private-alpha-local-app-tor-proxy-smoke-record.sh"
    ;;
  private-alpha-standalone-packaging-warning-batch-check)
    exec "$ROOT/scripts/check-private-alpha-standalone-packaging-warning-batch.sh"
    ;;
  private-alpha-local-release-candidate-build-batch-check)
    exec "$ROOT/scripts/check-private-alpha-local-release-candidate-build-batch.sh"
    ;;
  private-alpha-local-release-candidate-build-record-template-check)
    exec "$ROOT/scripts/check-private-alpha-local-release-candidate-build-record-template.sh"
    ;;
  private-alpha-local-release-candidate-build-record-check)
    exec "$ROOT/scripts/check-private-alpha-local-release-candidate-build-record.sh"
    ;;
  private-alpha-release-safety-audit-batch-check)
    exec "$ROOT/scripts/check-private-alpha-release-safety-audit-batch.sh"
    ;;
  private-alpha-release-artifact-boundaries-check)
    exec "$ROOT/scripts/check-private-alpha-release-artifact-boundaries.sh"
    ;;
  lethe-browser-public-identity-check)
    exec "$ROOT/scripts/check-lethe-browser-public-identity.sh"
    ;;
  lethe-browser-brand-assets-check)
    exec "$ROOT/scripts/check-lethe-browser-brand-assets.sh"
    ;;
  lethe-browser-release-branding-final-pass-check)
    exec "$ROOT/scripts/check-lethe-browser-release-branding-final-pass.sh"
    ;;
  open-source-public-release-readiness-final-pass-check)
    exec "$ROOT/scripts/check-open-source-public-release-readiness-final-pass.sh"
    ;;
  private-alpha-github-release-draft-checklist-check)
    exec "$ROOT/scripts/check-private-alpha-github-release-draft-checklist.sh"
    ;;
  repo-public-visibility-preflight-check)
    exec "$ROOT/scripts/check-repo-public-visibility-preflight.sh"
    ;;
  private-alpha-morning-release-readiness-review-check)
    exec "$ROOT/scripts/check-private-alpha-morning-release-readiness-review.sh"
    ;;
  v0.1.1-path-a-github-release-app-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-github-release-app.sh"
    ;;
  v0.1.1-path-a-packaged-runtime-crash-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-packaged-runtime-crash-fix.sh"
    ;;
  v0.1.1-path-a-release-blocker-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-release-blocker-fix.sh"
    ;;
  v0.1.1-path-a-tor-routed-browsing-unlock-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-tor-routed-browsing-unlock.sh"
    ;;
  v0.1.1-path-a-cef-proxy-pending-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-cef-proxy-pending-fix.sh"
    ;;
  v0.1.1-path-a-proxy-connection-failed-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-proxy-connection-failed-fix.sh"
    ;;
  v0.1.1-path-a-new-tab-search-navigation-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-new-tab-search-navigation-fix.sh"
    ;;
  v0.1.1-path-a-search-submit-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-search-submit-fix.sh"
    ;;
  v0.1.1-path-a-search-refresh-submit-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-search-refresh-submit-fix.sh"
    ;;
  v0.1.1-path-a-browser-shell-navigation-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-browser-shell-navigation-fix.sh"
    ;;
  v0.1.1-path-a-readiness-state-machine-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-readiness-state-machine-fix.sh"
    ;;
  v0.1.1-path-a-actual-navigation-dispatch-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-actual-navigation-dispatch-fix.sh"
    ;;
  v0.1.1-path-a-supported-proxy-syntax-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-supported-proxy-syntax-fix.sh"
    ;;
  v0.1.1-path-a-cef-socks-connectivity-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-cef-socks-connectivity-fix.sh"
    ;;
  v0.1.1-path-a-appkit-unexpected-quit-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-appkit-unexpected-quit-fix.sh"
    ;;
  v0.1.1-path-a-home-search-and-new-tab-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-home-search-and-new-tab-fix.sh"
    ;;
  v0.1.1-path-a-home-search-new-tab-clipboard-fix-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-home-search-new-tab-clipboard-fix.sh"
    ;;
  v0.1.1-path-a-release-upload-preflight-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-release-upload-preflight.sh"
    ;;
  v0.1.1-path-b-controlled-leak-and-release-validation-check)
    exec "$ROOT/scripts/check-v0.1.1-path-b-controlled-leak-and-release-validation.sh"
    ;;
  v0.1.1-path-b-status-recovery-blocker-check)
    exec "$ROOT/scripts/check-v0.1.1-path-b-status-recovery-blocker.sh"
    ;;
  v0.1.1-path-b-artifact-sha-check)
    exec "$ROOT/scripts/check-v0.1.1-path-b-artifact-sha.sh"
    ;;
  v0.1.1-path-b-manual-leak-test-record-check)
    exec "$ROOT/scripts/check-v0.1.1-path-b-manual-leak-test-record.sh"
    ;;
  v0.1.1-path-b-manual-leak-test-results-check)
    exec "$ROOT/scripts/check-v0.1.1-path-b-manual-leak-test-results.sh"
    ;;
  v0.1.1-path-a-github-release-post-upload-verification-check)
    exec "$ROOT/scripts/check-v0.1.1-path-a-github-release-post-upload-verification.sh"
    ;;
  v0.1.2-private-alpha-readiness-batch-check)
    exec "$ROOT/scripts/check-v0.1.2-private-alpha-readiness-batch.sh"
    ;;
  v0.1.2-path-a-github-release-app-check)
    exec "$ROOT/scripts/check-v0.1.2-path-a-github-release-app.sh"
    ;;
  v0.1.3-path-a-github-release-app-check)
    exec "$ROOT/scripts/check-v0.1.3-path-a-github-release-app.sh"
    ;;
  v0.1.3-lethe-home-internal-url-check)
    exec "$ROOT/scripts/check-v0.1.3-lethe-home-internal-url.sh"
    ;;
  v0.1.4-macos-native-menu-bar-check)
    exec "$ROOT/scripts/check-v0.1.4-macos-native-menu-bar.sh"
    ;;
  v0.1.4-ephemeral-profile-lifecycle-check)
    exec "$ROOT/scripts/check-v0.1.4-ephemeral-profile-lifecycle.sh"
    ;;
  v0.1.1-path-a-github-release-app-plan)
    exec "$ROOT/scripts/build-v0.1.1-path-a-release-app.sh" --plan
    ;;
  v0.1.2-path-a-github-release-app-plan)
    exec "$ROOT/scripts/build-v0.1.2-path-a-release-app.sh" --plan
    ;;
  v0.1.3-path-a-github-release-app-plan)
    exec "$ROOT/scripts/build-v0.1.3-path-a-release-app.sh" --plan
    ;;
  cef-navigation-policy-hooks-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-download-permission-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-popup-window-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-javascript-dialog-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-context-menu-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-devtools-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-clipboard-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-file-dialog-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-permission-request-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-media-device-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-printing-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-ssl-certificate-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-request-resource-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-cookie-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-cache-storage-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-service-worker-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  cef-extension-policy-check)
    exec "$ROOT/scripts/check-cef-runtime-scaffold.sh"
    ;;
  integration)
    exec "$ROOT/scripts/run-local-runtime-integration.sh" --summary
    ;;
  native)
    exec "$ROOT/scripts/run-local-demo.sh" --native
    ;;
  ui)
    exec "$ROOT/scripts/run-local-demo.sh" --ui
    ;;
  all)
    exec "$ROOT/scripts/run-local-demo.sh" --all
    ;;
  help)
    usage
    ;;
esac
