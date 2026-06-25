# GitHub Releases (placeholder)

L.T.O.R does **not** publish release binaries today. This document describes the intended future path so contributors know what to expect.

## Current state

- Source-only repository
- CI validates UI build, Rust tests, and native placeholder smoke output
- Local demos run from checkout via `scripts/ltor-prototype.sh` (or `scripts/run-local-demo.sh`)
- No installer, AppImage, `.deb`, `.dmg`, or signed artifacts exist yet

## Future GitHub Releases concept

When the project reaches friend-shareable or alpha milestones, releases may include:

| Artifact | Purpose | Prerequisite |
|----------|---------|--------------|
| Linux desktop bundle | Run without building from source | Real CEF window + documented Tor setup |
| Checksums (`SHA256SUMS`) | Verify download integrity | Reproducible build pipeline |
| Release notes | Summarize changes and known limits | Honest experimental disclaimer |

Releases would be tagged from `main` (or a release branch) using [GitHub Releases](https://docs.github.com/en/repositories/releasing-projects-on-github/about-releases).

Example future workflow (not implemented):

```sh
# Illustrative only — not runnable today
git tag v0.1.0-alpha.1
git push origin v0.1.0-alpha.1
# CI builds Linux artifact, uploads to GitHub Release draft
```

## Packaging path (planned)

1. **Developer checkout** (today) — `./scripts/ltor-prototype.sh status` / `docs/local-demo.md`
2. **Local CEF build** — `docs/cef-local-build.md` with `LTOR_ENABLE_LOCAL_CEF`
3. **Reproducible Linux bundle** — after CEF window and Tor supervision exist
4. **GitHub Release artifact** — after smoke tests pass on clean machines
5. **Broader distribution** — alpha/beta channels with clear experimental limits

Tor binaries will **not** be vendored into the repository. Release docs will explain how users obtain Tor separately or use system Tor, consistent with `docs/tor-runtime.md`.

## Experimental disclaimer (for future release notes)

Suggested wording for any future release:

> L.T.O.R is an experimental Tor-first privacy browser prototype. It routes browsing through Tor by design but **does not guarantee anonymity** against all adversaries. This build is for research and early testing only. CEF enforcement, Tor supervision, and leak protection may be incomplete. Do not use as a replacement for Tor Browser without understanding the threat model.

Do not use *untraceable* or *guaranteed anonymous* in release copy.

## What not to do yet

- Do not create empty GitHub Releases with misleading binary names
- Do not upload unsigned or unaudited binaries before reproducible builds exist
- Do not bundle CEF or Tor SDKs into the git repository

## Related docs

- `docs/prototype-roadmap.md` — milestones before first release
- `docs/local-demo.md` — run the prototype from source today
- `docs/dev-environment.md` — developer setup
