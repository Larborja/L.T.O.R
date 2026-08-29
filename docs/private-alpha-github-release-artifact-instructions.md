# Lethe Browser Private-Alpha GitHub Release Artifact Instructions

Lethe Browser: Cross the river of forgetfulness. Leave no digital tracks behind.

These are **future manual instructions only** for a maintainer who has received **explicit human approval** to upload a private-alpha RC artifact. **This branch does not upload anything.** **No GitHub release was created.**

## Artifact Path (Local RC Record)

| Field | Value |
|-------|-------|
| Primary artifact | `build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` |
| Manifest | `build/private-alpha-release-candidate/RC-BUILD-MANIFEST.txt` |
| Recorded SHA-256 | `2615c32480896cd48aa80281896c0ff57d2b496c16f4c68140177b1cc04ab2ec` |
| Recorded size | `9984` bytes |
| Status | **unsigned**, **unnotarized**, **gitignored**, **not committed** |

Source record: [private-alpha-local-release-candidate-build-record.md](private-alpha-local-release-candidate-build-record.md) (`local_rc_build_created_blocked`).

## Before Any Future Upload

1. **Regenerate or verify locally** — run `./scripts/build-private-alpha-local-rc.sh --check-only`, `--plan`, then `--build` only if needed on a maintainer machine.
2. **Verify checksum** — `shasum -a 256 build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip` must match the recorded SHA-256 or the RC record must be updated honestly.
3. **Confirm not committed** — `git status --short` must not show the zip; `git check-ignore build/private-alpha-release-candidate/` must succeed.
4. **Confirm boundaries** — run `./scripts/check-private-alpha-release-artifact-boundaries.sh`.
5. **Complete human gates** — [private-alpha-human-release-approval-gates.md](private-alpha-human-release-approval-gates.md).
6. **Use draft body** — [private-alpha-github-release-draft-body.md](private-alpha-github-release-draft-body.md).

## Rules (Always)

- Artifact must **not** be committed to git.
- Artifact must **not** be uploaded without **explicit human approval**.
- Artifact must **not** be attached to a **public** release unless repo/public-release preflight is **separately approved**.
- Artifact is **unsigned** and **unnotarized** — no signing/notarization is performed by this checklist branch.
- **No CEF SDK** or **Tor binary** should be committed or bundled into the repo.
- **No GitHub release command** is run by this checklist branch.

## Future Manual Commands — Do Not Run On This Branch

```sh
# DO NOT RUN ON THIS BRANCH
# gh release create "v0.1.1-private-alpha-rc" \
#   --draft \
#   --title "Lethe Browser private alpha RC — unsigned local test build" \
#   --notes-file docs/private-alpha-github-release-draft-body.md \
#   build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip

# DO NOT RUN ON THIS BRANCH
# gh release upload "v0.1.1-private-alpha-rc" \
#   build/private-alpha-release-candidate/Lethe-Browser-private-alpha-rc-unsigned.zip

# DO NOT RUN ON THIS BRANCH
# gh repo edit --visibility public
```

If a future maintainer runs any of the above, it must be on a **separate explicit branch** after human approval gates pass — not on this checklist branch.

Validated by `./scripts/check-private-alpha-github-release-draft-checklist.sh` (instructions only; no upload).
