# Local Alpha Runtime Validation Results

**Manual validation required.** Copy this template for each local validation session.  
**Does not guarantee anonymity.** **Does not claim leak-free behavior.** **Does not claim fingerprint-proofing.**  
Storage cleanup is **best-effort cleanup** only — **does not provide secure deletion**.  
This prototype is **not production ready** and is **not intended for high-risk browsing**.

## Session metadata

| Field | Value |
|-------|-------|
| **Date** | YYYY-MM-DD |
| **Machine/OS** | e.g. macOS 15.x, Ubuntu 24.04 |
| **Git commit** | e.g. `abc1234` on `feature/local-alpha-runtime-validation` |
| **Validator** | name or handle (optional) |
| **Local environment notes** | CEF root path, Tor path, relevant env vars |

## Dependency detection

| Field | Result |
|-------|--------|
| **CEF SDK detected/not detected** | detected / not detected |
| **CEF SDK path** | (if detected) |
| **Tor detected/not detected** | detected / not detected |
| **Tor path** | (if detected) |

## Validation results

Use **pass**, **fail**, or **not-run** for each row. Add brief notes.

| Category | Result | Notes |
|----------|--------|-------|
| **CEF window/start page result** | pass / fail / not-run | |
| **Tor readiness result** | pass / fail / not-run | |
| **Proxy settings result** | pass / fail / not-run | |
| **DNS/host resolver result** | pass / fail / not-run | |
| **Clearnet fallback result** | pass / fail / not-run | |
| **WebRTC result** | pass / fail / not-run | |
| **Navigation gate result** | pass / fail / not-run | |
| **Download gate result** | pass / fail / not-run | |
| **Permission gate result** | pass / fail / not-run | |
| **Protocol gate result** | pass / fail / not-run | |
| **Storage cleanup result** | pass / fail / not-run | best-effort cleanup only |
| **Cookie/session result** | pass / fail / not-run | |
| **New Identity result** | pass / fail / not-run | best-effort cleanup only |
| **Fingerprint preference result** | pass / fail / not-run | reduces surface; not fingerprint-proof |

## Failures observed

List concrete failures, blocked steps, or unexpected behavior:

1. 
2. 

## Follow-up issues

| Issue | Link / ID | Status |
|-------|-----------|--------|
| | | open / closed |

## Claim boundary reminder

- **Manual validation required** — results apply to this machine/session only.
- **Does not guarantee anonymity** against all adversaries.
- **Does not claim leak-free behavior** or fingerprint-proofing.
- **Best-effort cleanup** — not secure deletion.
- **Not production ready.** **Not intended for high-risk browsing.**
- Not audited. Not formally verified. No signed or notarized release implied.

## Commands run (optional log)

```text
# paste commands executed during this session
./scripts/run-local-alpha-runtime-validation.sh --detect
```
