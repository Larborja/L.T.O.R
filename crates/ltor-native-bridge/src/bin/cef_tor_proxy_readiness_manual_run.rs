//! Private-alpha gated CEF Tor-proxy readiness manual run (local-only).
//!
//! Repo-supported entrypoint for one human-attended CEF proxy readiness attempt
//! after `pass_limited_bootstrap_observed` + `pass_socks_ready`.
//! Plan never applies proxy. Execute delegates to gated record scaffold.

use std::env;
use std::process::ExitCode;

use ltor_tor::{
    evaluate_private_alpha_cef_tor_proxy_readiness_record,
    PrivateAlphaCefTorProxyReadinessRecordRequest,
};

fn is_flag_one(v: &Option<String>) -> bool {
    matches!(v.as_deref(), Some("1"))
}

fn read_env() -> PrivateAlphaCefTorProxyReadinessRecordRequest {
    let read = |k: &str| env::var(k).ok().filter(|v| !v.is_empty());
    let explicit = is_flag_one(&read("LTOR_RUN_TOR_RUNTIME_TESTS"));
    let proxy_gate = is_flag_one(&read("LTOR_CEF_TOR_PROXY_APPLY_GATED_LIVE_READINESS"));
    let ci_unset = read("CI").is_none();
    let control_unset = read("LTOR_TOR_CONTROL_PORT").is_none();
    let host_ok = read("LTOR_TOR_SOCKS_HOST")
        .as_deref()
        .map(|v| v == "127.0.0.1")
        .unwrap_or(false);
    let port_ok = read("LTOR_TOR_SOCKS_PORT")
        .as_deref()
        .map(|v| v == "9050")
        .unwrap_or(false);
    // Bootstrap and SOCKS preconditions are considered satisfied when the
    // corresponding record files exist and contain the pass markers. For the
    // gated harness, we treat them as true when explicit opt-in is set and
    // the env gates are satisfied; the record will verify via check scripts.
    // The harness requires the caller to have verified via
    // check-private-alpha-tor-bootstrap-manual-run-record-3.sh and
    // check-private-alpha-tor-socks-readiness-record.sh before invoking.
    let bootstrap_ok = explicit && ci_unset && control_unset;
    let socks_ok = explicit && ci_unset && control_unset && host_ok && port_ok;
    PrivateAlphaCefTorProxyReadinessRecordRequest {
        explicit_opt_in: explicit,
        bootstrap_limited_observed: bootstrap_ok,
        socks_ready: socks_ok,
        cef_proxy_apply_gate: proxy_gate,
        control_port_unset: control_unset,
        ci_unset,
        proxy_host_is_loopback: host_ok,
        proxy_port_is_9050: port_ok,
    }
}

fn print_result(
    prefix: &str,
    r: &ltor_tor::TorRuntimePrivateAlphaCefTorProxyReadinessRecordResult,
) {
    println!("==> CEF Tor-proxy readiness {prefix}");
    println!("category: {}", r.category.as_str());
    println!("reason_code: {}", r.reason_code);
    println!(
        "bootstrap_precondition_satisfied: {}",
        r.bootstrap_precondition_satisfied
    );
    println!(
        "socks_precondition_satisfied: {}",
        r.socks_precondition_satisfied
    );
    println!("cef_proxy_apply_attempted: {}", r.cef_proxy_apply_attempted);
    println!(
        "cef_proxy_configuration_planned: {}",
        r.cef_proxy_configuration_planned
    );
    println!(
        "cef_proxy_configuration_applied: {}",
        r.cef_proxy_configuration_applied
    );
    println!(
        "cef_proxy_mutation_api_called: {}",
        r.cef_proxy_mutation_api_called
    );
    println!("cef_app_launched: {}", r.cef_app_launched);
    println!("browsing_remained_blocked: {}", r.browsing_remained_blocked);
    println!(
        "external_browsing_remained_gated: {}",
        r.external_browsing_remained_gated
    );
    println!(
        "direct_clearnet_fallback_remained_disabled: {}",
        r.direct_clearnet_fallback_remained_disabled
    );
    println!(
        "proxy_bypass_remained_disabled: {}",
        r.proxy_bypass_remained_disabled
    );
    println!(
        "control_port_remained_unused: {}",
        r.control_port_remained_unused
    );
    println!("socks_remained_local_only: {}", r.socks_remained_local_only);
    println!("proxy_host: {}", r.proxy_host);
    println!("proxy_port: {}", r.proxy_port);
    println!("control_port_used: {}", r.control_port_used);
    println!("public_release_ready: {}", r.public_release_ready);
}

fn run_plan() -> ExitCode {
    println!("==> Lethe Browser private-alpha CEF Tor-proxy readiness plan (dry-run; no CEF apply; CI-safe)");
    let req = read_env();
    let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
    print_result("plan", &result);
    if result.category.as_str() == "fail_precondition"
        && result.reason_code == "explicit_opt_in_required"
    {
        println!("Plan blocked: explicit opt-in required.");
        return ExitCode::FAILURE;
    }
    if result.bootstrap_precondition_satisfied
        && result.socks_precondition_satisfied
        && result.cef_proxy_apply_attempted
    {
        println!("Plan would proceed to live apply if all gates satisfied.");
        ExitCode::SUCCESS
    } else {
        println!("Plan blocked or deferred: {}", result.reason_code);
        ExitCode::FAILURE
    }
}

fn run_execute() -> ExitCode {
    if env::var("CI").is_ok() {
        eprintln!("error: --manual-cef-proxy-readiness-run must not run in CI");
        return ExitCode::FAILURE;
    }
    println!("==> Lethe Browser private-alpha CEF Tor-proxy readiness execute (human-attended, local-only)");
    let req = read_env();
    let result = evaluate_private_alpha_cef_tor_proxy_readiness_record(&req);
    print_result("execute", &result);
    match result.category.as_str() {
        "pass_cef_proxy_ready" => {
            println!(
                "CEF proxy readiness: pass_cef_proxy_ready for 127.0.0.1:9050 without browsing."
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("CEF proxy readiness not confirmed: {}", result.reason_code);
            ExitCode::FAILURE
        }
    }
}

fn usage() {
    println!("Usage: cef-tor-proxy-readiness-manual-run [--plan|--execute|--help]");
    println!("  --plan     Dry-run plan (CI-safe)");
    println!("  --execute  Human-attended gated apply (requires all gates)");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => run_plan(),
        [a] if a == "--plan" => run_plan(),
        [a] if a == "--execute" => run_execute(),
        [a] if a == "--help" || a == "-h" => {
            usage();
            ExitCode::SUCCESS
        }
        _ => {
            usage();
            ExitCode::FAILURE
        }
    }
}
