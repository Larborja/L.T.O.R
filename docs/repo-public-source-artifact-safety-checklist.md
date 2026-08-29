# Lethe Browser Repo-Public Source and Artifact Safety Checklist

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

This checklist documents **source-control and artifact safety boundaries** that must remain true before any future maintainer considers making the repository public. **This document does not make the repo public.**

## Status: Source/Artifact Safety Checklist PREPARED — Repo Private; No Artifacts Committed

| Rule | Status | Notes |
|------|--------|-------|
| Generated artifacts remain gitignored | **required** | `build/` paths in `.gitignore` |
| Local RC zip must not be committed | **required** | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| `.app` bundles must not be committed | **required** | e.g. `L.T.O.R.app` under `build/` |
| CEF SDK/framework files must not be committed | **required** | `third_party_local/cef/` gitignored |
| Tor binaries must not be committed | **required** | no tracked `tor` executables |
| Secrets/private keys/certificates must not be committed | **required** | no `.pem`, `.key`, `.p12`, provisioning profiles |
| Local developer paths | **minimize** | example paths in docs only; review before public |
| Internal `ltor` identifiers | **allowed** | historical/internal crate/script/env names |
| User-facing product identity | **Lethe Browser** | tagline and warnings in README/UI |

## Local RC Artifact (Reference)

| Field | Value |
|-------|-------|
| Path | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| Record | [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md) |
| SHA-256 (recorded) | `2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec` |
| Committed | **NO** |
| Signed/notarized | **NO** |

## Verification Commands (CI-Safe)

```sh
./scripts/check-private-alpha-release-artifact-boundaries.sh
./scripts/check-repo-public-visibility-preflight.sh
git check-ignore build/private-alpha-release-candidate/ || true
git ls-files | grep -E '(\.app/|private-alpha-release-candidate|Lethe-Browser-private-alpha.*\.zip|Chromium Embedded Framework|/tor$|\.pem$|\.key$|\.p12$)' || true
```

## Before Any Future Public Visibility Change

1. Re-run all checks above — must pass.
2. Review tracked files for personal paths, tokens, or keys.
3. Confirm [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md) gate #3 is explicitly approved.
4. Confirm warnings remain visible in README and release templates.
5. **Do not** claim anonymity, leak-proof behavior, or production readiness.

Validated by `./scripts/check-repo-public-visibility-preflight.sh` (checklist only; no visibility change).
