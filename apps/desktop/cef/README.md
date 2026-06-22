# CEF Integration

Placeholder for Chromium Embedded Framework integration.

Current status:

- no CEF SDK is vendored
- `LTOR_CEF_ROOT` can point CMake at a user-provided CEF SDK
- no Chromium browser window is created
- no proxy settings are applied
- no browser storage policy is enforced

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

Future work should add the CEF SDK wiring, command-line switches, request context configuration, proxy enforcement, and browser lifecycle hooks needed by the Rust policy modules.
