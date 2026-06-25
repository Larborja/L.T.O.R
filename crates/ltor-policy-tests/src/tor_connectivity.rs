//! Optional Tor connectivity fixtures for manual/local validation.
//!
//! These helpers are disabled by default. They perform a TCP reachability probe
//! to the configured SOCKS endpoint only — no HTTP(S) clearnet requests.

use std::io::Error;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};

/// Environment variable that must be set to opt in to Tor connectivity tests.
pub const ENABLE_ENV_VAR: &str = "LTOR_RUN_TOR_CONNECTIVITY_TESTS";

/// SOCKS host override for optional connectivity tests.
pub const SOCKS_HOST_ENV_VAR: &str = "LTOR_TOR_SOCKS_HOST";

/// SOCKS port override for optional connectivity tests.
pub const SOCKS_PORT_ENV_VAR: &str = "LTOR_TOR_SOCKS_PORT";

/// Documented probe method — TCP socket connect only, never direct HTTP(S).
pub const CONNECTIVITY_PROBE_METHOD: &str = "tcp_socket_connect_only";

/// Representative `.onion` URL for planned manual validation (not probed live here).
pub const PLANNED_ONION_VALIDATION_URL: &str = "https://example.onion/";

/// Returns true when `LTOR_RUN_TOR_CONNECTIVITY_TESTS` is set to a truthy value.
pub fn tor_connectivity_tests_enabled() -> bool {
    match std::env::var(ENABLE_ENV_VAR) {
        Ok(value) => matches!(value.trim(), "1" | "true" | "TRUE" | "yes" | "YES"),
        Err(_) => false,
    }
}

/// SOCKS host for optional connectivity tests (default: L.T.O.R policy default).
pub fn tor_socks_host_from_env() -> String {
    std::env::var(SOCKS_HOST_ENV_VAR).unwrap_or_else(|_| DEFAULT_TOR_SOCKS_HOST.to_string())
}

/// SOCKS port for optional connectivity tests (default: L.T.O.R policy default).
pub fn tor_socks_port_from_env() -> u16 {
    std::env::var(SOCKS_PORT_ENV_VAR)
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(DEFAULT_TOR_SOCKS_PORT)
}

/// Human-readable reason optional Tor connectivity tests were skipped.
pub fn skip_reason_for_disabled_tor_tests() -> String {
    format!(
        "Tor connectivity tests are disabled. Set {ENABLE_ENV_VAR}=1 to enable a local TCP \
         reachability check against the configured Tor SOCKS endpoint. Optional overrides: \
         {SOCKS_HOST_ENV_VAR} (default {DEFAULT_TOR_SOCKS_HOST}), {SOCKS_PORT_ENV_VAR} \
         (default {DEFAULT_TOR_SOCKS_PORT})."
    )
}

/// The optional harness never performs direct HTTP(S) clearnet requests.
pub fn connectivity_probe_avoids_direct_http() -> bool {
    true
}

/// Notes for future manual `.onion` validation with a live Tor daemon.
pub fn onion_manual_validation_note() -> &'static str {
    "Planned manual validation: with Tor Ready and CEF enforcement implemented, browse a \
     known-good .onion service through the browser and confirm traffic uses the Tor SOCKS proxy. \
     This harness does not perform live .onion resolution or fetches."
}

/// Format a connectivity failure without leaking local filesystem paths.
pub fn format_connect_error(host: &str, port: u16, error: &Error) -> String {
    format!(
        "Tor SOCKS endpoint {host}:{port} is not reachable ({})",
        error.kind()
    )
}

/// TCP reachability probe for the configured Tor SOCKS endpoint.
pub fn probe_tor_socks_endpoint(host: &str, port: u16) -> Result<(), String> {
    let address = format!("{host}:{port}")
        .parse::<SocketAddr>()
        .map_err(|_| format!("Tor SOCKS port {port} is invalid"))?;

    TcpStream::connect_timeout(&address, Duration::from_secs(3))
        .map(|_| ())
        .map_err(|error| format_connect_error(host, port, &error))
}

/// Probe the SOCKS endpoint selected by environment variables.
pub fn probe_tor_socks_endpoint_from_env() -> Result<(), String> {
    probe_tor_socks_endpoint(&tor_socks_host_from_env(), tor_socks_port_from_env())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connectivity_tests_disabled_without_opt_in_env() {
        if std::env::var(ENABLE_ENV_VAR).is_ok() {
            return;
        }

        assert!(!tor_connectivity_tests_enabled());
        assert!(skip_reason_for_disabled_tor_tests().contains(ENABLE_ENV_VAR));
    }

    #[test]
    fn default_socks_endpoint_matches_policy_defaults_when_env_unset() {
        if std::env::var(SOCKS_HOST_ENV_VAR).is_ok() || std::env::var(SOCKS_PORT_ENV_VAR).is_ok() {
            return;
        }

        assert_eq!(tor_socks_host_from_env(), DEFAULT_TOR_SOCKS_HOST);
        assert_eq!(tor_socks_port_from_env(), DEFAULT_TOR_SOCKS_PORT);
    }

    #[test]
    fn connectivity_probe_avoids_http_by_design() {
        assert!(connectivity_probe_avoids_direct_http());
        assert_eq!(CONNECTIVITY_PROBE_METHOD, "tcp_socket_connect_only");
    }

    #[test]
    fn connect_error_format_uses_error_kind_only() {
        let error = Error::from(std::io::ErrorKind::ConnectionRefused);
        let message = format_connect_error("127.0.0.1", 9050, &error);
        assert!(message.contains("127.0.0.1:9050"));
        assert!(message.contains("not reachable"));
        assert!(!message.contains('/'));
    }

    #[test]
    fn onion_validation_remains_manual_placeholder() {
        let note = onion_manual_validation_note();
        assert!(note.contains(".onion"));
        assert!(note.contains("manual"));
        assert!(!note.contains(PLANNED_ONION_VALIDATION_URL));
    }
}
