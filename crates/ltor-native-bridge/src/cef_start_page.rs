use std::fs;
use std::path::{Path, PathBuf};

use ltor_core::text_avoids_guaranteed_anonymity_claims;

use crate::{repo_root_from_manifest, NativeBridgeError, NativeStartPageSummary};

pub const DEFAULT_CEF_GENERATED_START_PAGE_RELATIVE_PATH: &str =
    "build/local-cef-demo/generated/ltor-start-page.html";

/// How the CEF runtime resolves its initial page target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefStartPageSource {
    AboutBlank,
    GeneratedStatic,
    LocalFile,
    LocalUiDevServer,
}

impl CefStartPageSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AboutBlank => "about_blank",
            Self::GeneratedStatic => "generated_static",
            Self::LocalFile => "local_file",
            Self::LocalUiDevServer => "local_ui_dev_server",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "about_blank" | "about-blank" | "blank" => Some(Self::AboutBlank),
            "generated_static" | "generated-static" | "generated" => Some(Self::GeneratedStatic),
            "local_file" | "local-file" | "file" => Some(Self::LocalFile),
            "local_ui_dev_server" | "local-ui-dev-server" | "ui_dev_server" => {
                Some(Self::LocalUiDevServer)
            }
            _ => None,
        }
    }
}

/// Local CEF start-page load reporting (not active runtime enforcement).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefStartPageLoadMode {
    PlaceholderOnly,
    LocalStaticReady,
    LocalLoadAttempted,
    LocalLoadUnavailable,
}

impl CefStartPageLoadMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::PlaceholderOnly => "placeholder_only",
            Self::LocalStaticReady => "local_static_ready",
            Self::LocalLoadAttempted => "local_load_attempted",
            Self::LocalLoadUnavailable => "local_load_unavailable",
        }
    }
}

/// Resolved CEF start page plan for local demos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CefStartPagePlan {
    pub configured_start_page: String,
    pub resolved_target: String,
    pub source: CefStartPageSource,
    pub gate_decision: String,
    pub gate_reason: String,
    pub load_mode: CefStartPageLoadMode,
    pub browsing_locked: bool,
    pub action_gate_before_start_page: bool,
}

impl CefStartPagePlan {
    pub fn default_about_blank_plan() -> Result<Self, NativeBridgeError> {
        let summary = NativeStartPageSummary::default_placeholder_summary()?;
        Ok(Self::from_summary_with_mode(
            CefStartPageSource::AboutBlank,
            "about:blank",
            summary,
        ))
    }

    pub fn from_summary_with_mode(
        source: CefStartPageSource,
        configured: impl Into<String>,
        summary: NativeStartPageSummary,
    ) -> Self {
        let configured_start_page = configured.into();
        let (resolved_target, load_mode) = match source {
            CefStartPageSource::AboutBlank => (
                "about:blank".to_string(),
                CefStartPageLoadMode::PlaceholderOnly,
            ),
            CefStartPageSource::GeneratedStatic | CefStartPageSource::LocalFile => (
                configured_start_page.clone(),
                CefStartPageLoadMode::LocalStaticReady,
            ),
            CefStartPageSource::LocalUiDevServer => (
                configured_start_page.clone(),
                CefStartPageLoadMode::LocalStaticReady,
            ),
        };

        let (gate_decision, gate_reason) =
            classify_start_page_gate(&resolved_target, summary.browsing_locked);

        Self {
            configured_start_page,
            resolved_target,
            source,
            gate_decision,
            gate_reason,
            load_mode,
            browsing_locked: summary.browsing_locked,
            action_gate_before_start_page: true,
        }
    }

    pub fn prepare_generated_static_html(
        output_path: impl AsRef<Path>,
    ) -> Result<Self, NativeBridgeError> {
        let summary = NativeStartPageSummary::default_placeholder_summary()?;
        let html = render_locked_start_page_html(&summary);
        let output_path = output_path.as_ref();
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).map_err(|error| {
                NativeBridgeError::write_failed(parent.display().to_string(), error.to_string())
            })?;
        }
        fs::write(output_path, html).map_err(|error| {
            NativeBridgeError::write_failed(output_path.display().to_string(), error.to_string())
        })?;

        let file_url = path_to_file_url(output_path)?;
        Ok(Self::from_summary_with_mode(
            CefStartPageSource::GeneratedStatic,
            file_url,
            summary,
        ))
    }

    pub fn default_generated_output_path() -> PathBuf {
        repo_root_from_manifest().join(DEFAULT_CEF_GENERATED_START_PAGE_RELATIVE_PATH)
    }

    pub fn does_not_use_external_url_by_default(&self) -> bool {
        !is_external_navigation_url(&self.resolved_target)
    }

    pub fn does_not_claim_guaranteed_anonymity_in_html(html: &str) -> bool {
        text_avoids_guaranteed_anonymity_claims(html)
            && !html.to_ascii_lowercase().contains("untraceable")
            && !html.to_ascii_lowercase().contains("guaranteed anonymous")
    }
}

pub fn classify_start_page_gate(resolved_target: &str, browsing_locked: bool) -> (String, String) {
    if is_about_blank(resolved_target) {
        return ("allow".to_string(), "internal_start_page".to_string());
    }

    if is_ltor_local_start_page_url(resolved_target) {
        return ("allow".to_string(), "local_start_page".to_string());
    }

    if is_local_ui_dev_server_url(resolved_target) {
        return ("allow".to_string(), "local_ui_dev_server".to_string());
    }

    if is_external_navigation_url(resolved_target) {
        if browsing_locked {
            return ("defer".to_string(), "tor_not_ready".to_string());
        }
        return (
            "defer".to_string(),
            "cef_enforcement_placeholder".to_string(),
        );
    }

    if resolved_target.starts_with("file://") {
        return ("block".to_string(), "unsafe_file_url".to_string());
    }

    ("defer".to_string(), "startup_not_complete".to_string())
}

pub fn is_about_blank(url: &str) -> bool {
    url.eq_ignore_ascii_case("about:blank")
}

pub fn is_ltor_local_start_page_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("file://")
        && (lower.contains("ltor-start-page")
            || lower.contains("/generated/ltor-start-page")
            || lower.contains("/generated/start_page"))
}

pub fn is_local_ui_dev_server_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    (lower.starts_with("http://127.0.0.1")
        || lower.starts_with("http://localhost")
        || lower.starts_with("http://[::1]"))
        && !lower.contains("example.com")
}

pub fn is_external_navigation_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

pub fn path_to_file_url(path: &Path) -> Result<String, NativeBridgeError> {
    let abs = fs::canonicalize(path).map_err(|error| {
        NativeBridgeError::read_failed(path.display().to_string(), error.to_string())
    })?;
    let path_str = abs.to_string_lossy().replace(' ', "%20");
    #[cfg(windows)]
    {
        return Ok(format!("file:///{}", path_str.replace('\\', "/")));
    }
    #[cfg(not(windows))]
    {
        Ok(format!("file://{path_str}"))
    }
}

pub fn render_locked_start_page_html(summary: &NativeStartPageSummary) -> String {
    let refresh_meta = packaged_start_page_refresh_meta(summary);
    let badge = if summary.browsing_locked {
        r#"<p class="badge locked">Browsing locked</p>"#
    } else {
        r#"<p class="badge">Tor proxy ready</p>"#
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  {refresh_meta}
  <title>{title}</title>
  <style>
    :root {{ color-scheme: dark; font-family: system-ui, sans-serif; }}
    body {{ margin: 0; background: #11151c; color: #e8edf5; }}
    main {{ max-width: 42rem; margin: 0 auto; padding: 2.5rem 1.5rem; }}
    h1 {{ font-size: 1.35rem; margin: 0 0 1rem; }}
    p {{ line-height: 1.55; margin: 0 0 1rem; color: #c5d0df; }}
    .badge {{ display: inline-block; padding: 0.2rem 0.55rem; border-radius: 999px; background: #2a3342; font-size: 0.8rem; }}
    .locked {{ color: #ffb86b; }}
    footer {{ margin-top: 2rem; font-size: 0.85rem; color: #8b97a8; }}
  </style>
</head>
<body>
  <main>
    {badge}
    <h1>{title}</h1>
    <p>{message}</p>
    <p><strong>Tor status:</strong> {tor_status} — {tor_message}</p>
    <p><strong>SOCKS status:</strong> {socks_status}</p>
    <p><strong>CEF proxy status:</strong> {cef_proxy_status}</p>
    <p><strong>Browsing state:</strong> {browsing_state}</p>
    <p><strong>Start page state:</strong> {page_state}</p>
    <footer>{disclaimer}</footer>
  </main>
</body>
</html>
"#,
        badge = badge,
        title = html_escape(&summary.user_facing_title),
        message = html_escape(&summary.user_facing_message),
        tor_status = html_escape(&summary.tor_status.tor_status),
        tor_message = html_escape(&summary.tor_status.user_safe_message),
        socks_status = html_escape(&packaged_socks_status_label(summary)),
        cef_proxy_status = html_escape(&packaged_cef_proxy_status_label(summary)),
        browsing_state = html_escape(&packaged_browsing_state_label(summary)),
        page_state = html_escape(&summary.page_state),
        disclaimer = html_escape(&summary.warning_disclaimer),
    )
}

fn packaged_socks_status_label(summary: &NativeStartPageSummary) -> String {
    if summary.tor_status.socks_ready {
        format!(
            "ready (local {}:{})",
            summary.tor_status.socks_host, summary.tor_status.socks_port
        )
    } else {
        "not ready".to_string()
    }
}

fn packaged_cef_proxy_status_label(summary: &NativeStartPageSummary) -> String {
    if summary.tor_status.cef_proxy_applied {
        "applied".to_string()
    } else if summary.tor_status.cef_proxy_status.is_empty()
        || summary.tor_status.cef_proxy_status == "not_configured"
    {
        if summary.tor_status.socks_ready && summary.tor_status.tor_status == "ready" {
            "pending".to_string()
        } else {
            "not ready".to_string()
        }
    } else {
        summary.tor_status.cef_proxy_status.clone()
    }
}

fn packaged_browsing_state_label(summary: &NativeStartPageSummary) -> String {
    if summary.browsing_locked {
        "locked".to_string()
    } else {
        "enabled (private-alpha, main window only)".to_string()
    }
}

fn packaged_path_a_enabled() -> bool {
    match std::env::var("LTOR_PACKAGED_PATH_A") {
        Ok(value) => matches!(value.trim(), "1" | "true" | "yes" | "YES" | "TRUE"),
        Err(_) => false,
    }
}

fn packaged_start_page_refresh_meta(summary: &NativeStartPageSummary) -> String {
    if !packaged_path_a_enabled() || !summary.browsing_locked {
        return String::new();
    }

    match summary.tor_status.tor_status.as_str() {
        "starting" | "bootstrapping" => r#"<meta http-equiv="refresh" content="2" />"#.to_string(),
        "ready"
            if summary.page_state == "locked_tor_ready_pending_browsing_validation"
                || summary.page_state == "locked_tor_ready_pending_cef_proxy_validation"
                || summary.page_state == "locked_cef_proxy_applying" =>
        {
            r#"<meta http-equiv="refresh" content="3" />"#.to_string()
        }
        "failed" | "stopped" => String::new(),
        _ => String::new(),
    }
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_plan_uses_about_blank() {
        let plan = CefStartPagePlan::default_about_blank_plan().expect("default plan should build");

        assert_eq!(plan.source, CefStartPageSource::AboutBlank);
        assert_eq!(plan.configured_start_page, "about:blank");
        assert_eq!(plan.resolved_target, "about:blank");
        assert_eq!(plan.load_mode, CefStartPageLoadMode::PlaceholderOnly);
        assert!(plan.action_gate_before_start_page);
        assert!(plan.does_not_use_external_url_by_default());
    }

    #[test]
    fn external_url_is_not_default_start_page() {
        let plan = CefStartPagePlan::default_about_blank_plan().expect("default plan should build");

        assert!(!is_external_navigation_url(&plan.resolved_target));
        assert_eq!(
            classify_start_page_gate("https://example.com", true),
            ("defer".to_string(), "tor_not_ready".to_string())
        );
    }

    #[test]
    fn action_gate_allows_local_start_page_before_external_navigation() {
        let local = "file:///tmp/build/local-cef-demo/generated/ltor-start-page.html";
        assert!(is_ltor_local_start_page_url(local));
        assert_eq!(
            classify_start_page_gate(local, true),
            ("allow".to_string(), "local_start_page".to_string())
        );
        assert_eq!(
            classify_start_page_gate("https://example.com", true),
            ("defer".to_string(), "tor_not_ready".to_string())
        );
    }

    #[test]
    fn browsing_remains_locked_in_default_generated_page() {
        let dir = std::env::temp_dir().join("ltor-cef-start-page-test");
        let _ = fs::remove_dir_all(&dir);
        let output = dir.join("ltor-start-page.html");
        let plan = CefStartPagePlan::prepare_generated_static_html(&output)
            .expect("generated start page should build");

        assert!(plan.browsing_locked);
        assert_eq!(plan.source, CefStartPageSource::GeneratedStatic);
        assert_eq!(plan.load_mode, CefStartPageLoadMode::LocalStaticReady);
        assert!(plan.resolved_target.starts_with("file://"));
        assert!(is_ltor_local_start_page_url(&plan.resolved_target));

        let html = fs::read_to_string(&output).expect("html should exist");
        assert!(html.contains("Browsing locked"));
        assert!(CefStartPagePlan::does_not_claim_guaranteed_anonymity_in_html(&html));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn generated_html_avoids_unsafe_anonymity_wording() {
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");
        let html = render_locked_start_page_html(&summary);

        assert!(CefStartPagePlan::does_not_claim_guaranteed_anonymity_in_html(&html));
        assert!(html.contains("does not guarantee anonymity"));
    }

    #[test]
    fn unsafe_file_urls_remain_blocked() {
        assert_eq!(
            classify_start_page_gate("file:///etc/passwd", true),
            ("block".to_string(), "unsafe_file_url".to_string())
        );
    }
}
