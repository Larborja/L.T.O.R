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

/// True when the trimmed input is an explicit `lethe:` / `lethe://` scheme URL.
#[allow(dead_code)] // mirrored for unit tests / docs parity with C++ normalize
pub fn is_explicit_lethe_scheme_url(url: &str) -> bool {
    url.trim().to_ascii_lowercase().starts_with("lethe:")
}

/// True for `lethe://home` with optional trailing slash / query / fragment only.
pub fn is_lethe_home_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("lethe://") else {
        return false;
    };
    if rest.contains('@') {
        return false;
    }
    let without_fragment = rest.split('#').next().unwrap_or("");
    let without_query = without_fragment.split('?').next().unwrap_or("");
    without_query == "home" || without_query == "home/"
}

#[allow(dead_code)] // used by normalize_user_navigation_target (test/docs mirror)
fn looks_like_domain_or_host(value: &str) -> bool {
    if value.is_empty() || value.contains(' ') {
        return false;
    }
    let Some(dot) = value.find('.') else {
        return false;
    };
    if dot == 0 || dot + 1 >= value.len() {
        return false;
    }
    value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | '/' | ':'))
}

#[allow(dead_code)] // used by normalize_user_navigation_target (test/docs mirror)
fn is_blocked_local_navigation_target(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    lower == "localhost"
        || lower.starts_with("localhost/")
        || lower.starts_with("localhost:")
        || lower.starts_with("127.0.0.1")
        || lower.starts_with("0.0.0.0")
}

/// Mirror of C++ `packaged_path_a_normalize_user_navigation_target`.
/// Returns `None` for empty / blocked targets (`file://`, `data:`, localhost).
/// Explicit `lethe:` URLs pass through as-is (fail closed via scheme handler, not search).
#[allow(dead_code)] // mirrored for unit tests / docs parity with C++ normalize
pub fn normalize_user_navigation_target(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("file://") || lower.starts_with("data:") {
        return None;
    }
    if lower.starts_with("lethe:") {
        return Some(trimmed.to_string());
    }
    if is_blocked_local_navigation_target(trimmed) {
        return None;
    }
    if lower.starts_with("https://") {
        return Some(trimmed.to_string());
    }
    if lower.starts_with("http://") {
        return Some(format!("https://{}", &trimmed[7..]));
    }
    if looks_like_domain_or_host(trimmed) {
        return Some(format!("https://{trimmed}"));
    }
    let encoded: String = trimmed
        .bytes()
        .map(|ch| match ch {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (ch as char).to_string()
            }
            b' ' => "%20".to_string(),
            _ => format!("%{ch:02X}"),
        })
        .collect();
    Some(format!("https://duckduckgo.com/?q={encoded}"))
}

pub fn is_ltor_local_start_page_url(url: &str) -> bool {
    if is_lethe_home_url(url) {
        return true;
    }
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
    if packaged_path_a_enabled() {
        return render_packaged_path_a_home_page_html(summary);
    }
    render_legacy_locked_start_page_html(summary)
}

fn render_legacy_locked_start_page_html(summary: &NativeStartPageSummary) -> String {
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
    <p><strong>Tor status:</strong> {tor_status}, {tor_message}</p>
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

fn render_packaged_path_a_home_page_html(summary: &NativeStartPageSummary) -> String {
    let refresh_meta = packaged_start_page_refresh_meta(summary);
    let (indicator_class, indicator_label, mode_label) = packaged_connection_indicator(summary);
    let search_hint = if summary.browsing_locked {
        "Search and address entry unlock after Tor SOCKS and CEF proxy are ready."
    } else {
        "Search or enter an address, routed through local Tor SOCKS (main window only)."
    };
    let search_disabled = if summary.browsing_locked {
        "disabled"
    } else {
        ""
    };
    let browsing_enabled_js = if summary.browsing_locked {
        "false"
    } else {
        "true"
    };
    format!(
        r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  {refresh_meta}
  <title>Lethe Browser</title>
  <style>
    :root {{
      color-scheme: dark;
      --bg: #0d0d0d;
      --panel: #151a22;
      --text: #e8edf5;
      --muted: #9aa7b8;
      --line: #2a3342;
      --accent: #d8dee9;
      --green: #3dd68c;
      --amber: #ffb86b;
      --red: #ff6b6b;
      font-family: "SF Pro Text", system-ui, -apple-system, sans-serif;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      min-height: 100vh;
      background: radial-gradient(circle at 50% -10%, #1a2230 0%, var(--bg) 55%);
      color: var(--text);
    }}
    .layout {{
      min-height: 100vh;
      display: grid;
      grid-template-columns: minmax(17rem, 22rem) 1fr;
    }}
    .status-panel {{
      border-right: 1px solid var(--line);
      background: rgba(21, 26, 34, 0.92);
      padding: 1.25rem 1rem;
      font-size: 0.82rem;
    }}
    .status-panel h2 {{
      margin: 0 0 0.75rem;
      font-size: 0.75rem;
      letter-spacing: 0.08em;
      text-transform: uppercase;
      color: var(--muted);
    }}
    .connection {{
      display: flex;
      align-items: center;
      gap: 0.55rem;
      margin-bottom: 1rem;
      padding: 0.65rem 0.75rem;
      border-radius: 0.65rem;
      background: #11151c;
      border: 1px solid var(--line);
    }}
    .dot {{
      width: 0.65rem;
      height: 0.65rem;
      border-radius: 999px;
      flex: 0 0 auto;
      background: var(--amber);
      box-shadow: 0 0 0.55rem rgba(255, 184, 107, 0.35);
    }}
    .dot.ready {{ background: var(--green); box-shadow: 0 0 0.55rem rgba(61, 214, 140, 0.35); }}
    .dot.failed {{ background: var(--red); box-shadow: 0 0 0.55rem rgba(255, 107, 107, 0.35); }}
    .status-row {{
      display: flex;
      justify-content: space-between;
      gap: 0.75rem;
      padding: 0.35rem 0;
      border-bottom: 1px solid rgba(42, 51, 66, 0.65);
    }}
    .status-row span:last-child {{ color: var(--muted); text-align: right; }}
    .home {{
      display: flex;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      padding: 2rem 1.5rem 3rem;
      text-align: center;
    }}
    .brand {{
      margin-bottom: 2rem;
    }}
    .brand svg {{
      width: 4.5rem;
      height: auto;
      color: var(--accent);
      margin-bottom: 1rem;
    }}
    .brand h1 {{
      margin: 0 0 0.35rem;
      font-size: 2rem;
      font-weight: 600;
      letter-spacing: -0.02em;
    }}
    .tagline {{
      margin: 0;
      color: var(--muted);
      font-size: 0.95rem;
      max-width: 28rem;
    }}
    .search-wrap {{
      width: min(42rem, 100%);
    }}
    .search-form {{
      display: flex;
      gap: 0.5rem;
      padding: 0.45rem;
      border-radius: 999px;
      background: rgba(21, 26, 34, 0.95);
      border: 1px solid var(--line);
      box-shadow: 0 10px 30px rgba(0, 0, 0, 0.25);
    }}
    .search-form input {{
      flex: 1;
      border: 0;
      outline: none;
      background: transparent;
      color: var(--text);
      font-size: 1rem;
      padding: 0.75rem 1rem;
    }}
    .search-form input:disabled {{
      opacity: 0.55;
    }}
    .search-form button {{
      border: 0;
      border-radius: 999px;
      padding: 0.75rem 1.2rem;
      background: #2f81f7;
      color: white;
      font-weight: 600;
      cursor: pointer;
    }}
    .search-form button:disabled {{
      opacity: 0.45;
      cursor: not-allowed;
    }}
    .search-hint, .disclaimer {{
      margin: 0.85rem 0 0;
      color: var(--muted);
      font-size: 0.85rem;
      line-height: 1.45;
    }}
    .disclaimer {{
      margin-top: 2rem;
      max-width: 40rem;
    }}
    @media (max-width: 860px) {{
      .layout {{ grid-template-columns: 1fr; }}
      .status-panel {{ border-right: 0; border-bottom: 1px solid var(--line); }}
    }}
  </style>
</head>
<body>
  <div class="layout">
    <aside class="status-panel" aria-label="Connection status">
      <h2>Connection</h2>
      <div class="connection">
        <span class="dot {indicator_class}" aria-hidden="true"></span>
        <div>
          <strong>{indicator_label}</strong>
          <div style="color: var(--muted); font-size: 0.78rem;">{mode_label}</div>
        </div>
      </div>
      <div class="status-row"><strong>Tor</strong><span>{tor_status}</span></div>
      <div class="status-row"><strong>SOCKS</strong><span>{socks_status}</span></div>
      <div class="status-row"><strong>CEF proxy</strong><span>{cef_proxy_status}</span></div>
      <div class="status-row"><strong>Browsing</strong><span>{browsing_state}</span></div>
      <div class="status-row"><strong>Updated</strong><span id="status-updated">now</span></div>
    </aside>
    <main class="home">
      <div class="brand">
        <svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 28 22" role="img" aria-label="Lethe Browser">
          <rect x="0" y="0" width="28" height="3.5" fill="currentColor"/>
          <rect x="0" y="9" width="18" height="3.5" fill="currentColor" opacity="0.62"/>
          <rect x="0" y="18" width="10" height="3.5" fill="currentColor" opacity="0.28"/>
        </svg>
        <h1>Lethe Browser</h1>
        <p class="tagline">Cross the river of forgetfulness. Leave no digital tracks behind.</p>
      </div>
      <div class="search-wrap">
        <form id="lethe-search-form" class="search-form" action="#" method="get">
          <input id="lethe-search-input" type="text" placeholder="Search the web or enter an address" autocomplete="off" {search_disabled} />
          <button type="submit" {search_disabled}>Search</button>
        </form>
        <p class="search-hint">{search_hint}</p>
      </div>
      <p class="disclaimer">{disclaimer}</p>
    </main>
  </div>
  <script>
    (function() {{
      console.log('home_search_dom_ready');
      var letheBrowsingEnabled = {browsing_enabled_js};
      if (letheBrowsingEnabled) {{
        console.log('home_search_input_enabled');
      }}

      function letheLog(marker) {{
        try {{ console.log(marker); }} catch (ignored) {{}}
      }}

      function letheResolveNavigationTarget(query) {{
        var trimmed = (query || '').trim();
        if (!trimmed) {{
          return null;
        }}
        if (/^(file:|data:)/i.test(trimmed)) {{
          return null;
        }}
        if (/^(lethe:)/i.test(trimmed)) {{
          return trimmed;
        }}
        if (/^(localhost|127\.0\.0\.1|0\.0\.0\.0)([:\/]|$)/i.test(trimmed)) {{
          return null;
        }}
        if (/^https?:\/\//i.test(trimmed)) {{
          return trimmed;
        }}
        if (/^[\w.-]+\.[a-z]{{2,}}(?:\/[^\s]*)?$/i.test(trimmed)) {{
          return 'https://' + trimmed.replace(/^\/+/, '');
        }}
        return 'https://duckduckgo.com/?q=' + encodeURIComponent(trimmed);
      }}

      function lethePersistSearchDraft(value) {{
        try {{
          sessionStorage.setItem('lethe-search-draft', value || '');
        }} catch (ignored) {{}}
      }}

      function letheRestoreSearchDraft(input) {{
        if (!input) {{
          return;
        }}
        try {{
          var draft = sessionStorage.getItem('lethe-search-draft');
          if (draft) {{
            input.value = draft;
          }}
        }} catch (ignored) {{}}
      }}

      function letheClearSearchDraft() {{
        try {{
          sessionStorage.removeItem('lethe-search-draft');
        }} catch (ignored) {{}}
      }}

      function letheDisableAutoRefreshWhenEnabled() {{
        if (!letheBrowsingEnabled) {{
          return;
        }}
        document.querySelectorAll('meta[http-equiv="refresh"]').forEach(function(meta) {{
          meta.parentNode.removeChild(meta);
        }});
      }}

      function letheEnableSearchControls(form, input) {{
        if (!letheBrowsingEnabled || !form || !input) {{
          return;
        }}
        input.disabled = false;
        var button = form.querySelector('button[type="submit"]');
        if (button) {{
          button.disabled = false;
        }}
        letheLog('home_search_input_enabled');
      }}

      function letheScheduleRecoveryReload() {{
        if (letheBrowsingEnabled) {{
          return;
        }}
        try {{ console.log('lethe_recovery_poll_scheduled'); }} catch (ignored) {{}}
        setTimeout(function() {{
          if (letheBrowsingEnabled) {{
            return;
          }}
          try {{ console.log('lethe_recovery_reload_triggered'); }} catch (ignored) {{}}
          try {{ window.location.reload(); }} catch (ignored) {{}}
        }}, 3500);
      }}

      function letheShowSearchStatus(message) {{
        var hint = document.querySelector('.search-hint');
        if (hint && message) {{
          hint.textContent = message;
        }}
      }}

      function letheDispatchSearchTarget(target) {{
        var available = typeof window.letheSubmitSearchTarget === 'function';
        letheLog('home_search_ipc_available: ' + available);
        if (available) {{
          letheLog('home_search_ipc_send_attempted: ' + target);
          window.letheSubmitSearchTarget(target);
          return true;
        }}
        return false;
      }}

      function letheSubmitHomeSearch(event) {{
        if (event) {{
          try {{ event.preventDefault(); }} catch (ignored) {{}}
        }}
        letheLog('home_search_js_submit_started');
        var form = document.getElementById('lethe-search-form');
        var input = document.getElementById('lethe-search-input');
        if (!form || !input) {{
          return false;
        }}
        if (!letheBrowsingEnabled) {{
          letheShowSearchStatus('Browsing unlocks after Tor SOCKS and CEF proxy are ready.');
          return false;
        }}
        var raw = input.value;
        letheLog('home_search_js_target_raw: ' + raw);
        var target = letheResolveNavigationTarget(raw);
        letheLog('home_search_js_target_normalized: ' + (target || '(null)'));
        if (!target) {{
          letheShowSearchStatus('Enter a search phrase or web address.');
          return false;
        }}
        letheClearSearchDraft();
        if (letheDispatchSearchTarget(target)) {{
          letheLog('home_search_navigation_dispatched: ' + target);
          return false;
        }}
        if (letheBrowsingEnabled) {{
          letheLog('home_search_direct_fallback_used: ' + target);
          window.location.href = target;
          return false;
        }}
        letheShowSearchStatus('Search bridge unavailable. Reload the Lethe home page.');
        return false;
      }}

      var updated = document.getElementById('status-updated');
      if (updated) {{
        updated.textContent = new Date().toLocaleTimeString();
      }}
      var form = document.getElementById('lethe-search-form');
      var input = document.getElementById('lethe-search-input');
      var button = form ? form.querySelector('button[type="submit"]') : null;
      var searchWrap = document.querySelector('.search-wrap');
      letheLog('home_search_form_found: ' + !!form);
      letheLog('home_search_input_found: ' + !!input);
      letheLog('home_search_button_found: ' + !!button);
      if (!form || !input) {{
        return;
      }}
      letheDisableAutoRefreshWhenEnabled();
      letheEnableSearchControls(form, input);
      letheRestoreSearchDraft(input);
      if (!letheBrowsingEnabled) {{
        letheScheduleRecoveryReload();
      }}
      input.addEventListener('input', function() {{
        lethePersistSearchDraft(input.value);
      }});
      form.addEventListener('submit', function(event) {{
        letheSubmitHomeSearch(event);
      }});
      letheLog('home_search_submit_listener_attached');
      if (button) {{
        button.addEventListener('click', function(event) {{
          letheSubmitHomeSearch(event);
        }});
        letheLog('home_search_button_click_listener_attached');
      }}
      input.addEventListener('keydown', function(event) {{
        if (event.key === 'Enter') {{
          letheSubmitHomeSearch(event);
        }}
      }});
      letheLog('home_search_enter_listener_attached');
      if (searchWrap) {{
        searchWrap.addEventListener('click', function(event) {{
          if (event.target === searchWrap || event.target.closest('.search-form')) {{
            try {{ input.focus(); }} catch (ignored) {{}}
          }}
        }});
      }}
      var searchFormEl = document.querySelector('.search-form');
      if (searchFormEl) {{
        searchFormEl.addEventListener('click', function(event) {{
          if (event.target === searchFormEl) {{
            try {{ input.focus(); }} catch (ignored) {{}}
          }}
        }});
      }}
    }})();
  </script>
</body>
</html>
"##,
        refresh_meta = refresh_meta,
        indicator_class = indicator_class,
        indicator_label = html_escape(indicator_label),
        mode_label = html_escape(mode_label),
        tor_status = html_escape(&summary.tor_status.tor_status),
        socks_status = html_escape(&packaged_socks_status_label(summary)),
        cef_proxy_status = html_escape(&packaged_cef_proxy_status_label(summary)),
        browsing_state = html_escape(&packaged_browsing_state_label(summary)),
        search_hint = html_escape(search_hint),
        search_disabled = search_disabled,
        browsing_enabled_js = browsing_enabled_js,
        disclaimer = html_escape(&summary.warning_disclaimer),
    )
}

fn packaged_connection_indicator(
    summary: &NativeStartPageSummary,
) -> (&'static str, &'static str, &'static str) {
    if summary.tor_status.cef_proxy_status == "failed" {
        return (
            "failed",
            "Proxy connection failed",
            "Private alpha, browsing locked until proxy recovers",
        );
    }
    if summary.tor_status.tor_status == "failed" {
        return ("failed", "Connection failed", "Private alpha, Tor routed");
    }
    if !summary.browsing_locked
        && summary.tor_status.cef_proxy_applied
        && summary.tor_status.can_browse
    {
        return (
            "ready",
            "Tor browsing enabled",
            "Private alpha, main window only",
        );
    }
    if summary.tor_status.tor_status == "ready" && summary.tor_status.socks_ready {
        return ("", "Finishing proxy setup", "Private alpha, Tor routed");
    }
    (
        "",
        "Connecting through Tor",
        "Private alpha, browsing locked",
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
    if summary.tor_status.cef_proxy_status == "failed" {
        if summary.tor_status.readiness_state == "cef_proxy_apply_timeout"
            || summary.tor_status.error_message == "cef_proxy_apply_timeout"
        {
            return "failed (timed out)".to_string();
        }
        return "failed (proxy connection)".to_string();
    }
    if summary.tor_status.cef_proxy_applied {
        "applied".to_string()
    } else if summary.tor_status.cef_proxy_status == "applying" {
        "applying".to_string()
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
    if summary.tor_status.cef_proxy_status == "failed" {
        return "locked until proxy recovers".to_string();
    }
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
                || summary.page_state == "locked_cef_proxy_applying"
                || summary.tor_status.cef_proxy_status == "pending"
                || summary.tor_status.cef_proxy_status == "applying" =>
        {
            r#"<meta http-equiv="refresh" content="2" />"#.to_string()
        }
        "ready" if summary.tor_status.cef_proxy_status == "failed" => {
            r#"<meta http-equiv="refresh" content="3" />"#.to_string()
        }
        "failed" | "stopped" => r#"<meta http-equiv="refresh" content="3" />"#.to_string(),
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
    fn lethe_home_url_is_recognized_as_local_start_page() {
        // Scheme registration flags (C++ OnRegisterCustomSchemes) are
        // STANDARD|SECURE|CORS_ENABLED|FETCH_ENABLED — not LOCAL/CSP_BYPASSING.
        // Asserted by scripts/check-v0.1.3-lethe-home-internal-url.sh.
        for url in [
            "lethe://home",
            "lethe://home/",
            "lethe://home?x=1",
            "lethe://home/?q=1",
            "LETHE://HOME",
        ] {
            assert!(is_lethe_home_url(url), "url={url}");
            assert!(is_ltor_local_start_page_url(url), "url={url}");
            assert_eq!(
                classify_start_page_gate(url, true),
                ("allow".to_string(), "local_start_page".to_string())
            );
        }
    }

    #[test]
    fn unknown_lethe_routes_are_not_local_start_pages() {
        for url in [
            "lethe://evil",
            "lethe://home/extra",
            "lethe://home/../passwd",
            "lethe://homes",
            "lethe://nav",
            "lethe://",
        ] {
            assert!(!is_lethe_home_url(url), "url={url}");
            assert!(!is_ltor_local_start_page_url(url), "url={url}");
        }
    }

    #[test]
    fn normalize_classifies_lethe_urls_not_as_search() {
        assert_eq!(
            normalize_user_navigation_target("lethe://home"),
            Some("lethe://home".to_string())
        );
        assert!(is_lethe_home_url(
            normalize_user_navigation_target("lethe://home")
                .as_deref()
                .unwrap()
        ));
        assert_eq!(
            normalize_user_navigation_target("lethe://something-that-does-not-exist"),
            Some("lethe://something-that-does-not-exist".to_string())
        );
        assert!(is_explicit_lethe_scheme_url(
            "lethe://something-that-does-not-exist"
        ));
        let unknown = normalize_user_navigation_target("lethe://something-that-does-not-exist")
            .expect("unknown lethe url");
        assert!(!unknown.contains("duckduckgo.com"));
        assert!(!unknown.contains("google.com"));
        assert!(is_explicit_lethe_scheme_url(&unknown));

        let phrase = normalize_user_navigation_target("nottingham weather").expect("phrase");
        assert!(phrase.starts_with("https://duckduckgo.com/?q="));
        assert!(
            phrase.contains("nottingham")
                || phrase.contains("Nottingham")
                || phrase.contains("%20")
        );

        assert_eq!(
            normalize_user_navigation_target("https://example.com"),
            Some("https://example.com".to_string())
        );
        assert_eq!(normalize_user_navigation_target("file:///etc/passwd"), None);
        assert_eq!(normalize_user_navigation_target("data:text/html,hi"), None);
        assert!(!is_explicit_lethe_scheme_url("https://example.com"));
    }

    #[test]
    fn packaged_home_js_passes_through_lethe_scheme() {
        std::env::set_var("LTOR_PACKAGED_PATH_A", "1");
        let summary =
            NativeStartPageSummary::default_placeholder_summary().expect("summary should build");
        let html = render_locked_start_page_html(&summary);
        assert!(html.contains("/^(file:|data:)/i.test(trimmed)"));
        assert!(html.contains("/^(lethe:)/i.test(trimmed)"));
        assert!(html.contains("return trimmed;"));
        assert!(!html.contains("/^(file:|data:|lethe:)/i.test(trimmed)"));
    }

    #[test]
    fn lethe_home_does_not_enable_clearnet_start_page() {
        assert!(!is_ltor_local_start_page_url("https://example.com"));
        assert!(!is_ltor_local_start_page_url("http://example.com"));
        assert_eq!(
            classify_start_page_gate("https://example.com", true),
            ("defer".to_string(), "tor_not_ready".to_string())
        );
    }

    #[test]
    fn packaged_home_page_renders_search_form() {
        std::env::set_var("LTOR_PACKAGED_PATH_A", "1");
        let dir = std::env::temp_dir().join("ltor-cef-start-page-packaged-test");
        let _ = fs::remove_dir_all(&dir);
        let output = dir.join("ltor-start-page.html");
        let plan = CefStartPagePlan::prepare_generated_static_html(&output)
            .expect("generated start page should build");

        assert!(plan.browsing_locked);
        let html = fs::read_to_string(&output).expect("html should exist");
        assert!(html.contains("Lethe Browser"));
        assert!(html.contains("lethe-search-form"));
        assert!(html.contains("letheResolveNavigationTarget"));
        assert!(html.contains("letheSubmitHomeSearch"));
        assert!(html.contains("letheSubmitSearchTarget"));
        assert!(html.contains("letheDispatchSearchTarget"));
        assert!(html.contains("letheBrowsingEnabled"));
        assert!(html.contains("duckduckgo.com"));
        assert!(!html.contains('\u{2014}'));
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

    #[test]
    fn packaged_home_page_attaches_search_handlers_when_locked() {
        std::env::set_var("LTOR_PACKAGED_PATH_A", "1");
        let dir = std::env::temp_dir().join("ltor-cef-start-page-packaged-locked-handlers");
        let _ = fs::remove_dir_all(&dir);
        let output = dir.join("ltor-start-page.html");
        CefStartPagePlan::prepare_generated_static_html(&output)
            .expect("generated start page should build");
        let html = fs::read_to_string(&output).expect("html should exist");
        assert!(html.contains("addEventListener('submit'"));
        assert!(html.contains("letheSubmitHomeSearch"));
        let direct_https_assign = ["window.location", ".assign"].concat();
        assert!(!html.contains(&direct_https_assign));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn packaged_home_page_ready_summary_enables_search_input() {
        std::env::set_var("LTOR_PACKAGED_PATH_A", "1");
        let summary = NativeStartPageSummary::ready_placeholder_summary_for_tests()
            .expect("ready summary should build");
        let html = render_locked_start_page_html(&summary);
        assert!(!summary.browsing_locked);
        assert!(!html.contains("type=\"submit\" disabled"));
        assert!(html.contains("letheBrowsingEnabled = true"));
        assert!(html.contains("letheDispatchSearchTarget"));
    }
}
