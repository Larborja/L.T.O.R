# Visible Prototype Dashboard

L.T.O.R includes a **prototype status dashboard** in both the native placeholder shell and the React UI chrome. It explains what is wired, what is pending, and what is blocked — without requiring CEF, Tor, or network access.

**Start here:** `docs/local-demo.md` — run `./scripts/run-local-demo.sh --all` for the full local experience.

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
./scripts/run-local-demo.sh --native
# or lower-level:
./scripts/check-native-placeholder.sh
./scripts/run-visible-shell-demo.sh
```

## React UI dashboard

`apps/desktop/ui/src/StatusDashboard.tsx` renders static panels from checked-in summary snapshots:

- Tor lifecycle
- Tor runtime planning
- CEF runtime (`cef_runtime_active: false`)
- Tor-gated start page / browsing lock
- Security & privacy defaults
- Enforcement state
- Action gate navigation sample
- New Identity planning
- Readiness checklist
- Prototype roadmap milestones

Run locally:

```sh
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
- `docs/prototype-roadmap.md` — honest milestone checklist
- `docs/releases.md` — future GitHub Releases plan
- `docs/tor-runtime.md` — Tor runtime planning scaffold
- `docs/security-tests.md` — validation scripts and opt-in fixtures
- `docs/cef-enforcement-plan.md` — future CEF hook wiring
