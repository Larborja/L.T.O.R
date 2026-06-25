# Native Desktop Host

This directory contains the Linux desktop C++ host placeholder.

Current status:

- builds a small `ltor-desktop` executable
- prints the active policy summary loaded from `generated/policy_summary.json`
- has a native application entry point, app config object, policy bridge placeholder, and browser shell abstraction
- does not create a window
- does not initialize CEF
- does not perform real navigation
- does not link Rust crates directly yet

Policy bridge placeholder:

- Rust crate `ltor-native-bridge` generates `generated/policy_summary.json`
- C++ reads that JSON at startup through `policy_bridge.cpp`
- future work should replace the JSON file bridge with a minimal Rust/C++ FFI boundary

Future work should add CEF startup, Linux window integration, Rust FFI boundaries, Tor readiness gating, and session cleanup calls.
