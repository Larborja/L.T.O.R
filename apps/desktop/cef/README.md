# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored in Git
- suggested local unpack path: `third_party_local/cef/` (gitignored)
- `LTOR_CEF_ROOT` can point CMake at a developer-provided CEF SDK (local only)
- CI does not require CEF; placeholder builds work without it
- no Chromium browser window is created
- no proxy settings are applied
- no browser storage policy is enforced
- CEF policy enforcement plan scaffolding exists in the native host but **enforcement is not active**

**Local setup:** see `docs/cef-local-build.md`

**Optional check:** `./scripts/check-cef-local.sh` (does not download; not part of CI)

CEF policy enforcement scaffolding:

- `apps/desktop/native/src/cef_policy_enforcement.cpp` builds a `CefPolicyEnforcementPlan` at startup
- hooks are documented in `docs/cef-enforcement-plan.md`
- when `LTOR_CEF_ROOT` is set, hooks report `sdk_present_not_wired`; otherwise `not_implemented`
- real `CefInitialize`, handler registration, and storage clearing remain future work

Expected local SDK placement:

```text
third_party_local/cef/cef_binary_VERSION_linux64/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

Configure with:

```sh
cmake -S . -B build -DLTOR_CEF_ROOT=/path/to/cef_binary
```

Future work in this directory should add:

- CEF-provided CMake integration (`cef_variables.cmake`)
- linking `libcef` and `libcef_dll_wrapper`
- copying runtime resources next to `ltor-desktop`
- command-line switches and request context configuration from the enforcement plan
- `CefRequestHandler`, `CefDownloadHandler`, and permission handler registration
- proxy enforcement tied to Tor readiness
- wiring `CefActionGateHookAdapter` into real CEF callbacks

See `docs/cef-enforcement-plan.md` for the policy-to-hook mapping.
