# Threat Model

L.T.O.R is an experimental Tor-first privacy browser for Linux desktop research. This threat model is intentionally conservative: it describes intended protections and known limits, not guaranteed anonymity.

## Assets Protected

- Browsing destinations and page content from local network observers where Tor routing is correctly enforced.
- Personal browsing history, cookies, cache, saved passwords, autofill data, and other local browsing residue.
- Session linkage across browsing sessions when wipe-on-close and New Identity behavior are correctly implemented.
- Accidental direct network access outside the configured Tor SOCKS proxy.
- Browser-exposed surfaces that commonly contribute to fingerprinting, including WebRTC, WebGL, canvas, audio, fonts, timezone, language, user agent, screen and window dimensions, hardware concurrency, device memory, media devices, permissions API responses, battery status APIs, and other navigator properties.
- Cross-site tracking through third-party trackers, cookies, analytics scripts, ads, social widgets, tracking pixels, redirect trackers, and cryptominers where blocking policy is correctly enforced.
- Cross-site linkage through shared storage, cookies, cache, permissions, and session identity where site isolation policy is correctly enforced.

## Adversaries Considered

- Local network observers such as coffee shop Wi-Fi operators, school networks, workplace networks, and ISPs observing traffic leaving the machine.
- Common web trackers using cookies, cache, local storage, service workers, browser APIs, and script-visible fingerprinting surfaces.
- Sites attempting proxy bypass through browser features such as WebRTC or direct DNS resolution.
- Users or administrators inspecting the local browser profile after a session has closed.
- Malware-free local machines where the user has normal control over the desktop environment.

## Protections In Scope

- Tor-first network routing with no clear-net fallback by default.
- Blocking or disabling browser features that can bypass proxy policy, starting with WebRTC.
- Ephemeral browsing profiles by default.
- Wipe-on-close cleanup for cookies, cache, history, IndexedDB, service workers, and other persistent web storage.
- New Identity behavior that clears active session state and requests a new Tor circuit when the Tor control integration exists. The current implementation plans these steps and does not perform real wiping or circuit rotation yet.
- Navigation policy gating that blocks browsing until Tor is ready, rejects unsafe URL schemes by default, and defers real page loads until CEF enforcement exists.
- Download policy gating that defers downloads until Tor is ready, avoids persistent download metadata by default, and wipes partial-download tracking on New Identity and close.
- Policy files that make privacy-sensitive defaults explicit and testable.
- A fingerprint policy model with Standard, Safer, and Safest protection levels that aims to keep users in a common low-entropy cohort.
- A tracker-blocking policy model with Standard, Aggressive, and Strict protection levels that uses common built-in blocking behavior instead of per-user custom defaults.
- A site-isolation policy model with Standard, Strict, and Maximum isolation levels that keeps storage partitions and site identity session-only by default.
- A unified security-level policy model with Standard, Safer, and Safest levels that coordinates Tor, storage, fingerprint, tracker-blocking, and site-isolation defaults.
- Leak-test documentation for DNS, WebRTC, proxy bypass, storage persistence, fingerprinting, tracker blocking, site isolation, and security levels.

## Protections Out Of Scope

- Guaranteed anonymity against all adversaries.
- Protection against a compromised operating system, kernel, desktop session, firmware, browser engine, or Tor daemon.
- Protection against user account compromise, phishing, malicious downloads, or unsafe user behavior.
- Protection against global passive adversaries correlating traffic entering and leaving the Tor network.
- Custom cryptography or a custom Tor protocol implementation.
- Replacing the security engineering and hardening already present in Tor Browser.

## Non-goals

- Do not claim that L.T.O.R is untraceable.
- Do not claim that L.T.O.R makes a user anonymous against every adversary.
- Do not implement a custom Tor protocol.
- Do not implement custom cryptography.
- Do not optimize for non-Linux desktop targets in the initial milestone.
- Do not persist personal browsing data by default.

## User-risk Warnings

- L.T.O.R is a research browser and may contain bugs that leak identifying information.
- Tor routing must be tested continuously; a UI indicator is not proof that traffic is routed through Tor.
- Browser fingerprinting is difficult to prevent. Reducing fingerprinting surface is not the same as eliminating fingerprintability.
- Fingerprint policy defaults reduce some identifying browser APIs, but they do not guarantee anonymity against all adversaries.
- Tracker blocking reduces common cross-site tracking, but it does not guarantee anonymity against all adversaries.
- Site isolation reduces cross-site storage linkage, but it does not guarantee anonymity against all adversaries.
- Security levels coordinate multiple privacy policies, but they do not guarantee anonymity against all adversaries.
- Installing extensions, changing proxy settings, enabling WebRTC, or persisting profiles can weaken the privacy model.
- For high-risk real-world anonymity needs, use Tor Browser and follow Tor Project guidance.
