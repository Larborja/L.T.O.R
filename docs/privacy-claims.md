# Privacy Claims

This file defines how L.T.O.R may describe itself. The project must avoid misleading privacy and anonymity claims.

## Allowed Claims

- L.T.O.R is an experimental Tor-first research browser.
- L.T.O.R is designed to route browsing traffic through Tor by default.
- L.T.O.R is designed to avoid storing personal browsing data locally.
- L.T.O.R is designed to use ephemeral sessions by default.
- L.T.O.R is designed to disable WebRTC by default.
- L.T.O.R is intended to reduce common browser fingerprinting surfaces.
- L.T.O.R includes planned tests for DNS leaks, WebRTC leaks, proxy bypass, storage persistence, fingerprinting, tracker blocking, site isolation, and security levels.

## Forbidden Claims

- L.T.O.R is guaranteed anonymous.
- L.T.O.R is untraceable.
- L.T.O.R prevents all fingerprinting.
- L.T.O.R defeats all adversaries.
- L.T.O.R is safer than Tor Browser.
- L.T.O.R replaces Tor Browser.
- L.T.O.R guarantees that traffic can never bypass Tor.
- L.T.O.R guarantees that local data can never be recovered.

## Exact Wording For README And UI

Use this text when a short warning is needed:

> L.T.O.R is an experimental Tor-first research browser. It is designed to minimize local browsing data and route browsing through Tor by default, but it does not guarantee total anonymity.

Use this text when a longer warning is needed:

> L.T.O.R is a research browser for studying Tor-first browsing, local data minimization, session isolation, and leak testing. It is not a replacement for Tor Browser. It does not guarantee anonymity against all adversaries, and it should not be used as the only protection for high-risk activity.

Use this text near policy controls:

> These controls describe intended browser policy. They must be verified with leak and persistence tests before being treated as effective.

Use this text near security-level controls:

> Security levels reduce common privacy and tracking risks, but they do not guarantee anonymity against all adversaries. Safer and Safest modes may break more sites.

## Clear Warning

L.T.O.R does not guarantee total anonymity. Browser privacy depends on the operating system, CEF/Chromium behavior, Tor behavior, policy enforcement, site behavior, user choices, and implementation correctness.
