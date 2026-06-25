//! Cross-policy enforcement harness for L.T.O.R.
//!
//! This crate exercises navigation, download, tracker, fingerprint, storage,
//! isolation, network, security, and New Identity policies without CEF, Tor
//! runtime, or live network access by default.
//!
//! Optional Tor connectivity fixtures live in [`tor_connectivity`] and are disabled
//! unless `LTOR_RUN_TOR_CONNECTIVITY_TESTS=1` is set.
//!
//! Storage wipe verification fixtures in [`storage_wipe_verification`] exercise
//! session wipe planning and best-effort cleanup of scoped temporary test profiles.

pub mod fixtures;
pub mod storage_wipe_verification;
pub mod tor_connectivity;
