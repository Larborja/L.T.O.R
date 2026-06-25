#!/bin/sh
# Shared helpers for the L.T.O.R prototype app launcher.
# Source from scripts/*.sh after setting ROOT.

LTOR_PROJECT_VERSION="${LTOR_PROJECT_VERSION:-0.1.0}"

ltor_read_project_version() {
  root="$1"
  if [ -f "$root/Cargo.toml" ]; then
    version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
    if [ -n "$version" ]; then
      LTOR_PROJECT_VERSION="$version"
      export LTOR_PROJECT_VERSION
      return 0
    fi
  fi
  if [ -f "$root/CMakeLists.txt" ]; then
    version="$(sed -n 's/^project(ltor_browser VERSION \([^)]*\).*/\1/p' "$root/CMakeLists.txt" | head -n 1)"
    if [ -n "$version" ]; then
      LTOR_PROJECT_VERSION="$version"
      export LTOR_PROJECT_VERSION
    fi
  fi
}

ltor_print_prototype_status() {
  root="$1"
  ltor_read_project_version "$root"

  cat <<EOF
L.T.O.R prototype app launcher
Project: L.T.O.R v${LTOR_PROJECT_VERSION}
Repository: $root

Prototype state: visible dashboards and local dry-run demos
Experimental prototype — does not guarantee anonymity.

== Runtime (defaults) ==
  cef_runtime_active: false
  cef_runtime_launch: placeholder_only
  cef_first_window_attempt_available: false
  cef_start_page_source: about_blank
  cef_start_page_load_mode: placeholder_only
  tor_runtime_spawned: false
  tor_readiness_state: not_configured (default)
  storage_mode: ephemeral_session (best-effort cleanup only)
  fingerprint_mode: standard (preference scaffold; not complete protection)
  runtime_leak_validation: ci_static plan available (manual runtime checks documented)
  security_threat_model: docs/security-threat-model-alpha.md (CI-safe checker)
  prototype_release_prep: docs/prototype-release-prep.md (CI-safe checker)
  macos_packaging_scaffold: docs/macos-packaging-scaffold.md (CI-safe checker; local placeholder generator)
  open_source_governance: docs/open-source-governance.md (CI-safe checker)
  alpha_hardening_checklist: docs/alpha-hardening-checklist.md (CI-safe checker)
  local_alpha_runtime_validation: docs/local-alpha-runtime-validation.md (CI-safe checker; local manual plan)
  local_macos_alpha_package: docs/local-macos-alpha-package.md (CI-safe checker; local unsigned .app targets local CEF launcher path)
  local_cef_app_launcher_package: docs/local-macos-alpha-package.md#local-cef-launcher-path (CI-safe CEF launcher checker)
  brand_icon_assets: assets/brand/README.md (CI-safe checker; local PNG/.icns generation)
  private_alpha_release_prep: docs/private-alpha-release-prep.md (CI-safe checker; manual private release templates)
  private_alpha_release_artifact: docs/private-alpha-artifact-build.md (CI-safe checker; local artifact staging)
  cef_proxy_mode: tor_socks_planned (clearnet fallback disabled)
  browsing: locked until explicit local Tor readiness (can_browse false by default)
  backend_required: false
  database_required: false

== Available commands ==
  ./scripts/ltor-prototype.sh status   # this summary
  ./scripts/ltor-prototype.sh check    # CI-safe demo dry-runs
  ./scripts/ltor-prototype.sh integration  # runtime integration report
  ./scripts/ltor-prototype.sh native   # native status dashboard
  ./scripts/ltor-prototype.sh ui        # React UI dashboard (dev server)
  ./scripts/ltor-prototype.sh all       # native then UI demo

== Local demos ==
  local_demo: ./scripts/run-local-demo.sh
  local_cef_dry_run: ./scripts/run-local-cef-demo.sh --check-only
  local_cef_proxy_check: ./scripts/run-local-cef-demo.sh --proxy-check
  local_tor_dry_run: ./scripts/run-local-tor-demo.sh --check-only
  local_storage_dry_run: ./scripts/run-local-storage-demo.sh --check-only
  local_fingerprint_dry_run: ./scripts/run-local-fingerprint-demo.sh --check-only
  runtime_leak_validation: ./scripts/run-runtime-leak-validation.sh --check-only
  security_threat_model: ./scripts/check-security-threat-model.sh
  prototype_release_prep: ./scripts/check-prototype-release-prep.sh
  macos_packaging_scaffold: ./scripts/check-macos-packaging-scaffold.sh
  package_macos_scaffold: ./scripts/package-macos-scaffold.sh (local placeholder only)
  open_source_governance: ./scripts/check-open-source-governance.sh
  alpha_hardening_checklist: ./scripts/check-alpha-hardening-checklist.sh
  local_alpha_runtime_validation: ./scripts/run-local-alpha-runtime-validation.sh --check-only
  local_alpha_manual_plan: ./scripts/run-local-alpha-runtime-validation.sh --manual-plan
  local_alpha_detect: ./scripts/run-local-alpha-runtime-validation.sh --detect
  local_macos_package_check: ./scripts/build-local-macos-alpha-package.sh --check-only
  local_cef_app_launcher_check: ./scripts/check-local-cef-app-launcher-package.sh
  brand_icons_check: ./scripts/check-brand-icon-assets.sh
  generate_brand_icons: ./scripts/generate-brand-icon-assets.sh
  local_macos_package_plan: ./scripts/build-local-macos-alpha-package.sh --plan
  build_local_macos_app: ./scripts/build-local-macos-alpha-package.sh --build-app
  zip_local_macos_app: ./scripts/build-local-macos-alpha-package.sh --zip
  clean_local_macos_package: ./scripts/build-local-macos-alpha-package.sh --clean
  private_alpha_release_check: ./scripts/check-private-alpha-release-prep.sh
  private_alpha_artifact_check: ./scripts/check-private-alpha-artifact.sh
  private_alpha_artifact_plan: ./scripts/build-private-alpha-artifact.sh --plan
  build_private_alpha_artifact: ./scripts/build-private-alpha-artifact.sh --build
  clean_private_alpha_artifact: ./scripts/build-private-alpha-artifact.sh --clean
  private_alpha_release_notes: ./scripts/ltor-prototype.sh private-alpha-release-notes
  private_alpha_artifact_checklist: ./scripts/ltor-prototype.sh private-alpha-artifact-checklist
  tor_readiness_demo: ./scripts/run-local-tor-demo.sh --readiness
  runtime_integration: ./scripts/run-local-runtime-integration.sh --check-only
  full_validation: ./scripts/check-all.sh (UI + Rust + native placeholder)

== Not active yet ==
  Real CEF/Chromium browsing window
  Tor process spawn (planning scaffold only)
  Live automated leak tests (manual plan only)
  Packaged installer / GitHub Release binaries (local unsigned macOS alpha package targets local CEF path; no signed release)

Docs: docs/local-demo.md · assets/brand/README.md · docs/private-alpha-release-prep.md · docs/private-alpha-artifact-build.md · docs/local-macos-alpha-package.md · docs/local-alpha-runtime-validation.md · docs/alpha-hardening-checklist.md · docs/open-source-governance.md · docs/prototype-roadmap.md · docs/security-threat-model-alpha.md · docs/prototype-release-prep.md · docs/macos-packaging-scaffold.md
EOF
}
