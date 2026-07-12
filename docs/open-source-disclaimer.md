# L.T.O.R Open-Source Disclaimer

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. Source code in this repository is provided under the [MIT License](../LICENSE). **The license does not provide anonymity, privacy, or security guarantees.**

**Manual validation required.** This project is **not production ready** and is **not intended for high-risk browsing**.

## No Anonymity or Security Guarantees

L.T.O.R:

- **does not guarantee anonymity**
- does not claim leak-free behavior
- does not claim fingerprint-proofing
- does not provide secure deletion
- does not claim to be untraceable
- is not audited or formally verified as a privacy product

Policy modules, scaffolds, and documentation describe **planned or best-effort** behavior. Many enforcement paths are **placeholders** or **default-deny** in CI and default runtime.

## Not a Replacement for Tor Browser

L.T.O.R is **not** a replacement for [Tor Browser](https://www.torproject.org/). Do not rely on this prototype for sensitive or high-risk browsing.

## Runtime Limitations (Current Phase)

- Tor is **not** launched by default in CI or default runtime.
- External browsing remains **blocked** until explicit future gates pass.
- Live CEF proxy settings are **planned only** — not applied in normal CI/default runtime.
- CEF and Tor binaries are **external** dependencies — not vendored in tracked git paths.

## Release and Distribution

- **Public downloadable release is not ready.**
- Private-alpha artifacts described in this repository are **unsigned**, **not notarized**, and intended for **manual private testing only**.
- Making this repository public or distributing builds is a **deliberate maintainer action** — not automated by this project.

## Third-Party Components

CEF/Chromium, Tor, and other third-party tools have their own licenses and policies. Users and contributors are responsible for complying with those terms when building or running local demos.

## No Professional Advice

This repository and its documentation are for research and engineering purposes. They do not constitute legal, security, or operational advice.

See also: [SECURITY.md](../SECURITY.md), [docs/open-source-governance.md](open-source-governance.md), [docs/security-threat-model-alpha.md](security-threat-model-alpha.md).
