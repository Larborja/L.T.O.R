# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored
- `LTOR_CEF_ROOT` can point CMake at a user-provided CEF SDK
- no Chromium browser window is created
- no proxy settings are applied
- no browser storage policy is enforced
- CEF policy enforcement plan scaffolding exists in the native host but **enforcement is not active**

CEF policy enforcement scaffolding:

- `apps/desktop/native/src/cef_policy_enforcement.cpp` builds a `CefPolicyEnforcementPlan` at startup
- hooks are documented in `docs/cef-enforcement-plan.md`
- when `LTOR_CEF_ROOT` is set, hooks report `sdk_present_not_wired`; otherwise `not_implemented`
- real `CefInitialize`, handler registration, and storage clearing remain future work

Expected local SDK placement:

```text
/path/to/cef_binary/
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

See `docs/cef-enforcement-plan.md` for the policy-to-hook mapping.
