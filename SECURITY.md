# Security Policy

## Project status

L.T.O.R is an **experimental Tor-first privacy browser prototype**. It is **not production ready** and is **not intended for high-risk browsing**. Security reports may help improve **best-effort** protections and documentation, but they **do not prove anonymity** or leak-free behavior.

There is **no bug bounty** and **no SLA** unless explicitly added in a future policy update.

## Supported versions

Only the active development branch and recent tagged prototypes (when they exist) receive maintainer attention. This repository is pre-alpha scaffolding — expect incomplete runtime enforcement.

## Reporting a vulnerability

Please practice **responsible disclosure**:

1. **Do not** open a public GitHub issue for sensitive security vulnerabilities.
2. **Do not** publicly disclose details before maintainer review and coordinated timing.
3. **Do not** include secrets, tokens, credentials, or customer data in reports.
4. **Do not** perform destructive testing against production systems, third-party services, or infrastructure you do not own.
5. **Do not** run live attacks against third-party systems as part of testing this project.

### How to report

Use **GitHub private security advisories** for this repository when available, or contact maintainers through a private channel referenced in repository settings.

Include:

- Description of the issue and affected components (policy crate, script, doc, local demo path, etc.).
- Steps to reproduce with **CI-safe** or **local-only** context when possible.
- Impact assessment (what an attacker could affect in this prototype scope).
- Suggested fix if you have one (optional).

We will acknowledge receipt when possible, investigate in good faith, and coordinate disclosure timing. Response times are best-effort only.

## In scope

Reports welcome for this repository, including:

- Policy bypass or unsafe defaults in Rust policy crates.
- Incorrect privacy or security claims in docs, UI, or scripts.
- CI or script behavior that could leak secrets or make unintended external network calls.
- Path handling or wipe-planning issues in test harnesses (within documented scope).
- Governance or checker gaps that allow overclaiming (untraceable, guaranteed anonymous, etc.).

## Out of scope

- Issues in **Tor**, **Chromium/CEF**, or the **operating system** unless directly caused by this repository's integration code.
- Reports requiring vendored CEF/Tor binaries in the repository.
- Social engineering, physical attacks, or compromised-endpoint scenarios (see threat model).
- Requests to claim **secure deletion**, **fingerprint-proof** protection, or **guaranteed anonymity**.

## Safe expectations

Fixes and guidance aim to improve the experimental prototype. They do **not**:

- Guarantee anonymity
- Claim leak-free behavior
- Claim fingerprint-proofing
- Provide secure deletion
- Make the project production ready

See `docs/security-threat-model-alpha.md` and `docs/runtime-leak-validation.md` for claim boundaries and manual validation expectations.

## Related documents

- `docs/open-source-governance.md` — governance overview
- `docs/security-threat-model-alpha.md` — threat model and mitigations
- `CONTRIBUTING.md` — contribution boundaries
- `CODE_OF_CONDUCT.md` — conduct expectations
