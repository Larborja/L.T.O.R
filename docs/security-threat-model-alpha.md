# L.T.O.R Alpha Threat Model

L.T.O.R is an **experimental Tor-first privacy browser prototype**. It is designed to reduce common traceability and fingerprinting risks through policy, scaffolding, and planned runtime controls.

**Claim boundaries:** L.T.O.R does not guarantee anonymity. It does not claim leak-free behavior. It does not claim fingerprint-proofing. It does not provide secure deletion. It is not ready for high-risk browsing.

This alpha threat model documents what the project currently aims to reduce, what it explicitly does not solve, and what remains experimental. It is intended to make the project safer to share by preventing overclaiming.

## Alpha Security Goals

At the alpha stage, L.T.O.R aims to:

- **Reduce accidental clearnet exposure** through Tor proxy planning, clearnet-fallback rejection in policy, and navigation gating until Tor readiness.
- **Reduce accidental external browsing** before Tor readiness by locking browsing by default and deferring or blocking navigation samples in integration reports.
- **Reduce unsafe downloads** through download action-gate scaffolding and metadata wipe planning.
- **Reduce external protocol exposure** by blocking `mailto:`, `magnet:`, and similar handlers at the protocol gate scaffold.
- **Reduce sensitive permission exposure** by blocking geolocation, camera, microphone, and notification prompts by default.
- **Reduce cross-session residue** through ephemeral storage planning and New Identity best-effort cleanup scaffolding.
- **Reduce fingerprinting surface** through runtime preference scaffolding (WebRTC disabled, media devices restricted, planned CEF/Chromium flags).
- **Make runtime validation expectations visible and repeatable** via integration reports, leak validation checklists, and prototype launcher dry-runs.
- **Keep CEF and Tor optional in normal CI** so policy and scaffolding can be validated offline without vendored binaries or live network calls.

These goals describe risk reduction and planning — not complete protection.

## Non-Goals and Explicit Claim Boundaries

L.T.O.R explicitly does **not** claim or provide:

- **No guaranteed anonymity** — the project does not guarantee anonymity against all adversaries.
- **No leak-free claim** — the project does not claim leak-free behavior or absence of all network leaks.
- **No fingerprint-proof claim** — fingerprint preferences reduce fingerprinting surface but do not prevent all fingerprinting.
- **No secure deletion claim** — storage cleanup is best-effort only; it does not provide secure deletion.
- **No defense against a compromised OS** — a hostile operating system can observe or alter browser behavior.
- **No defense against malware on the device** — keyloggers, screen recorders, and local malware are out of scope.
- **No defense against browser engine zero-days** — Chromium/CEF vulnerabilities are not mitigated by this prototype.
- **No defense against malicious extensions** — extensions are disabled by default policy, but the threat model does not cover hostile extension ecosystems.
- **No defense against global passive adversaries** — traffic correlation and large-scale surveillance are out of scope.
- **No custom Tor protocol** — L.T.O.R uses standard Tor SOCKS planning; it does not implement a custom Tor protocol.
- **No custom cryptography** — the project does not implement custom cryptography.
- **No claim that manual leak checks prove anonymity** — manual runtime validation improves visibility but does not prove anonymity.

Docs, scripts, and reports must use safe wording: *experimental*, *reduces traceability*, *reduces fingerprinting surface*, *best-effort cleanup*, *does not guarantee anonymity*, and *manual validation required*.

## Assumptions

This threat model assumes:

- The user runs L.T.O.R on a **reasonably trusted local machine** for development and low-risk experimentation.
- **Tor**, when used locally, is installed separately by the user and is **not vendored** in the repository.
- **CEF**, when used locally, is installed separately by the user and is **not vendored** in the repository.
- **Normal CI** does not require Tor or CEF, does not make live external network calls, and does not run live leak tests.
- **Runtime privacy enforcement remains incomplete** until local CEF/Tor runtime validation is performed by the developer.
- **Documentation and scripts must avoid overclaiming** — claim boundaries are enforced by checkers and review.

## In-Scope Threats

The alpha prototype models and plans mitigations for:

| Threat | Description |
|--------|-------------|
| Accidental clearnet fallback | Browser or proxy routing traffic outside Tor when Tor is required |
| DNS / host resolver leakage risk | System or Chromium DNS bypassing Tor SOCKS |
| WebRTC local IP exposure risk | WebRTC APIs revealing local network addresses |
| Unsafe navigation before Tor readiness | External HTTP(S) browsing before Tor is ready |
| Unsafe downloads | Downloads starting or persisting metadata before policy allows |
| Persistent metadata / state risk | Cookies, cache, or download metadata surviving session boundaries |
| Permission prompts or device access | Geolocation, camera, microphone, notifications |
| External protocol handler launches | `mailto:`, `magnet:`, custom schemes opening external apps |
| Cross-session storage residue | Profile, cache, or storage partitions reused across identities |
| Basic fingerprint surface exposure | Canvas, WebGL, locale, timezone, hardware concurrency, fonts |
| Misleading privacy claims | Documentation or UI implying guaranteed anonymity or complete protection |

## Out-of-Scope Threats

The following threats are **not** addressed by the alpha prototype:

- Compromised operating system
- Malicious local administrator
- Malware, keyloggers, or screen recorders on the device
- Hostile firmware or hardware
- Browser engine vulnerabilities (Chromium/CEF zero-days)
- Malicious browser extensions
- Fully global traffic correlation and large-scale passive surveillance
- Targeted endpoint compromise by skilled adversaries
- Legal, regulatory, or process threats (subpoenas, compelled disclosure)
- Guaranteed protection for high-risk users (journalists, activists under active threat)

Users with high-risk threat models should not rely on this alpha prototype.

## Current Mitigation Map

| Threat area | Current mitigation (scaffold / policy) | Status |
|-------------|----------------------------------------|--------|
| Accidental clearnet fallback | Tor readiness wiring; `CefTorProxyAdapter` with `clearnet_fallback_allowed: false`; default app policy | Planned / policy-covered |
| DNS / resolver leakage | Network policy marks DNS leak prevention as planned; manual validation documented | Manual validation required |
| WebRTC local IP exposure | Fingerprint policy disables WebRTC; `fingerprint_runtime_preferences` scaffold | Policy-covered; runtime enforcement pending |
| Unsafe navigation before Tor readiness | `CefNavigationGateAdapter`; action gate; browsing locked by default | Scaffold; CEF hooks pending |
| Unsafe downloads | `CefDownloadGateAdapter`; `CefDownloadPermissionPolicyScaffold`; download policy; metadata wipe planning | Scaffold; CEF hooks pending; default-deny permission policy |
| Permission / device access | `CefPermissionGateAdapter` blocks sensitive permissions by default | Scaffold; CEF hooks pending |
| External protocol launches | `CefProtocolGateAdapter` blocks external protocols | Scaffold; CEF hooks pending |
| Cross-session storage residue | `StorageIsolationAdapter` ephemeral session paths; wipe-on-close policy | Best-effort planning only |
| Persistent metadata after New Identity | `NativeNewIdentitySummary` wipe plan; storage isolation cleanup scaffolding | Best-effort cleanup only |
| Fingerprint surface exposure | `FingerprintRuntimePreferencesAdapter`; security level mapping | Reduces surface; not complete protection |
| Misleading privacy claims | Integration reports; leak validation plan; this threat model; CI checkers | CI-static validation |
| Visibility / repeatability | `RuntimeIntegrationSummary`; `scripts/ltor-prototype.sh`; local demo dry-runs | Available in CI-safe mode |

Key components:

- Tor runtime supervision planning — `docs/tor-runtime-supervision-plan.md`
- Passive Tor binary detection — `ltor_tor::detection` (no spawn/network)
- Tor bootstrap readiness scaffold — `ltor_tor::bootstrap_readiness` (no control port connection in normal validation)
- Tor readiness wiring — `crates/ltor-native-bridge/src/tor_readiness.rs`
- CEF Tor proxy settings scaffold — `docs/tor-proxy-settings.md`
- Navigation action gate — `CefNavigationGateAdapter`
- Download action gate — `CefDownloadGateAdapter`
- Permission / protocol blocking — `CefPermissionGateAdapter`, `CefProtocolGateAdapter`
- Storage isolation runtime scaffold — `docs/storage-isolation.md`
- New Identity best-effort cleanup — `NativeNewIdentitySummary`, storage isolation
- Fingerprint runtime preferences — `docs/fingerprint-runtime-preferences.md`
- Runtime leak validation plan — `docs/runtime-leak-validation.md`
- Prototype launcher / integration reports — `docs/runtime-integration.md`, `scripts/ltor-prototype.sh`

## Runtime Validation Expectations

Policy and scaffolding alone are insufficient for alpha runtime assurance. Developers with local CEF and Tor installed should follow the manual validation plan in `docs/runtime-leak-validation.md` and related docs:

| Validation area | Reference doc |
|-----------------|---------------|
| Tor SOCKS usage | `docs/tor-proxy-settings.md` |
| DNS behavior | `docs/runtime-leak-validation.md` |
| Clearnet fallback prevention | `docs/tor-proxy-settings.md`, `docs/runtime-leak-validation.md` |
| WebRTC behavior | `docs/fingerprint-runtime-preferences.md` |
| Download behavior | `docs/runtime-integration.md` |
| Permission / protocol blocking | `docs/runtime-integration.md` |
| Storage cleanup | `docs/storage-isolation.md` |
| Fingerprint preference behavior | `docs/fingerprint-runtime-preferences.md` |
| Cross-component consistency | `docs/runtime-integration.md` |

Manual runtime validation is **required** before treating any local build as alpha-ready. These checks:

- Do **not** prove anonymity
- Do **not** claim leak-free behavior
- Do **not** replace a full security audit

CI-safe static checks (`./scripts/run-runtime-leak-validation.sh --check-only`) validate planning and claim boundaries only.

## Residual Risks

Even with current mitigations, significant residual risks remain:

- **CEF runtime enforcement is incomplete** — gates and preferences are scaffolded; live CEF callbacks are not fully wired.
- **Tor routing needs local runtime validation** — SOCKS endpoint planning does not prove live routing.
- **Proxy settings are scaffolded, not proven complete** — `cef_proxy_mode: tor_socks_planned` is the default integration state; `cef_proxy_applied_to_command_line: false` and `cef_proxy_enforcement_enabled: false`; CEF traffic is not routed through Tor yet.
- **Navigation/policy hooks are locked scaffold only** — `cef_policy_enforcement_mode: locked_scaffold` and `cef_policy_allows_external_browsing: false`; CEF callbacks are not registered in normal validation.
- **Fingerprint preferences reduce surface but do not prevent fingerprinting** — `complete_protection_claimed: false` by design.
- **Storage cleanup is best-effort and not secure deletion** — `storage_secure_deletion_claimed: false` by design.
- **Local CEF/Tor builds may vary by platform** — behavior is not uniform across macOS, Linux, or Windows dev setups.
- **Manual validation is still required before alpha release** — automated live leak tests are not part of normal CI.

## Future Hardening Work

Planned work beyond the alpha threat model baseline:

- Complete local CEF runtime hook wiring (`CefActionGateHookAdapter`, permission/download/navigation handlers)
- Complete Tor proxy enforcement verification with repeatable local checks
- Add runtime leak validation automation where safe (explicit opt-in, no live tests in normal CI)
- Improve New Identity cleanup scope and verification
- Package alpha builds safely with reproducible instructions
- Add alpha release checklist aligned with this threat model
- Add open-source governance docs (contributing, code of conduct, maintainership)
- Add security disclosure process for reported vulnerabilities

## Related Documents

- `docs/runtime-leak-validation.md` — CI-safe leak validation checklist and manual plan
- `docs/leak-testing.md` — policy-level leak test fixtures
- `docs/runtime-integration.md` — cross-component integration summary
- `docs/tor-proxy-settings.md` — Tor SOCKS proxy scaffold
- `docs/tor-runtime-supervision-plan.md` — Tor supervision lifecycle and browsing gate plan (Tor not launched in normal CI)
- `docs/fingerprint-runtime-preferences.md` — fingerprint preference scaffold
- `docs/storage-isolation.md` — ephemeral storage and cleanup planning
- `docs/local-demo.md` — prototype launcher and dry-run demos
- `docs/prototype-roadmap.md` — milestone tracking
- `docs/prototype-release-prep.md` — alpha release-readiness checklist and safe release wording
- `docs/open-source-governance.md` — open-source governance and safe wording policy
- `docs/open-source-readiness-security-review.md` — open-source readiness security review checkpoint
- `docs/open-source-readiness-docs-cleanup.md` — open-source readiness docs cleanup checkpoint
- `docs/open-source-disclaimer.md` — open-source disclaimer
- `docs/open-source-license-and-disclaimer.md` — license/disclaimer readiness checkpoint
- `docs/open-source-ci-safety-audit.md` — CI safety audit checkpoint
- `docs/open-source-public-repo-final-review.md` — final open-source public repo readiness review
- `docs/alpha-hardening-checklist.md` — final serious-alpha docs/scaffold checklist
- `docs/local-alpha-runtime-validation.md` — local alpha runtime validation workflow
- `docs/local-macos-alpha-package.md` — local unsigned macOS alpha package
- `docs/private-alpha-release-prep.md` — private alpha GitHub Release prep

## Checker

CI-safe validation: `./scripts/check-security-threat-model.sh`

This checker verifies required sections, mitigation references, safe claim boundaries, and absence of unsafe standalone claims in this document.
