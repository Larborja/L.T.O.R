# Visible Prototype Dashboard

L.T.O.R includes a **prototype status dashboard** in both the native placeholder shell and the React UI chrome. It explains what is wired, what is pending, and what is blocked — without requiring CEF, Tor, or network access.

**Start here:** `./scripts/ltor-prototype.sh status` — or `./scripts/ltor-prototype.sh all` for the full local experience.

See `docs/local-demo.md` for details.

## Native shell dashboard

The native placeholder prints a concise dashboard at startup:

```text
L.T.O.R prototype status dashboard 0.1.0
Experimental prototype — does not guarantee anonymity.

== Tor & browsing ==
== Policy & enforcement ==
== CEF runtime ==
== Readiness ==
Navigation gating (sample decisions)
```

Run locally:

```sh
./scripts/ltor-prototype.sh native
# or lower-level:
./scripts/run-local-demo.sh --native
# or lower-level:
./scripts/check-native-placeholder.sh
./scripts/run-visible-shell-demo.sh
```

## React UI dashboard

`apps/desktop/ui/src/StatusDashboard.tsx` renders static panels from checked-in summary snapshots:

- Tor lifecycle
- Tor runtime planning
- Tor readiness state (`not_configured` by default; opt-in status file for local demos)
- CEF runtime (`cef_runtime_active: false`)
- Tor-gated start page / browsing lock
- Security & privacy defaults
- Enforcement state
- Action gate navigation sample
- CEF navigation gate sample (`cef_navigation_sample`: defer / `tor_not_ready` by default)
- CEF download gate sample (`cef_download_sample`: defer / `tor_not_ready` by default; auto-open and metadata persistence disabled)
- CEF permission gate sample (`cef_permission_sample`: block / `sensitive_permission_blocked` by default)
- CEF protocol gate sample (`cef_protocol_sample`: block / `external_protocol_blocked` by default)
- CEF Tor proxy settings (`cef_proxy_mode`: `tor_socks_planned` by default; `cef_proxy_clearnet_fallback_allowed: false`)
- Storage isolation (`storage_mode`: `ephemeral_session`; `storage_secure_deletion_claimed: false`)
- Fingerprint preferences (`fingerprint_mode`: `standard`; `fingerprint_complete_protection_claimed: false`)
- Runtime leak validation (`leak_validation_anonymity_guaranteed: false`; manual plan documented)
- Prototype release prep (`not production ready`; safe release wording documented)
- New Identity planning
- Readiness checklist
- Prototype roadmap milestones

Run locally:

```sh
./scripts/ltor-prototype.sh ui
# or:
./scripts/run-local-demo.sh --ui
```

TypeScript snapshots live beside the UI:

- `torStatus.ts`
- `torRuntime.ts`
- `startPage.ts`
- `policySummary.ts`
- `enforcementState.ts`
- `cefRuntime.ts`
- `readinessChecklist.ts`

No live network calls, backend, or runtime bridge is required for the UI placeholder.

## Local CEF runtime demo (optional)

Developers with a local CEF SDK can run the **local-only CEF runtime demo** separately:

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --run    # requires SDK
```

The `ltor-cef-runtime` scaffold prints a **CEF runtime config summary** (SDK path, start page source/mode, action gate before start page, `browser_window_launch` status). This is the first browser-window path — not a fully functional browser. See `docs/cef-local-build.md`.

## Safe wording

Dashboard copy uses placeholder language such as:

- Tor-first routing pending
- Browsing locked until Tor is ready
- Experimental prototype
- Does not guarantee anonymity

It does not claim untraceability or guaranteed anonymous protection.

## Roadmap milestones

The UI roadmap panel and `docs/prototype-roadmap.md` track high-level gates:

| Milestone | Meaning |
|-----------|---------|
| Before visible local app | Native/UI dashboards exist; CEF/Tor runtime still pending |
| Before friend-shareable build | Needs local browser window and clearer onboarding |
| Before alpha release | Needs enforced navigation, storage wipe, Tor supervision |
| Before open-source release | Needs reproducible builds and documented threat model |

## Related docs

- `docs/local-demo.md` — local developer runner and demo commands
- `docs/runtime-integration.md` — cross-component integration report
- `docs/cef-local-build.md` — local CEF SDK and runtime demo
- `docs/prototype-roadmap.md` — honest milestone checklist
- `docs/releases.md` — future GitHub Releases plan
- `docs/tor-runtime.md` — Tor runtime planning scaffold
- `docs/security-tests.md` — validation scripts and opt-in fixtures
- `docs/cef-enforcement-plan.md` — future CEF hook wiring
