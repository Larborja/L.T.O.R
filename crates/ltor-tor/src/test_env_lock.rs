//! Serializes env-mutating unit tests across ltor-tor modules.

#[cfg(test)]
pub(crate) fn env_test_lock() -> std::sync::MutexGuard<'static, ()> {
    use std::sync::Mutex;

    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Env keys cleared (and restored) by [`ClearedTorRuntimeTestEnv`].
///
/// Includes ambient `CI` so GitHub Actions does not accidentally trip CI-blocked paths in tests that
/// are asserting non-CI gate behavior. Gate env vars are cleared so leftover values cannot leak
/// across tests under `--test-threads=1` or shared process state.
#[cfg(test)]
const CLEARED_TOR_RUNTIME_TEST_ENV_KEYS: &[&str] = &[
    "CI",
    "LTOR_RUN_TOR_RUNTIME_TESTS",
    "LTOR_PRIVATE_ALPHA_LIVE_SPAWN_EXECUTE",
    "LTOR_PRIVATE_ALPHA_MANUAL_VALIDATION_ACKNOWLEDGED",
    "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_ATTEMPT",
    "LTOR_PRIVATE_ALPHA_TOR_BOOTSTRAP_LIVE_ENABLE",
    "LTOR_TOR_BINARY",
    "LTOR_TOR_DATA_DIR",
    "LTOR_TOR_SOCKS_HOST",
    "LTOR_TOR_SOCKS_PORT",
    "LTOR_TOR_CONTROL_PORT",
    "LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS",
];

/// Holds the global env test lock and clears Tor / private-alpha gate env vars for the test body.
#[cfg(test)]
pub(crate) struct ClearedTorRuntimeTestEnv {
    originals: Vec<(String, Option<String>)>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl ClearedTorRuntimeTestEnv {
    pub fn new() -> Self {
        let _lock = env_test_lock();
        let mut originals = Vec::with_capacity(CLEARED_TOR_RUNTIME_TEST_ENV_KEYS.len());
        for key in CLEARED_TOR_RUNTIME_TEST_ENV_KEYS {
            let previous = std::env::var(key).ok();
            originals.push(((*key).to_string(), previous));
            std::env::remove_var(key);
        }
        Self { originals, _lock }
    }
}

#[cfg(test)]
impl Drop for ClearedTorRuntimeTestEnv {
    fn drop(&mut self) {
        for (key, previous) in self.originals.drain(..) {
            match previous {
                Some(value) => std::env::set_var(&key, value),
                None => std::env::remove_var(&key),
            }
        }
    }
}
