# Local Third-Party Dependencies

This directory holds **local-only** dependencies that must **never** be committed to Git.

## CEF SDK

Unpack a downloaded CEF binary distribution under:

```text
third_party_local/cef/
```

Example:

```text
third_party_local/cef/cef_binary_VERSION_linux64/
  include/
  libcef_dll/
  Resources/
  Release/
  cmake/
```

The `third_party_local/cef/` tree is gitignored. See `docs/cef-local-build.md` for download, CMake (`LTOR_CEF_ROOT`), and verification steps.
