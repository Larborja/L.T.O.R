# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored in Git
- suggested local unpack path: `third_party_local/cef/` (gitignored)
- `LTOR_CEF_ROOT` can point CMake at a developer-provided CEF SDK (local only)
- `LTOR_ENABLE_LOCAL_CEF=ON` builds the **local-only** `ltor-cef-runtime` scaffold (not used in CI)
- CI does not require CEF; placeholder builds work without it
- no fully functional Chromium browser window yet
- no proxy settings are applied
- no browser storage policy is enforced
- CEF policy enforcement plan scaffolding exists in the native host but **enforcement is not active**

**Local setup:** see `docs/cef-local-build.md`

**Optional checks:**

- `./scripts/check-cef-local.sh` — SDK path layout (does not download; not part of CI)
- `./scripts/check-cef-runtime-scaffold.sh` — CI-safe dry-run by default; `--build` requires local SDK

## Local-only CEF browser runtime scaffold

Source:

```text
apps/desktop/cef/include/ltor_cef/cef_browser_runtime.hpp
apps/desktop/cef/src/cef_browser_runtime.cpp
apps/desktop/cef/src/cef_browser_runtime_local.cpp
apps/desktop/cef/src/main.cpp
```

`ltor-cef-runtime` models future browser window lifecycle placeholders:

- CEF init placeholder (no `CefInitialize` yet)
- browser window create placeholder
- Tor-gated loading placeholder
- action gate call point before navigation
- CEF hook interface connection placeholder
- start page placeholder (`about:blank` by default)
- shutdown cleanup placeholder

Real CEF callbacks are **not wired**. Policy/action gates exist as placeholders only.

Build (local machine with SDK):

```sh
cmake -S . -B build-local-cef \
  -DLTOR_ENABLE_LOCAL_CEF=ON \
  -DLTOR_CEF_ROOT=/path/to/cef_binary
cmake --build build-local-cef --target ltor-cef-runtime
```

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
