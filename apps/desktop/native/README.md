# Native Desktop Host

This directory contains the Linux desktop C++ host placeholder.

Current status:

- builds a small `ltor-desktop` executable
- prints the active placeholder privacy defaults
- has a native application entry point, app config object, and browser shell abstraction
- does not create a window
- does not initialize CEF
- does not perform real navigation
- does not call into Rust crates yet

Future work should add CEF startup, Linux window integration, Rust FFI boundaries, Tor readiness gating, and session cleanup calls.
