//! Serializes env-mutating unit tests across ltor-tor modules.

#[cfg(test)]
pub(crate) fn env_test_lock() -> std::sync::MutexGuard<'static, ()> {
    use std::sync::{Mutex, MutexGuard};

    static LOCK: Mutex<()> = Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Holds the global env test lock and clears Tor runtime opt-in env vars for the test body.
#[cfg(test)]
pub(crate) struct ClearedTorRuntimeTestEnv {
    original_tests: Option<String>,
    original_binary: Option<String>,
    _lock: std::sync::MutexGuard<'static, ()>,
}

#[cfg(test)]
impl ClearedTorRuntimeTestEnv {
    pub fn new() -> Self {
        use crate::runtime::{BINARY_ENV_VAR, ENABLE_ENV_VAR};

        let _lock = env_test_lock();
        let original_tests = std::env::var(ENABLE_ENV_VAR).ok();
        let original_binary = std::env::var(BINARY_ENV_VAR).ok();
        std::env::remove_var(ENABLE_ENV_VAR);
        std::env::remove_var(BINARY_ENV_VAR);
        Self {
            original_tests,
            original_binary,
            _lock,
        }
    }
}

#[cfg(test)]
impl Drop for ClearedTorRuntimeTestEnv {
    fn drop(&mut self) {
        use crate::runtime::{BINARY_ENV_VAR, ENABLE_ENV_VAR};

        match &self.original_tests {
            Some(value) => std::env::set_var(ENABLE_ENV_VAR, value),
            None => std::env::remove_var(ENABLE_ENV_VAR),
        }
        match &self.original_binary {
            Some(value) => std::env::set_var(BINARY_ENV_VAR, value),
            None => std::env::remove_var(BINARY_ENV_VAR),
        }
    }
}
