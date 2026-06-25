//! Optional Tor connectivity integration tests (disabled by default).

use ltor_core::{DEFAULT_TOR_SOCKS_HOST, DEFAULT_TOR_SOCKS_PORT};
use ltor_policy_tests::tor_connectivity::{
    connectivity_probe_avoids_direct_http, onion_manual_validation_note,
    probe_tor_socks_endpoint_from_env, skip_reason_for_disabled_tor_tests,
    tor_connectivity_tests_enabled, tor_socks_host_from_env, tor_socks_port_from_env,
    CONNECTIVITY_PROBE_METHOD, PLANNED_ONION_VALIDATION_URL,
};

fn skip_unless_tor_connectivity_enabled() -> bool {
    if tor_connectivity_tests_enabled() {
        return true;
    }

    eprintln!("SKIP: {}", skip_reason_for_disabled_tor_tests());
    false
}

#[test]
fn optional_tests_skip_without_explicit_opt_in() {
    if std::env::var("LTOR_RUN_TOR_CONNECTIVITY_TESTS").is_ok() {
        return;
    }

    assert!(!tor_connectivity_tests_enabled());
}

#[test]
fn harness_documents_tcp_only_probe_method() {
    assert!(connectivity_probe_avoids_direct_http());
    assert_eq!(CONNECTIVITY_PROBE_METHOD, "tcp_socket_connect_only");
}

#[test]
fn onion_cases_are_manual_validation_placeholders() {
    let note = onion_manual_validation_note();
    assert!(note.contains("manual"));
    assert!(PLANNED_ONION_VALIDATION_URL.contains(".onion"));
    assert!(
        !note.contains("guaranteed anonymous") && !note.contains("untraceable"),
        "manual onion note must not overclaim protection"
    );
}

#[test]
fn tor_socks_endpoint_reachable_when_enabled() {
    if !skip_unless_tor_connectivity_enabled() {
        return;
    }

    let host = tor_socks_host_from_env();
    let port = tor_socks_port_from_env();

    probe_tor_socks_endpoint_from_env().unwrap_or_else(|error| {
        panic!(
            "Tor connectivity check failed for SOCKS endpoint {host}:{port}: {error}. \
             Start system Tor or configure a local SOCKS proxy, then retry."
        );
    });
}

#[test]
fn configured_socks_endpoint_matches_ltor_defaults_when_unset() {
    if !skip_unless_tor_connectivity_enabled() {
        return;
    }

    if std::env::var("LTOR_TOR_SOCKS_HOST").is_ok() || std::env::var("LTOR_TOR_SOCKS_PORT").is_ok()
    {
        return;
    }

    assert_eq!(tor_socks_host_from_env(), DEFAULT_TOR_SOCKS_HOST);
    assert_eq!(tor_socks_port_from_env(), DEFAULT_TOR_SOCKS_PORT);
}
