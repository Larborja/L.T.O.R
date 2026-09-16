# macOS Release-Readiness Audit

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

**Audit only.** Does not guarantee anonymity. Not production ready. External leak tests are not claimed here.

## Audit metadata

| Field | Value |
|-------|-------|
| Worktree | `…/worktrees/ltor-browser-code/lethe-macos-relready` |
| Branch | `orch/macos-release-readiness-lethe-macos-relready` |
| Start SHA | `5316db0b711755d6b7ba14977dd3124c38baae66` (`main` at clone/audit) |
| Final SHA | `b520d8ba06a6e13d5b07776c36520cac3e68c0c6` |
| Scope | Post-private-alpha macOS release-readiness; safe local packaging improvements only |
| Push / upload / Apple submit | **Not performed** |

## Two packaging tracks (do not conflate)

| Track | Script | End-user CEF/Tor | Purpose |
|-------|--------|------------------|---------|
| **Path A private-alpha** | `scripts/build-v0.1.1-path-a-release-app.sh` | **Bundled inside `.app`** | Distributable unsigned/unnotarized private-alpha zip |
| **Local macOS alpha package** | `scripts/build-local-macos-alpha-package.sh` | **Not bundled by default** (builder env vars) | Developer/local unsigned scaffold |

Path A is the intended private-alpha release track. Local-alpha packaging remains a developer helper.

---

## Release-readiness matrix

| Area | Status | Notes |
|------|--------|-------|
| Mac application (Path A) | **COMPLETE** (engineering) | `Lethe Browser.app` layout, launcher, start page, Tor→SOCKS→CEF proxy readiness |
| CEF packaging (Path A artifact) | **COMPLETE** (engineering) | Framework + helpers copied from maintainer `LTOR_CEF_ROOT` into app at build |
| Tor packaging (Path A artifact) | **COMPLETE** (engineering) | `Contents/Resources/tor/tor` + libevent dylibs; ad-hoc sign of nested Tor |
| Runtime lookup (Path A end user) | **COMPLETE** | Bundle-relative; launcher sets `LTOR_TOR_BINARY` / CEF framework paths; no manual CEF/Tor download for ordinary users |
| Runtime lookup (builder / local-alpha) | **READY BUT OWNER ACTION** | Maintainer must supply `LTOR_CEF_ROOT` + `LTOR_TOR_BINARY` on the build Mac |
| Release build reproducibility | **IMPLEMENTATION REQUIRED** | Build still depends on local CEF/Tor prereq paths; pin/provenance recording exists but is not fully hermetic |
| App bundle structure | **COMPLETE** | Info.plist, icon, Frameworks, Resources, launcher present in Path A builder |
| Code signing (Developer ID) | **READY BUT OWNER ACTION** | Plan/fail-closed scaffolding in `docs/macos-public-release-signing.md`; unsigned until owner identity |
| Notarisation | **BLOCKED** | Requires Developer ID signing + owner Apple credentials / notarytool |
| Hardened runtime | **SCAFFOLDED (plan-only)** | `scripts/lib/macos-release-signing.sh` prints `--options runtime`; owner execute still required |
| Entitlements | **SCAFFOLDED** | `entitlements/lethe-*.entitlements.plist` + `docs/macos-public-release-signing.md` |
| Nested binary signing | **SCAFFOLDED (plan-only)** | Inside-out Developer ID order in public-release signing scripts; owner run still required |
| DMG packaging | **OPTIONAL POST-RELEASE** | ZIP only today |
| ZIP packaging | **COMPLETE** | Path A zip + SHA-256 in `RELEASE-MANIFEST.txt`; local-alpha zip now also writes `.sha256` sidecar (this branch) |
| GitHub Release packaging | **READY BUT OWNER ACTION** | Scripts/docs exist; upload remains human-gated; docs disagree on whether `9d73902d…` was uploaded (see below) |
| Smoke / CI-safe checks | **COMPLETE** (partial) | Large Path A check suite; no live Tor in CI by default |
| Cross-platform | **OPTIONAL POST-RELEASE** | macOS-first |

### Classification buckets

**A. Engineering work remaining**
- Hardened runtime + entitlements templates for future Developer ID signing
- Nested Framework/helper signing order playbook (scripted, owner-run)
- Hermetic/reproducible CEF+Tor provenance (hashes, version pins in release metadata)
- Resolve Path A vs Path B artifact-record / upload-status doc drift
- DMG optional later

**B. Apple signing / notarisation (owner)**
- Apple Developer account, certificates, notarisation submission
- Gatekeeper / quarantine UX after notarisation

**C. Distribution / GitHub Release (owner)**
- Confirm which zip SHA is the upload candidate
- Human-approved `create-v0.1.1-path-a-github-release.sh` (or successor) run
- Repo visibility decision remains separate

**D. Cross-platform**
- Windows/Linux packaging — post-macOS

**E. Nice-to-have**
- Auto-updater, broader smoke matrices, public branding final pass

---

## Product requirement: no manual Tor/CEF for ordinary users

| Audience | Manual Tor/CEF download + env vars required? |
|----------|-----------------------------------------------|
| **Path A packaged app end user** | **NO** — CEF + Tor are inside the app; launcher uses bundle paths |
| **Maintainer building Path A** | **YES** — must set `LTOR_CEF_ROOT` and `LTOR_TOR_BINARY` on the build machine |
| **Local-alpha package without bundling** | **YES** — developer-oriented; not the end-user release |

**Verdict for intended Lethe Path A release artifact:** ordinary users do **not** need to download Tor/CEF or edit env vars. Builders still do. That is acceptable for private-alpha if the distributed zip is Path A–built; it is **not** satisfied if only the local-alpha (unbundled) track is shipped.

---

## Security review (release-sensitive)

| Control | Status |
|---------|--------|
| Tor-required / clearnet fallback | Default deny (`clearnet_fallback_allowed: false`) |
| Proxy bypass | Disabled / `no_bypass_planned`; Path A uses `socks5://127.0.0.1:9050` |
| Host resolver rules | `MAP * ~NOTFOUND` with localhost/`127.0.0.1` exclude for SOCKS reachability |
| Browsing unlock | Gated on Tor ready + SOCKS ready + CEF proxy applied |
| Tor control port | Unused in Path A private-alpha policy |
| Failure-closed | Preserved (no intentional clearnet unlock on Tor failure) |
| Release vs private-alpha gates | Checks assert no upload/signing unless explicitly human-run |
| This branch’s code changes | Packaging metadata/checksum only — **no security control weakened** |

---

## Code signing / Gatekeeper / quarantine (honest)

- Path A artifacts are **unsigned** and **unnotarized**.
- Nested Tor may be **ad-hoc** signed (`codesign -s -`) for local load — not Gatekeeper/Developer ID.
- First-run Gatekeeper/quarantine warnings are expected until owner signs + notarises.
- No entitlements / hardened-runtime release configuration exists yet.

---

## GitHub Release readiness (doc drift)

- Engineering scripts: `scripts/create-v0.1.1-path-a-github-release.sh`, Path A checks, release notes templates.
- `docs/v0.1.1-path-a-local-artifact-record.md` still shows upload **not uploaded** / release **not created** for the rebuilt Path B-era candidate.
- `docs/v0.1.1-path-a-github-release-post-upload-verification.md` claims **VERIFIED** upload for zip SHA `9d73902d…`.
- **Owner action:** reconcile which statement is current before any further distribution.

---

## Changes implemented on this branch

1. **`scripts/build-local-macos-alpha-package.sh`**
   - `--plan` prints Version, Git short SHA, and explicit `local-alpha` release-mode wording.
   - `--zip` writes SHA-256 to stdout and `$ZIP_PATH.sha256` sidecar when `shasum` exists.
2. **`docs/macos-release-readiness-audit.md`** (this file)
   - Corrected matrix separating Path A (bundled) vs local-alpha (env-gated).
   - Records worker completion-contract gap (below).

No Apple credentials used. No push. No upload. No notarisation.

---

## Validation performed (supervisor acceptance)

| Check | Result |
|-------|--------|
| `bash -n scripts/build-local-macos-alpha-package.sh` | PASS |
| `./scripts/build-local-macos-alpha-package.sh --check-only` | PASS |
| `./scripts/build-local-macos-alpha-package.sh --plan` | PASS (shows Version/Git/Release mode) |
| `./scripts/check-v0.1.1-path-a-github-release-app.sh` | PASS (CI-safe; no upload) |
| Full `cargo test --workspace` | Deferred if cold toolchain; not required for shell-only delta |
| Security regression from this diff | **PASS** (checksum/plan/docs only) |

---

## Worker completion-contract gap (for orchestrator improvement)

Worker `lethe-macos-relready` (`opencode/nemotron-3.5-lightning-free`) exited **`EXIT:0` / COMPLETE** with:

- dirty worktree (modified script + untracked audit),
- **zero** `git add` / `git commit` invocations in the worker log,
- todo text claiming “git commit” marked done,
- handoff report claiming local commits while `FINAL SHA` equalled `START SHA`.

**Root cause (observed):** success was defined as “wrote handoff report + finished exploration/edits”, not “clean tree with local commit”. Prompt language required commits but was not enforced by the run wrapper or supervisor gate.

**Reusable contract improvement (recommended):**

1. Supervisor/`oc-supervisor` treat `WORKING TREE: DIRTY` + `exit 0` as **incomplete** unless task explicitly allows dirty.
2. Run-wrapper post-step: if `git status --porcelain` non-empty and task asked for commits → rewrite meta `state=INCOMPLETE` / non-zero exit.
3. Prompt completion checklist must include literal proof lines: `COMMIT_SHA=…` from `git rev-parse HEAD` after commit.
4. Persist OpenCode `--session` id in worker meta so Cursor can continue the **same** session (this worker had `session: null`).

---


## Public-release signing scaffolding

Stage A plan/dry-run scaffolding lives in:

- `docs/macos-public-release-signing.md` (modes, entitlements rationale, Product Owner steps)
- `scripts/macos-public-release-pipeline.sh` + `scripts/lib/macos-release-signing.sh`
- CI-safe check: `./scripts/check-macos-public-release-signing.sh`

No Apple credentials, notarisation submit, or upload are performed by this scaffolding.

## Owner action required

1. Apple Developer ID + notarisation (Path C).
2. Reconcile GitHub Release / artifact-record upload status for SHA `9d73902d…` vs “not uploaded”.
3. Confirm Path A/B final category after any further maintainer validation.
4. Keep distributing **Path A bundled** zips only if ordinary users must not install CEF/Tor manually.

## Engineering work remaining

1. Owner-run Developer ID execute + notarisation using `docs/macos-public-release-signing.md` (scaffolding present).
2. Confirm nested CEF/helper discover order on a real Path A `.app` before first public submit.
3. Stronger release provenance (CEF/Tor version + hash pins in every manifest).
4. Optional DMG.
5. Fix artifact-record drift between Path A local record and post-upload verification docs.

## Optional post-release

- Windows/Linux packaging
- Updater
- Broader automated smoke beyond CI-safe wiring checks
