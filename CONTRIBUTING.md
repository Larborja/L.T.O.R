# Contributing to L.T.O.R

Thank you for your interest in L.T.O.R — an **experimental Tor-first privacy browser prototype**. This project reduces common traceability and fingerprinting risks through policy scaffolds and planned runtime controls. It **does not guarantee anonymity** and is **not production ready**.

## Project status

L.T.O.R is early-stage research scaffolding:

- Policy crates, native bridge placeholders, and CI-safe local demos exist today.
- CEF runtime enforcement, Tor supervision, and packaging remain incomplete.
- **Manual validation required** for local CEF/Tor runtime privacy behavior — separate from normal CI.

Please read `LICENSE`, `docs/open-source-disclaimer.md`, `docs/open-source-governance.md`, `docs/security-threat-model-alpha.md`, and `CONTRIBUTING.md` (this file) before opening a pull request.

## How to contribute

1. **Open an issue** (or comment on an existing one) to describe the change, especially for security, privacy wording, or user-visible behavior.
2. **Fork and branch** from the current default branch using a descriptive name (for example `feature/…`, `fix/…`, `docs/…`).
3. **Make focused changes** — keep pull requests small and reviewable.
4. **Run CI-safe validation** locally before opening a PR (see below).
5. **Open a pull request** with a clear summary, test/validation notes, and links to related docs/issues.

## Branch and pull request expectations

- One logical change per PR when practical.
- Include validation commands you ran (`cargo test`, `./scripts/ltor-prototype.sh check`, relevant check scripts).
- Update docs and checkers when you change user-visible safety, privacy, or claim boundaries.
- Do not include unrelated refactors, vendored binaries, secrets, or generated build artifacts.
- Maintainers may request wording changes to avoid overclaiming privacy or production readiness.

## Coding and documentation expectations

- Match existing Rust, TypeScript, shell, and Markdown style in the repository.
- Prefer small, explicit changes over large abstractions.
- Add or update tests when changing policy defaults or validation behavior.
- Use **safe wording** in user-facing strings and docs (see `docs/open-source-governance.md`).
- When adding privacy-related behavior, update relevant docs (`docs/runtime-leak-validation.md`, threat model, integration reports) and CI-safe checkers if applicable.

## CI-safe validation

Normal CI and `./scripts/ltor-prototype.sh check` are **offline and static**. They do **not** require CEF SDK, Tor runtime, macOS, signing, or live network access.

Recommended before a PR:

```bash
cargo fmt --all --check
cargo test --workspace
./scripts/check-rust.sh
./scripts/check-ui.sh
./scripts/ltor-prototype.sh check
./scripts/check-open-source-governance.sh
```

Local CEF/Tor manual validation (`docs/runtime-leak-validation.md`) is **optional for most PRs** and is **not** a substitute for CI. Manual checks **do not prove anonymity**.

## Repository boundaries (required)

Contributors must **not**:

- Add **secrets, tokens, signing certificates, provisioning profiles, private keys, or notarization credentials**.
- **Vendor CEF SDK** files or Chromium binaries in the repository.
- **Vendor Tor binaries** in the repository.
- Add **live external network calls** to normal CI paths.
- Implement **custom cryptography** or a **custom Tor protocol**.
- Claim **untraceable**, **guaranteed anonymous**, **leak-free**, **fingerprint-proof**, **secure deletion**, **production ready**, **battle-tested**, **military-grade**, **audited**, or **formally verified** behavior in docs or UI.

CEF and Tor are **local developer dependencies** when needed — installed separately, documented in `docs/dev-environment.md` and `apps/desktop/cef/README.md`.

## Safe wording / no-overclaim policy

Use approved phrases such as:

- experimental prototype
- Tor-first privacy browser prototype
- reduces traceability / reduces fingerprinting surface
- best-effort cleanup
- manual validation required
- does not guarantee anonymity
- not production ready
- not intended for high-risk browsing

Do **not** use prohibited standalone claims (listed as rejected examples in `docs/open-source-governance.md`).

When you change user-visible safety or privacy behavior, update docs and governance checkers so claim boundaries stay accurate.

## Code of conduct

This project follows [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md). Be respectful; report issues through the process described there.

## Security reports

See [SECURITY.md](SECURITY.md) for responsible disclosure. Do not open public issues for sensitive vulnerabilities.

## Questions

For governance overview, see `docs/open-source-governance.md`. For development setup, see `docs/dev-environment.md`.
