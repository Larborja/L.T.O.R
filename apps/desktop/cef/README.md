# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored in Git
- suggested local unpack path: `third_party_local/cef/` (gitignored)
- `LTOR_CEF_ROOT` can point CMake at a developer-provided CEF SDK (local only)
- `LTOR_ENABLE_LOCAL_CEF=ON` builds the **local-only** `ltor-cef-runtime` demo scaffold (not used in CI)
- CI does not require CEF; placeholder builds work without it
- no fully functional Chromium browser window yet (`browser_window_launch: placeholder_only`)
- no proxy settings are applied
- no browser storage policy is enforced at runtime
- CEF policy enforcement plan scaffolding exists in the native host but **runtime enforcement is not complete**

**Local setup:** see `docs/cef-local-build.md`

**Optional checks and demo runner:**

- `./scripts/check-cef-local.sh` — SDK path layout (does not download; not part of CI)
- `./scripts/check-cef-runtime-scaffold.sh` — CI-safe dry-run by default; `--build` requires local SDK
- `./scripts/run-local-cef-demo.sh` — local CEF runtime demo (`--check-only`, `--build`, `--run`)

## Local-only CEF runtime demo

Source:

```text
apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp
apps/desktop/cef/src/cef_browser_runtime.cpp
apps/desktop/cef/src/cef_browser_runtime_local.cpp
apps/desktop/cef/src/main.cpp
```

`ltor-cef-runtime` is the **first browser-window path** scaffold. It is an experimental local-only demo — not a fully functional browser.

Lifecycle placeholders:

- CEF init placeholder (no `CefInitialize` yet)
- browser window create placeholder
- Tor-gated loading placeholder
- action gate check before start page load (`about:blank` by default)
- CEF hook interface connection placeholder
- start page load placeholder (no real navigation)
- shutdown cleanup placeholder

At startup the demo prints a **CEF runtime config summary**:

| Field | Purpose |
|-------|---------|
| `cef_root` | Local SDK path from `LTOR_CEF_ROOT` |
| `resources_path` | `{cef_root}/Resources` |
| `subprocess_path_placeholder` | Future helper binary under `{cef_root}/Release/` |
| `app_name` / `app_version` | `L.T.O.R` / project version |
| `start_page_url` | Default `about:blank` |
| `action_gate_before_start_page` | Navigation gate decision before load |
| `browser_window_launch` | Always `placeholder_only` today |
| `runtime_privacy_enforcement` | `not_complete` |

Real CEF callbacks are **not wired**. Policy/action gates exist as placeholders only. Tor is not launched.

Build and run (local machine with SDK):

```sh
./scripts/run-local-cef-demo.sh --check-only
./scripts/run-local-cef-demo.sh --build
./scripts/run-local-cef-demo.sh --run
```

Manual CMake:

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT=/path/to/cef_binary
cmake --build build-local-cef --target ltor-cef-runtime
```

Compile-time guardrails:

- `LTOR_ENABLE_LOCAL_CEF=OFF` (default) — `ltor-cef-runtime` target is not built
- CEF headers included only when local CEF build is explicitly enabled
- `libcef` is not linked yet

CEF policy enforcement scaffolding (native host):

- `apps/desktop/native/src/cef_policy_enforcement.cpp` builds a `CefPolicyEnforcementPlan` at startup
- hooks are documented in `docs/cef-enforcement-plan.md`
- when `LTOR_CEF_ROOT` is set, hooks report `sdk_present_not_wired`; otherwise `not_implemented`

Expected local SDK placement:

```text
third_party_local/cef/cef_binary_VERSION_linux64/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

Future work:

- link `libcef` and `libcef_dll_wrapper`
- copy runtime resources next to executables
- real `CefInitialize` and browser view
- wire `CefActionGateHookAdapter` into CEF callbacks
- Tor SOCKS proxy and storage policy enforcement

See `docs/cef-enforcement-plan.md` for the policy-to-hook mapping.
