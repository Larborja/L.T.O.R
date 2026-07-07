# Tor Runtime Local Binary Detection

L.T.O.R is an **experimental Tor-first privacy browser prototype** in **private alpha**. This document describes the **local Tor binary detection scaffold** that labels whether a Tor binary path is configured for future manual validation.

This is an **experimental prototype** diagnostics path — **Manual validation required** before any Tor launch or anonymity claims. It does **not** guarantee anonymity. It is **not production ready** and is **not intended for high-risk browsing**.

## What This Detection Does Not Do

Local Tor binary detection **does not**:

- does not execute Tor
- does not probe Tor version by execution
- does not spawn Tor
- does not connect to Tor
- does not use Tor control port
- does not make DNS/network/leak tests
- does not apply live CEF proxy settings
- does not unlock external browsing
- bundle Tor or require a Tor binary path by default

Normal CI remains **CEF-free, Tor-free, network-free, signing-free**.

## CI-Safe Check Command

```sh
./scripts/ltor-prototype.sh tor-runtime-local-binary-detection-check
# or
./scripts/check-tor-runtime-local-binary-detection.sh
```

Rust diagnostics:

```rust
ltor_tor::plan_tor_runtime_local_binary_detection()
BrowserSession::tor_runtime_local_binary_detection_diagnostics()
```

Complements passive detection via `BrowserSession::tor_detection_diagnostics()` (`detect_passive_tor_configuration()`).

## Optional Environment Labels (Manual Validation Only)

| Variable | Required by default | Purpose |
|----------|---------------------|---------|
| `LTOR_TOR_BINARY` | no | Optional path label for a developer-installed Tor binary |
| `LTOR_RUN_TOR_RUNTIME_TESTS` | no | Future explicit opt-in gate for runtime validation (not used to launch Tor here) |

These environment variables are **not** used to launch Tor by this detection scaffold.

## Detection Summary

| Field | Default | Meaning |
|-------|---------|---------|
| `tor_local_binary_detection_enabled` | `true` | Detection scaffold present |
| `tor_local_binary_detection_diagnostics_only` | `true` | Labels only; no execution |
| `tor_binary_bundled` | `false` | No bundled Tor binary |
| `tor_binary_path_required_by_default` | `false` | No path required in default runtime |
| `tor_binary_path_configured` | `false` | `LTOR_TOR_BINARY` unset in CI |
| `tor_binary_path_source` | `none` | Config source (`none` or `env`) |
| `tor_binary_path_label` | `not_configured` | Safe label — never raw filesystem paths |
| `tor_binary_exists_checked` | `false` | Passive file check when path configured |
| `tor_binary_executed` | `false` | Tor binary not executed |
| `tor_binary_version_probed_by_execution` | `false` | No version probing by execution |
| `tor_spawn_attempted` | `false` | No Tor spawn |
| `tor_connect_attempted` | `false` | No connection attempt |
| `tor_control_port_used` | `false` | Control port not used |
| `network_validation_performed` | `false` | No network validation in CI |
| `cef_proxy_apply_performed` | `false` | No CEF proxy apply |
| `external_browsing_unlocked` | `false` | External browsing not unlocked |
| `manual_validation_required` | `true` | Manual validation required later |

### Safe path labels

| `tor_binary_path_label` | Meaning |
|-------------------------|---------|
| `not_configured` | `LTOR_TOR_BINARY` unset |
| `configured_missing` | Path configured but file not found (passive stat only) |
| `detected` | Path configured and regular file exists (passive stat only) |

Reserved state labels: `not_configured`, `configured_label_only`, `missing`, `present_label_only`, `invalid_label_only`, `manual_validation_required`, `unknown`.

Reserved decision labels: `deny`, `block`, `label_only`, `manual_validation_required`, `allow_future_launch_only_with_explicit_private_alpha_opt_in`.

## Filesystem Checks (Conservative)

When `LTOR_TOR_BINARY` is set:

- Only the explicitly supplied path is checked via passive `is_file()` / `exists()` stat
- No `which`, no broad system path search, no binary execution
- No protected location inspection beyond the configured path label
- Path labels never include raw filesystem paths in diagnostics output

## Related Scaffolds

Inspect together (no side effects):

- `BrowserSession::tor_runtime_local_binary_detection_diagnostics()`
- `BrowserSession::tor_detection_diagnostics()`
- `BrowserSession::tor_opt_in_local_launch_diagnostics()`
- `BrowserSession::tor_opt_in_launch_command_diagnostics()`
- `BrowserSession::tor_runtime_readiness_status_diagnostics()`

## Private-Alpha Validation Notes

Record in [templates/local-alpha-runtime-validation-results.md](templates/local-alpha-runtime-validation-results.md):

1. Output of `./scripts/ltor-prototype.sh tor-runtime-local-binary-detection-check`
2. Confirm `tor_binary_path_required_by_default: false` and `tor_binary_executed: false`
3. Confirm `tor_binary_path_label: not_configured` when `LTOR_TOR_BINARY` is unset
4. If testing locally with `LTOR_TOR_BINARY`, confirm label is `detected` or `configured_missing` only — no path leak
5. Confirm external browsing remained blocked and Tor was not spawned
6. Statement: **does not guarantee anonymity; not production ready**

See also: [cef-enforcement-plan.md](cef-enforcement-plan.md), [tor-runtime.md](tor-runtime.md), [tor-runtime-supervision-plan.md](tor-runtime-supervision-plan.md).
