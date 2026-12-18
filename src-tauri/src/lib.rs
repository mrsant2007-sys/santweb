mod ai;
mod privacy;
mod storage;

use ai::{AiReply, ProposedAction};
use serde::Serialize;
use std::sync::Mutex;
use storage::{
    default_workspaces, load_bookmarks, load_history, load_session, load_settings, now_unix_ms,
    record_history_entry, save_bookmarks, save_history, save_session, save_settings, AiSettings,
    Bookmark, BrowserSettings, HistoryEntry, PrivacySettings, SavedTab, SessionData, Workspace,
    DEFAULT_SEARCH_ENGINE, DEFAULT_THEME, DEFAULT_WORKSPACE_ID,
};
use tauri::{AppHandle, Emitter, Manager, State, Url, Webview, WebviewUrl};

#[cfg(not(any(target_os = "android", target_os = "ios")))]
use tauri::{
    webview::{PageLoadEvent, WebviewBuilder},
    window::WindowBuilder,
    LogicalPosition, LogicalSize, Window, WindowEvent,
};

#[cfg(any(target_os = "android", target_os = "ios"))]
use tauri::WebviewWindowBuilder;

const START_PAGE_URL: &str = "santweb://start";
const START_PAGE_TITLE: &str = "New Tab";

#[cfg(all(not(any(target_os = "android", target_os = "ios")), target_os = "windows"))]
const CHROME_HEIGHT: f64 = 92.0;
#[cfg(all(not(any(target_os = "android", target_os = "ios")), not(target_os = "windows")))]
const CHROME_HEIGHT: f64 = 82.0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LEFT_RAIL_WIDTH: f64 = 0.0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const SIDEBAR_WIDTH: f64 = 340.0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const INITIAL_WIDTH: f64 = 1280.0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const INITIAL_HEIGHT: f64 = 800.0;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const MAX_LIVE_WEBVIEWS: usize = 12;

fn is_protected_live_url(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let h = host.to_ascii_lowercase();
    const PROTECTED_DOMAINS: &[&str] = &[
        "discord.com",
        "discordapp.com",
        "meet.google.com",
        "zoom.us",
        "teams.microsoft.com",
        "teams.live.com",
        "web.whatsapp.com",
        "web.telegram.org",
        "app.slack.com",
        "slack.com",
        "meet.jit.si",
        "whereby.com",
        "gather.town",
        "open.spotify.com",
        "music.youtube.com",
        "music.apple.com",
        "soundcloud.com",
        "twitch.tv",
    ];
    PROTECTED_DOMAINS
        .iter()
        .any(|d| h == *d || h.ends_with(&format!(".{}", d)))
}

const MAX_PENDING_ACTIONS: usize = 5;
const MAX_CLOSED_TABS: usize = 20;

#[cfg(target_os = "macos")]
mod macos_media {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};

    static MEDIA_PROMPTED: AtomicBool = AtomicBool::new(false);

    extern "C" {
        fn santweb_macos_configure_webview(wkwebview_ptr: *mut c_void);
        fn santweb_macos_request_media_permissions();
    }

    pub fn configure_webview(wkwebview_ptr: *mut c_void) {
        unsafe {
            santweb_macos_configure_webview(wkwebview_ptr);
        }
    }

    pub fn request_screen_capture_if_needed() {
        if !MEDIA_PROMPTED.swap(true, Ordering::SeqCst) {
            unsafe {
                santweb_macos_request_media_permissions();
            }
        }
    }
}

#[cfg(target_os = "ios")]
mod ios_bridge {
    use std::ffi::{c_char, CString};

    const TOP_INSET: f64 = 54.0;
    const BOTTOM_INSET: f64 = 76.0;

    extern "C" {
        fn santweb_ios_navigate(
            tab_id: *const c_char,
            url_str: *const c_char,
            is_private: bool,
            top_inset: f64,
            bottom_inset: f64,
        );
        fn santweb_ios_show_or_navigate(
            tab_id: *const c_char,
            url_str: *const c_char,
            is_private: bool,
            top_inset: f64,
            bottom_inset: f64,
        );
        fn santweb_ios_hide_all();
        fn santweb_ios_set_overlay_open(open: bool);
        fn santweb_ios_close_tab(tab_id: *const c_char);
        fn santweb_ios_go_back(tab_id: *const c_char);
        fn santweb_ios_go_forward(tab_id: *const c_char);
        fn santweb_ios_reload(tab_id: *const c_char);
        fn santweb_ios_stop(tab_id: *const c_char);
        fn santweb_ios_clear_data();
    }

    pub fn navigate(tab_id: &str, url: &str, is_private: bool) {
        if let (Ok(tid), Ok(u)) = (CString::new(tab_id), CString::new(url)) {
            unsafe {
                santweb_ios_navigate(tid.as_ptr(), u.as_ptr(), is_private, TOP_INSET, BOTTOM_INSET);
            }
        }
    }

    pub fn show_or_navigate(tab_id: &str, url: &str, is_private: bool) {
        if let (Ok(tid), Ok(u)) = (CString::new(tab_id), CString::new(url)) {
            unsafe {
                santweb_ios_show_or_navigate(
                    tid.as_ptr(),
                    u.as_ptr(),
                    is_private,
                    TOP_INSET,
                    BOTTOM_INSET,
                );
            }
        }
    }

    pub fn hide_all() {
        unsafe {
            santweb_ios_hide_all();
        }
    }

    pub fn set_overlay_open(open: bool) {
        unsafe {
            santweb_ios_set_overlay_open(open);
        }
    }

    pub fn close_tab(tab_id: &str) {
        if let Ok(tid) = CString::new(tab_id) {
            unsafe {
                santweb_ios_close_tab(tid.as_ptr());
            }
        }
    }

    pub fn go_back(tab_id: &str) {
        if let Ok(tid) = CString::new(tab_id) {
            unsafe {
                santweb_ios_go_back(tid.as_ptr());
            }
        }
    }

    pub fn go_forward(tab_id: &str) {
        if let Ok(tid) = CString::new(tab_id) {
            unsafe {
                santweb_ios_go_forward(tid.as_ptr());
            }
        }
    }

    pub fn reload(tab_id: &str) {
        if let Ok(tid) = CString::new(tab_id) {
            unsafe {
                santweb_ios_reload(tid.as_ptr());
            }
        }
    }

    pub fn stop(tab_id: &str) {
        if let Ok(tid) = CString::new(tab_id) {
            unsafe {
                santweb_ios_stop(tid.as_ptr());
            }
        }
    }

    pub fn clear_data() {
        unsafe {
            santweb_ios_clear_data();
        }
    }
}

#[derive(Clone, Serialize)]
struct TabMeta {
    id: String,
    url: String,
    title: String,
    is_loading: bool,
    is_secure: bool,
    is_private: bool,
    is_pinned: bool,
    is_hibernated: bool,
    workspace_id: String,
    last_active_at: u64,
    blocked_count: u32,
}

#[derive(Clone)]
struct ClosedTab {
    url: String,
    title: String,
    is_pinned: bool,
    workspace_id: String,
}

#[derive(Clone, Serialize)]
struct AiStatus {
    provider: String,
    model: String,
    has_api_key: bool,
}

#[derive(Clone, Serialize)]
struct BrowserSnapshot {
    tabs: Vec<TabMeta>,
    active_tab_id: String,
    workspaces: Vec<Workspace>,
    active_workspace_id: String,
    closed_tabs_count: usize,
    history: Vec<HistoryEntry>,
    bookmarks: Vec<Bookmark>,
    search_engine: String,
    theme: String,
    hibernation_minutes: u32,
    privacy: PrivacySettings,
    total_blocked: u64,
    ai: AiStatus,
    pending_actions: Vec<ProposedAction>,
}

#[derive(Clone, Serialize)]
struct NewsItem {
    title: String,
    url: String,
    source: String,
    published: String,
}

struct BrowserState {
    tabs: Vec<TabMeta>,
    active_tab_id: String,
    workspaces: Vec<Workspace>,
    active_workspace_id: String,
    closed_tabs: Vec<ClosedTab>,
    next_tab_num: u64,
    panel_open: bool,
    omnibox_height: f64,
    history: Vec<HistoryEntry>,
    bookmarks: Vec<Bookmark>,
    search_engine: String,
    theme: String,
    hibernation_minutes: u32,
    privacy: PrivacySettings,
    total_blocked: u64,
    ai: AiSettings,
    ai_has_api_key: bool,
    pending_actions: Vec<ProposedAction>,
    news_cache: Option<(u64, Vec<NewsItem>)>,
}

impl BrowserState {
    fn snapshot(&self) -> BrowserSnapshot {
        BrowserSnapshot {
            tabs: self.tabs.clone(),
            active_tab_id: self.active_tab_id.clone(),
            workspaces: self.workspaces.clone(),
            active_workspace_id: self.active_workspace_id.clone(),
            closed_tabs_count: self.closed_tabs.len(),
            history: self.history.clone(),
            bookmarks: self.bookmarks.clone(),
            search_engine: self.search_engine.clone(),
            theme: self.theme.clone(),
            hibernation_minutes: self.hibernation_minutes,
            privacy: self.privacy.clone(),
            total_blocked: self.total_blocked,
            ai: AiStatus {
                has_api_key: self.ai_has_api_key,
                provider: self.ai.provider.clone(),
                model: self.ai.model.clone(),
            },
            pending_actions: self.pending_actions.clone(),
        }
    }

    fn settings(&self) -> BrowserSettings {
        BrowserSettings {
            search_engine: self.search_engine.clone(),
            theme: self.theme.clone(),
            hibernation_minutes: self.hibernation_minutes,
            privacy: self.privacy.clone(),
            ai: self.ai.clone(),
        }
    }

    fn session_data(&self) -> SessionData {
        SessionData {
            workspaces: self.workspaces.clone(),
            active_workspace_id: self.active_workspace_id.clone(),
            tabs: self
                .tabs
                .iter()
                .filter(|t| !t.is_private)
                .map(|t| SavedTab {
                    url: t.url.clone(),
                    title: t.title.clone(),
                    is_pinned: t.is_pinned,
                    workspace_id: t.workspace_id.clone(),
                })
                .collect(),
        }
    }
}

fn ensure_chrome(webview: &Webview) -> Result<(), String> {
    if webview.label() != "chrome" {
        return Err("Akses ditolak.".to_string());
    }
    Ok(())
}

fn is_valid_theme(theme: &str) -> bool {
    matches!(theme, "azure" | "frost" | "monolith" | "glide" | "prism" | "arcane")
}

fn is_valid_search_engine(engine: &str) -> bool {
    matches!(
        engine,
        "duckduckgo"
            | "brave"
            | "startpage"
            | "ecosia"
            | "qwant"
            | "kagi"
            | "perplexity"
            | "google"
            | "bing"
            | "yandex"
    )
}

fn search_engine_home(engine: &str) -> &'static str {
    match engine {
        "brave" => "https://search.brave.com/",
        "startpage" => "https://www.startpage.com/",
        "ecosia" => "https://www.ecosia.org/",
        "qwant" => "https://www.qwant.com/",
        "kagi" => "https://kagi.com/",
        "perplexity" => "https://www.perplexity.ai/",
        "google" => "https://www.google.com/",
        "bing" => "https://www.bing.com/",
        "yandex" => "https://yandex.com/",
        _ => "https://duckduckgo.com/",
    }
}

fn search_engine_query_url(engine: &str, encoded_query: &str) -> Url {
    let mut url = Url::parse(search_engine_home(engine)).expect("home URL harus valid");
    match engine {
        "brave" | "ecosia" | "kagi" | "perplexity" | "google" | "bing" => {
            url.set_path("/search");
            url.set_query(Some(&format!("q={}", encoded_query)));
        }
        "startpage" => {
            url.set_path("/do/search");
            url.set_query(Some(&format!("q={}", encoded_query)));
        }
        "yandex" => {
            url.set_path("/search/");
            url.set_query(Some(&format!("text={}", encoded_query)));
        }
        _ => {
            url.set_query(Some(&format!("q={}", encoded_query)));
        }
    }
    url
}

fn label_from_url(url: &Url) -> String {
    let Some(raw_host) = url.host_str() else {
        return "New Tab".to_string();
    };
    let host = raw_host.to_ascii_lowercase();
    let trimmed = host.trim_start_matches("www.");

    // Clean display names for popular websites (no raw .com / subdomains)
    const BRAND_EXACT: &[(&str, &str)] = &[
        ("music.youtube.com", "YouTube Music"),
        ("mail.google.com", "Gmail"),
        ("drive.google.com", "Google Drive"),
        ("docs.google.com", "Google Docs"),
        ("sheets.google.com", "Google Sheets"),
        ("slides.google.com", "Google Slides"),
        ("meet.google.com", "Google Meet"),
        ("news.google.com", "Google News"),
        ("calendar.google.com", "Google Calendar"),
        ("maps.google.com", "Google Maps"),
        ("translate.google.com", "Google Translate"),
        ("gemini.google.com", "Gemini"),
        ("web.whatsapp.com", "WhatsApp"),
        ("web.telegram.org", "Telegram"),
        ("open.spotify.com", "Spotify"),
        ("chat.openai.com", "ChatGPT"),
    ];
    for (h, name) in BRAND_EXACT {
        if trimmed == *h {
            return (*name).to_string();
        }
    }

    const BRAND_ROOT: &[(&str, &str)] = &[
        ("youtube.com", "YouTube"),
        ("youtu.be", "YouTube"),
        ("discord.com", "Discord"),
        ("discordapp.com", "Discord"),
        ("github.com", "GitHub"),
        ("google.com", "Google"),
        ("chatgpt.com", "ChatGPT"),
        ("openai.com", "OpenAI"),
        ("claude.ai", "Claude"),
        ("perplexity.ai", "Perplexity"),
        ("duckduckgo.com", "DuckDuckGo"),
        ("notion.so", "Notion"),
        ("notion.site", "Notion"),
        ("x.com", "X"),
        ("twitter.com", "X"),
        ("instagram.com", "Instagram"),
        ("tiktok.com", "TikTok"),
        ("facebook.com", "Facebook"),
        ("whatsapp.com", "WhatsApp"),
        ("telegram.org", "Telegram"),
        ("spotify.com", "Spotify"),
        ("reddit.com", "Reddit"),
        ("linkedin.com", "LinkedIn"),
        ("netflix.com", "Netflix"),
        ("twitch.tv", "Twitch"),
        ("figma.com", "Figma"),
        ("vercel.com", "Vercel"),
        ("canva.com", "Canva"),
        ("zoom.us", "Zoom"),
        ("slack.com", "Slack"),
        ("linear.app", "Linear"),
        ("wikipedia.org", "Wikipedia"),
        ("stackoverflow.com", "Stack Overflow"),
        ("apple.com", "Apple"),
        ("microsoft.com", "Microsoft"),
        ("kompas.com", "Kompas"),
        ("cnnindonesia.com", "CNN Indonesia"),
        ("detik.com", "Detik"),
        ("tempo.co", "Tempo"),
        ("tokopedia.com", "Tokopedia"),
        ("shopee.co.id", "Shopee"),
        ("jkt48.com", "JKT48"),
    ];
    for (root, name) in BRAND_ROOT {
        if trimmed == *root || trimmed.ends_with(&format!(".{}", root)) {
            return (*name).to_string();
        }
    }

    // Generic fallback: strip common subdomains & TLD, then Title-Case
    let mut parts: Vec<&str> = trimmed.split('.').collect();
    while parts.len() > 2
        && matches!(
            parts[0],
            "www" | "m" | "mobile" | "accounts" | "account" | "auth" | "login" | "app" | "web" | "id" | "en"
        )
    {
        parts.remove(0);
    }

    let core = if parts.len() >= 3
        && matches!(parts[parts.len() - 2], "co" | "ac" | "or" | "go" | "sch" | "com" | "net" | "org")
    {
        parts[parts.len() - 3]
    } else if parts.len() >= 2 {
        parts[parts.len() - 2]
    } else {
        parts[0]
    };

    let titled: String = core
        .split(|c| c == '-' || c == '_')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ");

    if titled.is_empty() {
        trimmed.to_string()
    } else {
        titled
    }
}

fn percent_encode_query(input: &str) -> String {
    let mut encoded = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            b' ' => encoded.push('+'),
            _ => encoded.push_str(&format!("%{:02X}", byte)),
        }
    }
    encoded
}

fn is_local_host(host: &str) -> bool {
    host == "localhost" || host == "127.0.0.1" || host == "::1"
}

fn normalize_url(raw_input: &str, engine: &str, https_only: bool) -> Result<Url, String> {
    let trimmed = raw_input.trim();
    if trimmed.is_empty() {
        return Err("URL tidak boleh kosong.".to_string());
    }

    let mut parsed = if trimmed.contains("://") {
        Url::parse(trimmed).map_err(|_| "Format URL tidak valid.".to_string())?
    } else if !trimmed.contains(' ')
        && (trimmed.contains('.')
            || trimmed.starts_with("localhost")
            || trimmed.starts_with("127.0.0.1"))
    {
        let candidate = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
            format!("http://{}", trimmed)
        } else {
            format!("https://{}", trimmed)
        };
        Url::parse(&candidate).map_err(|_| "Format URL tidak valid.".to_string())?
    } else {
        search_engine_query_url(engine, &percent_encode_query(trimmed))
    };

    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(format!(
            "Skema '{}' tidak diizinkan. Gunakan http atau https.",
            parsed.scheme()
        ));
    }

    if https_only && parsed.scheme() == "http" {
        let host = parsed.host_str().unwrap_or_default();
        if !is_local_host(host) {
            let _ = parsed.set_scheme("https");
        }
    }

    Ok(parsed)
}

fn emit_state(app: &AppHandle) {
    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        guard.snapshot()
    };
    let _ = app.emit_to("chrome", "browser://state", snapshot);
}

fn broadcast_privacy_to_tabs(app: &AppHandle, tab_ids: &[String], cfg: &PrivacySettings) {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let disabled_norm: Vec<String> = cfg
            .disabled_hosts
            .iter()
            .map(|h| privacy::normalize_host(h))
            .collect();
        let disabled_json =
            serde_json::to_string(&disabled_norm).unwrap_or_else(|_| "[]".to_string());
        let js = format!(
            "window.__santwebUpdatePrivacy && window.__santwebUpdatePrivacy({{ blockAds: {}, blockTrackers: {}, block3pCookies: {}, disabledHosts: {} }});",
            cfg.ad_blocker_enabled,
            cfg.tracker_protection_enabled,
            cfg.block_third_party_cookies,
            disabled_json
        );
        for id in tab_ids {
            if let Some(wv) = app.get_webview(id) {
                let _ = wv.eval(&js);
            }
        }
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (app, tab_ids, cfg);
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn current_logical_size(window: &Window) -> LogicalSize<f64> {
    let scale_factor = window.scale_factor().unwrap_or(1.0);
    window
        .inner_size()
        .map(|phys| phys.to_logical(scale_factor))
        .unwrap_or_else(|_| LogicalSize::new(INITIAL_WIDTH, INITIAL_HEIGHT))
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn apply_layout(app: &AppHandle, window: &Window) {
    let logical = current_logical_size(window);
    if logical.width < 10.0 || logical.height < 10.0 {
        return;
    }
    let width = logical.width.max(1.0);
    let height = logical.height.max(1.0);

    let (active_tab_id, active_is_start, tab_ids, panel_open, omnibox_height) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        let is_start = guard
            .tabs
            .iter()
            .find(|t| t.id == guard.active_tab_id)
            .map(|t| t.url == START_PAGE_URL || t.is_hibernated)
            .unwrap_or(true);
        (
            guard.active_tab_id.clone(),
            is_start,
            guard.tabs.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            guard.panel_open,
            guard.omnibox_height,
        )
    };

    let sidebar_w = if panel_open {
        SIDEBAR_WIDTH.min((width * 0.42).max(280.0))
    } else {
        0.0
    };
    let max_drop = (height - CHROME_HEIGHT - 120.0).max(0.0);
    let top_y = CHROME_HEIGHT + omnibox_height.clamp(0.0, max_drop);
    let content_width = (width - LEFT_RAIL_WIDTH - sidebar_w).max(240.0);
    let content_height = (height - top_y).max(120.0);

    if let Some(chrome) = app.get_webview("chrome") {
        let _ = chrome.set_bounds(tauri::Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(width, height).into(),
        });
    }

    for tab_id in tab_ids {
        if let Some(wv) = app.get_webview(&tab_id) {
            if !active_is_start && tab_id == active_tab_id {
                let _ = wv.set_bounds(tauri::Rect {
                    position: LogicalPosition::new(LEFT_RAIL_WIDTH, top_y).into(),
                    size: LogicalSize::new(content_width, content_height).into(),
                });
                let _ = wv.show();
            } else {
                let _ = wv.hide();
            }
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn browser_user_agent() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Safari/605.1.15"
    }
    #[cfg(target_os = "windows")]
    {
        "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36"
    }
    #[cfg(target_os = "linux")]
    {
        "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36"
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Safari/605.1.15"
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn spawn_tab_webview(
    app: &AppHandle,
    window: &Window,
    tab_id: &str,
    url: Url,
    is_private: bool,
) -> Result<(), String> {
    let logical = current_logical_size(window);
    let width = (logical.width - LEFT_RAIL_WIDTH).max(240.0);
    let content_height = (logical.height - CHROME_HEIGHT).max(120.0);

    let privacy_cfg = {
        let state = app.state::<Mutex<BrowserState>>();
        let cfg = state.lock().unwrap().privacy.clone();
        cfg
    };

    let shield_script = privacy::build_shield_script(
        privacy_cfg.ad_blocker_enabled,
        privacy_cfg.tracker_protection_enabled,
        privacy_cfg.block_third_party_cookies,
        &privacy_cfg.disabled_hosts,
    );

    let nav_handle = app.clone();
    let nav_tab_id = tab_id.to_string();
    let load_handle = app.clone();
    let load_tab_id = tab_id.to_string();

    let is_meeting_url = is_protected_live_url(url.as_str());
    let builder = WebviewBuilder::new(tab_id, WebviewUrl::External(url))
        .user_agent(browser_user_agent())
        .incognito(is_private)
        .initialization_script_for_all_frames(shield_script)
        .on_navigation(move |target_url| {
            let scheme = target_url.scheme();
            let allowed_scheme = matches!(scheme, "http" | "https")
                || target_url.as_str() == "about:blank";
            if !allowed_scheme {
                return false;
            }

            let host = target_url.host_str().unwrap_or_default();
            let (blocked, upgrade_url) = {
                let state = nav_handle.state::<Mutex<BrowserState>>();
                let mut guard = state.lock().unwrap();
                let exempt = privacy::is_host_disabled(host, &guard.privacy.disabled_hosts);
                let should_block = !exempt
                    && !host.is_empty()
                    && privacy::is_blocked_host(
                        host,
                        guard.privacy.ad_blocker_enabled,
                        guard.privacy.tracker_protection_enabled,
                    );

                if should_block {
                    guard.total_blocked += 1;
                    if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == nav_tab_id) {
                        tab.blocked_count += 1;
                    }
                    (true, None)
                } else if guard.privacy.https_only && scheme == "http" && !is_local_host(host) {
                    let mut upgraded = target_url.clone();
                    let _ = upgraded.set_scheme("https");
                    (true, Some(upgraded))
                } else {
                    // Do not mutate tab URL/title or set is_loading here because on_navigation
                    // also fires for hidden background iframes (e.g. accounts.youtube.com)
                    // that never trigger top-level on_page_load(Finished).
                    (false, None)
                }
            };

            if let Some(https_url) = upgrade_url {
                if let Some(wv) = nav_handle.get_webview(&nav_tab_id) {
                    let _ = wv.navigate(https_url);
                }
                return false;
            }

            if blocked {
                emit_state(&nav_handle);
            }
            !blocked
        })
        .on_page_load(move |_wv, payload| {
            let is_loading = matches!(payload.event(), PageLoadEvent::Started);
            let url_ref = payload.url();
            let url_str = url_ref.to_string();
            if url_str == "about:blank" {
                return;
            }
            let title = label_from_url(url_ref);

            {
                let state = load_handle.state::<Mutex<BrowserState>>();
                let mut guard = state.lock().unwrap();
                let mut tab_is_private = is_private;
                if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == load_tab_id) {
                    tab.url = url_str.clone();
                    tab.title = title.clone();
                    tab.is_loading = is_loading;
                    tab.is_secure = url_ref.scheme() == "https";
                    tab.is_hibernated = false;
                    tab.last_active_at = now_unix_ms();
                    tab_is_private = tab.is_private;
                }
                if !is_loading
                    && !tab_is_private
                    && matches!(url_ref.scheme(), "http" | "https")
                {
                    record_history_entry(&mut guard.history, url_str, title);
                    save_history(&load_handle, &guard.history);
                    save_session(&load_handle, &guard.session_data());
                }
            }
            emit_state(&load_handle);
        });

    let child_wv = window
        .add_child(
            builder,
            LogicalPosition::new(LEFT_RAIL_WIDTH, CHROME_HEIGHT),
            LogicalSize::new(width, content_height),
        )
        .map_err(|e| format!("Gagal membuat tab webview: {}", e))?;

    #[cfg(target_os = "macos")]
    {
        let _ = child_wv.with_webview(|platform_wv| {
            macos_media::configure_webview(platform_wv.inner());
        });
        if is_meeting_url {
            macos_media::request_screen_capture_if_needed();
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (child_wv, is_meeting_url);
    }

    enforce_live_webview_cap(app, tab_id);
    Ok(())
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn enforce_live_webview_cap(app: &AppHandle, keep_tab_id: &str) {
    let to_close: Vec<String> = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let active_id = guard.active_tab_id.clone();

        let mut live_ids: Vec<(String, bool, bool, u64)> = guard
            .tabs
            .iter()
            .filter(|t| {
                t.url != START_PAGE_URL
                    && !t.is_hibernated
                    && app.get_webview(&t.id).is_some()
            })
            .map(|t| {
                (
                    t.id.clone(),
                    t.is_pinned,
                    is_protected_live_url(&t.url),
                    t.last_active_at,
                )
            })
            .collect();

        if live_ids.len() <= MAX_LIVE_WEBVIEWS {
            return;
        }

        let mut excess = live_ids.len() - MAX_LIVE_WEBVIEWS;
        // Sort non-pinned and non-protected tabs first, oldest last_active_at first
        live_ids.sort_by_key(|(_, is_pinned, is_protected, last_active)| {
            (*is_protected, *is_pinned, *last_active)
        });

        let mut evicted = Vec::new();
        for (id, is_pinned, is_protected, _) in live_ids {
            if excess == 0 {
                break;
            }
            if id == keep_tab_id || id == active_id || is_pinned || is_protected {
                continue;
            }
            if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == id) {
                tab.is_hibernated = true;
                tab.is_loading = false;
            }
            evicted.push(id);
            excess -= 1;
        }
        evicted
    };

    for id in to_close {
        if let Some(wv) = app.get_webview(&id) {
            let _ = wv.close();
        }
    }
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn wake_tab_if_needed(app: &AppHandle, tab_id: &str) -> Result<(), String> {
    let wake_info = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let now = now_unix_ms();
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.last_active_at = now;
            if tab.url != START_PAGE_URL && app.get_webview(tab_id).is_none() {
                tab.is_hibernated = false;
                tab.is_loading = true;
                Some((tab.url.clone(), tab.is_private))
            } else {
                tab.is_hibernated = false;
                None
            }
        } else {
            None
        }
    };

    if let Some((url_str, is_private)) = wake_info {
        if let (Ok(parsed), Some(window)) = (Url::parse(&url_str), app.get_window("main")) {
            spawn_tab_webview(app, &window, tab_id, parsed, is_private)?;
        }
    }
    Ok(())
}

#[tauri::command]
fn get_platform() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macos"
    }
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
    #[cfg(target_os = "ios")]
    {
        "ios"
    }
    #[cfg(target_os = "android")]
    {
        "android"
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux",
        target_os = "ios",
        target_os = "android"
    )))]
    {
        "unknown"
    }
}

#[tauri::command]
fn get_browser_state(
    webview: Webview,
    state: State<Mutex<BrowserState>>,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn create_tab(
    app: AppHandle,
    webview: Webview,
    url: Option<String>,
    is_private: Option<bool>,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let private_mode = is_private.unwrap_or(false);

    let (engine, https_only) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        (guard.search_engine.clone(), guard.privacy.https_only)
    };

    let target_url = match url {
        Some(raw) if !raw.trim().is_empty() => Some(normalize_url(&raw, &engine, https_only)?),
        _ => None,
    };

    let tab_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let id = format!("tab-{}", guard.next_tab_num);
        guard.next_tab_num += 1;
        let ws_id = guard.active_workspace_id.clone();
        let now = now_unix_ms();
        let (url_str, title_str, is_loading, is_secure) = match &target_url {
            Some(u) => (
                u.to_string(),
                label_from_url(u),
                cfg!(not(any(target_os = "android", target_os = "ios"))),
                u.scheme() == "https",
            ),
            None => (
                START_PAGE_URL.to_string(),
                START_PAGE_TITLE.to_string(),
                false,
                true,
            ),
        };
        guard.tabs.push(TabMeta {
            id: id.clone(),
            url: url_str,
            title: title_str,
            is_loading,
            is_secure,
            is_private: private_mode,
            is_pinned: false,
            is_hibernated: false,
            workspace_id: ws_id,
            last_active_at: now,
            blocked_count: 0,
        });
        guard.active_tab_id = id.clone();
        save_session(&app, &guard.session_data());
        id
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let window = app
            .get_window("main")
            .ok_or_else(|| "Main window tidak ditemukan.".to_string())?;
        if let Some(u) = target_url {
            spawn_tab_webview(&app, &window, &tab_id, u, private_mode)?;
        }
        apply_layout(&app, &window);
    }

    #[cfg(target_os = "ios")]
    {
        if let Some(u) = target_url {
            ios_bridge::navigate(&tab_id, u.as_str(), private_mode);
        } else {
            ios_bridge::hide_all();
        }
    }

    #[cfg(target_os = "android")]
    {
        let _ = (&tab_id, &target_url, private_mode);
    }

    emit_state(&app);

    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn switch_tab(
    app: AppHandle,
    webview: Webview,
    tab_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let switch_meta = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let ws_id = guard
            .tabs
            .iter()
            .find(|t| t.id == tab_id)
            .map(|t| t.workspace_id.clone())
            .ok_or_else(|| "Tab tidak ditemukan.".to_string())?;
        guard.active_tab_id = tab_id.clone();
        guard.active_workspace_id = ws_id;
        let now = now_unix_ms();
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.last_active_at = now;
            let was_hibernated = tab.is_hibernated;
            #[cfg(target_os = "ios")]
            {
                tab.is_hibernated = false;
            }
            (tab.url.clone(), tab.is_private, was_hibernated)
        } else {
            (START_PAGE_URL.to_string(), false, false)
        }
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = switch_meta;
        wake_tab_if_needed(&app, &tab_id)?;
        if let Some(window) = app.get_window("main") {
            apply_layout(&app, &window);
        }
    }

    #[cfg(target_os = "ios")]
    {
        let (url_str, is_private, _was_hibernated) = switch_meta;
        if url_str == START_PAGE_URL {
            ios_bridge::hide_all();
        } else {
            ios_bridge::show_or_navigate(&tab_id, &url_str, is_private);
        }
    }

    #[cfg(target_os = "android")]
    {
        let _ = switch_meta;
    }

    emit_state(&app);

    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn reorder_tabs(
    app: AppHandle,
    webview: Webview,
    from_id: String,
    to_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if from_id == to_id {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        return Ok(guard.snapshot());
    }

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let from_pos = guard.tabs.iter().position(|t| t.id == from_id);
        let to_pos = guard.tabs.iter().position(|t| t.id == to_id);
        if let (Some(f), Some(t)) = (from_pos, to_pos) {
            let tab = guard.tabs.remove(f);
            guard.tabs.insert(t, tab);
            save_session(&app, &guard.session_data());
        }
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn pin_tab(
    app: AppHandle,
    webview: Webview,
    tab_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if let Some(pos) = guard.tabs.iter().position(|t| t.id == tab_id) {
            let next_pinned = !guard.tabs[pos].is_pinned;
            guard.tabs[pos].is_pinned = next_pinned;
            let tab = guard.tabs.remove(pos);
            let insert_at = guard.tabs.iter().take_while(|t| t.is_pinned).count();
            guard.tabs.insert(insert_at, tab);
            save_session(&app, &guard.session_data());
        }
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn duplicate_tab(
    app: AppHandle,
    webview: Webview,
    tab_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let source = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        guard.tabs.iter().find(|t| t.id == tab_id).cloned()
    }
    .ok_or_else(|| "Tab tidak ditemukan.".to_string())?;

    let url_opt = if source.url == START_PAGE_URL {
        None
    } else {
        Some(source.url)
    };
    create_tab(app, webview, url_opt, Some(source.is_private)).await
}

#[tauri::command]
async fn hibernate_tab(
    app: AppHandle,
    webview: Webview,
    tab_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let can_hibernate = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if guard.active_tab_id == tab_id {
            return Err("Tab yang sedang aktif tidak dapat dihibernasi.".to_string());
        }
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == tab_id) {
            if tab.url == START_PAGE_URL {
                false
            } else {
                tab.is_hibernated = true;
                tab.is_loading = false;
                true
            }
        } else {
            return Err("Tab tidak ditemukan.".to_string());
        }
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if can_hibernate {
        if let Some(wv) = app.get_webview(&tab_id) {
            let _ = wv.close();
        }
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = can_hibernate;
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn hibernate_idle_tabs(
    app: AppHandle,
    webview: Webview,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let to_hibernate: Vec<String> = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if guard.hibernation_minutes == 0 {
            return Ok(guard.snapshot());
        }
        let threshold_ms = (guard.hibernation_minutes as u64) * 60_000;
        let now = now_unix_ms();
        let active_id = guard.active_tab_id.clone();
        let mut ids = Vec::new();
        for tab in guard.tabs.iter_mut() {
            if tab.id != active_id
                && !tab.is_pinned
                && !tab.is_hibernated
                && tab.url != START_PAGE_URL
                && !is_protected_live_url(&tab.url)
                && now.saturating_sub(tab.last_active_at) >= threshold_ms
            {
                tab.is_hibernated = true;
                tab.is_loading = false;
                ids.push(tab.id.clone());
            }
        }
        ids
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    for id in &to_hibernate {
        if let Some(wv) = app.get_webview(id) {
            let _ = wv.close();
        }
    }

    if !to_hibernate.is_empty() {
        emit_state(&app);
    }

    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn reopen_closed_tab(
    app: AppHandle,
    webview: Webview,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let popped = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.closed_tabs.pop()
    };

    let Some(closed) = popped else {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        return Ok(guard.snapshot());
    };

    let (engine, https_only) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        (guard.search_engine.clone(), guard.privacy.https_only)
    };

    let parsed = if closed.url == START_PAGE_URL {
        None
    } else {
        normalize_url(&closed.url, &engine, https_only).ok()
    };

    let tab_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let id = format!("tab-{}", guard.next_tab_num);
        guard.next_tab_num += 1;
        let ws_id = if guard.workspaces.iter().any(|w| w.id == closed.workspace_id) {
            closed.workspace_id.clone()
        } else {
            guard.active_workspace_id.clone()
        };
        let now = now_unix_ms();
        let (url_str, title_str, is_loading, is_secure) = match &parsed {
            Some(u) => (
                u.to_string(),
                if closed.title.is_empty() {
                    label_from_url(u)
                } else {
                    closed.title.clone()
                },
                cfg!(not(any(target_os = "android", target_os = "ios"))),
                u.scheme() == "https",
            ),
            None => (
                START_PAGE_URL.to_string(),
                START_PAGE_TITLE.to_string(),
                false,
                true,
            ),
        };
        guard.tabs.push(TabMeta {
            id: id.clone(),
            url: url_str,
            title: title_str,
            is_loading,
            is_secure,
            is_private: false,
            is_pinned: closed.is_pinned,
            is_hibernated: false,
            workspace_id: ws_id.clone(),
            last_active_at: now,
            blocked_count: 0,
        });
        guard.active_workspace_id = ws_id;
        guard.active_tab_id = id.clone();
        save_session(&app, &guard.session_data());
        id
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        if let Some(window) = app.get_window("main") {
            if let Some(u) = parsed {
                spawn_tab_webview(&app, &window, &tab_id, u, false)?;
            }
            apply_layout(&app, &window);
        }
    }
    #[cfg(target_os = "ios")]
    {
        if let Some(u) = parsed {
            ios_bridge::navigate(&tab_id, u.as_str(), false);
        } else {
            ios_bridge::hide_all();
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = (&tab_id, &parsed);
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn create_workspace(
    app: AppHandle,
    webview: Webview,
    name: String,
    icon: Option<String>,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 28 {
        return Err("Nama workspace harus 1–28 karakter.".to_string());
    }

    let ws_id = format!("ws-{}", now_unix_ms());
    let ws_icon = icon
        .filter(|s| matches!(s.as_str(), "home" | "spark" | "code" | "book" | "briefcase"))
        .unwrap_or_else(|| "briefcase".to_string());

    {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.workspaces.push(Workspace {
            id: ws_id.clone(),
            name: trimmed.to_string(),
            icon: ws_icon,
        });
        let tab_id = format!("tab-{}", guard.next_tab_num);
        guard.next_tab_num += 1;
        guard.tabs.push(TabMeta {
            id: tab_id.clone(),
            url: START_PAGE_URL.to_string(),
            title: START_PAGE_TITLE.to_string(),
            is_loading: false,
            is_secure: true,
            is_private: false,
            is_pinned: false,
            is_hibernated: false,
            workspace_id: ws_id.clone(),
            last_active_at: now_unix_ms(),
            blocked_count: 0,
        });
        guard.active_workspace_id = ws_id;
        guard.active_tab_id = tab_id;
        save_session(&app, &guard.session_data());
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        apply_layout(&app, &window);
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn switch_workspace(
    app: AppHandle,
    webview: Webview,
    workspace_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let target_tab_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if !guard.workspaces.iter().any(|w| w.id == workspace_id) {
            return Err("Workspace tidak ditemukan.".to_string());
        }
        guard.active_workspace_id = workspace_id.clone();

        let existing = guard
            .tabs
            .iter()
            .filter(|t| t.workspace_id == workspace_id)
            .max_by_key(|t| t.last_active_at)
            .map(|t| t.id.clone());

        let chosen = if let Some(id) = existing {
            id
        } else {
            let id = format!("tab-{}", guard.next_tab_num);
            guard.next_tab_num += 1;
            guard.tabs.push(TabMeta {
                id: id.clone(),
                url: START_PAGE_URL.to_string(),
                title: START_PAGE_TITLE.to_string(),
                is_loading: false,
                is_secure: true,
                is_private: false,
                is_pinned: false,
                is_hibernated: false,
                workspace_id,
                last_active_at: now_unix_ms(),
                blocked_count: 0,
            });
            id
        };
        guard.active_tab_id = chosen.clone();
        save_session(&app, &guard.session_data());
        chosen
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        wake_tab_if_needed(&app, &target_tab_id)?;
        if let Some(window) = app.get_window("main") {
            apply_layout(&app, &window);
        }
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = target_tab_id;
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn delete_workspace(
    app: AppHandle,
    webview: Webview,
    workspace_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if workspace_id == DEFAULT_WORKSPACE_ID {
        return Err("Workspace utama tidak bisa dihapus.".to_string());
    }

    {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if guard.workspaces.len() <= 1 {
            return Err("Minimal harus ada satu workspace.".to_string());
        }
        guard.workspaces.retain(|w| w.id != workspace_id);
        let fallback_ws = guard
            .workspaces
            .first()
            .map(|w| w.id.clone())
            .unwrap_or_else(|| DEFAULT_WORKSPACE_ID.to_string());
        for tab in guard.tabs.iter_mut() {
            if tab.workspace_id == workspace_id {
                tab.workspace_id = fallback_ws.clone();
            }
        }
        if guard.active_workspace_id == workspace_id {
            guard.active_workspace_id = fallback_ws;
        }
        save_session(&app, &guard.session_data());
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        apply_layout(&app, &window);
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn set_omnibox_height(app: AppHandle, webview: Webview, height: f64) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let safe_h = if height.is_finite() && height > 0.0 {
        height
    } else {
        0.0
    };
    {
        let state = app.state::<Mutex<BrowserState>>();
        state.lock().unwrap().omnibox_height = safe_h;
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        apply_layout(&app, &window);
    }
    Ok(())
}

#[tauri::command]
async fn close_tab(
    app: AppHandle,
    webview: Webview,
    tab_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(wv) = app.get_webview(&tab_id) {
        let _ = wv.close();
    }

    #[cfg(target_os = "ios")]
    {
        ios_bridge::close_tab(&tab_id);
    }

    let next_active_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();

        if let Some(pos) = guard.tabs.iter().position(|t| t.id == tab_id) {
            let removed = guard.tabs.remove(pos);
            if !removed.is_private && removed.url != START_PAGE_URL {
                guard.closed_tabs.push(ClosedTab {
                    url: removed.url,
                    title: removed.title,
                    is_pinned: removed.is_pinned,
                    workspace_id: removed.workspace_id.clone(),
                });
                if guard.closed_tabs.len() > MAX_CLOSED_TABS {
                    let excess = guard.closed_tabs.len() - MAX_CLOSED_TABS;
                    guard.closed_tabs.drain(0..excess);
                }
            }

            let active_ws = guard.active_workspace_id.clone();
            let ws_has_tabs = guard.tabs.iter().any(|t| t.workspace_id == active_ws);
            if !ws_has_tabs {
                let id = format!("tab-{}", guard.next_tab_num);
                guard.next_tab_num += 1;
                guard.tabs.push(TabMeta {
                    id: id.clone(),
                    url: START_PAGE_URL.to_string(),
                    title: START_PAGE_TITLE.to_string(),
                    is_loading: false,
                    is_secure: true,
                    is_private: false,
                    is_pinned: false,
                    is_hibernated: false,
                    workspace_id: active_ws,
                    last_active_at: now_unix_ms(),
                    blocked_count: 0,
                });
                guard.active_tab_id = id;
            } else if guard.active_tab_id == tab_id {
                let ws_tabs: Vec<String> = guard
                    .tabs
                    .iter()
                    .filter(|t| t.workspace_id == active_ws)
                    .map(|t| t.id.clone())
                    .collect();
                guard.active_tab_id = ws_tabs
                    .last()
                    .cloned()
                    .unwrap_or_else(|| guard.tabs[0].id.clone());
            }
            save_session(&app, &guard.session_data());
        }
        guard.active_tab_id.clone()
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = wake_tab_if_needed(&app, &next_active_id);
        if let Some(window) = app.get_window("main") {
            apply_layout(&app, &window);
        }
    }
    #[cfg(target_os = "ios")]
    {
        let next_meta = {
            let state = app.state::<Mutex<BrowserState>>();
            let guard = state.lock().unwrap();
            guard
                .tabs
                .iter()
                .find(|t| t.id == next_active_id)
                .map(|t| (t.url.clone(), t.is_private))
        };
        match next_meta {
            Some((url_str, is_private)) if url_str != START_PAGE_URL => {
                ios_bridge::show_or_navigate(&next_active_id, &url_str, is_private);
            }
            _ => {
                ios_bridge::hide_all();
            }
        }
    }
    #[cfg(target_os = "android")]
    {
        let _ = next_active_id;
    }

    emit_state(&app);

    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
async fn navigate_to(
    app: AppHandle,
    webview: Webview,
    raw_input: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let (engine, https_only) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        (guard.search_engine.clone(), guard.privacy.https_only)
    };

    let target_url = normalize_url(&raw_input, &engine, https_only)?;
    let (active_id, active_is_private) = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let id = guard.active_tab_id.clone();
        let mut tab_is_private = false;
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == id) {
            tab.url = target_url.to_string();
            tab.title = label_from_url(&target_url);
            tab.is_loading = cfg!(not(any(target_os = "android", target_os = "ios")));
            tab.is_secure = target_url.scheme() == "https";
            tab.is_hibernated = false;
            tab.last_active_at = now_unix_ms();
            tab_is_private = tab.is_private;
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        if !tab_is_private {
            record_history_entry(
                &mut guard.history,
                target_url.to_string(),
                label_from_url(&target_url),
            );
            save_history(&app, &guard.history);
        }
        save_session(&app, &guard.session_data());
        (id, tab_is_private)
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let window = app
            .get_window("main")
            .ok_or_else(|| "Main window tidak ditemukan.".to_string())?;

        if let Some(content) = app.get_webview(&active_id) {
            #[cfg(target_os = "macos")]
            if is_protected_live_url(target_url.as_str()) {
                macos_media::request_screen_capture_if_needed();
            }
            content
                .navigate(target_url.clone())
                .map_err(|e| format!("Gagal menavigasi halaman: {}", e))?;
        } else {
            spawn_tab_webview(&app, &window, &active_id, target_url.clone(), active_is_private)?;
        }

        apply_layout(&app, &window);
    }

    #[cfg(target_os = "ios")]
    {
        ios_bridge::navigate(&active_id, target_url.as_str(), active_is_private);
    }

    #[cfg(target_os = "android")]
    {
        let _ = (&active_id, active_is_private);
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn go_home(app: AppHandle, webview: Webview) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    let (active_id, snapshot) = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let id = guard.active_tab_id.clone();
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == id) {
            tab.url = START_PAGE_URL.to_string();
            tab.title = START_PAGE_TITLE.to_string();
            tab.is_loading = false;
            tab.is_secure = true;
            tab.is_hibernated = false;
            tab.last_active_at = now_unix_ms();
        }
        save_session(&app, &guard.session_data());
        (id, guard.snapshot())
    };

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        if let Some(wv) = app.get_webview(&active_id) {
            let _ = wv.close();
        }
        if let Some(window) = app.get_window("main") {
            apply_layout(&app, &window);
        }
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::close_tab(&active_id);
        ios_bridge::hide_all();
    }
    #[cfg(target_os = "android")]
    {
        let _ = active_id;
    }

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_mobile_overlay_open(webview: Webview, open: bool) -> Result<(), String> {
    ensure_chrome(&webview)?;
    #[cfg(target_os = "ios")]
    {
        ios_bridge::set_overlay_open(open);
    }
    #[cfg(not(target_os = "ios"))]
    {
        let _ = open;
    }
    Ok(())
}

#[tauri::command]
fn go_back(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let active_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let id = state.lock().unwrap().active_tab_id.clone();
        id
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        if let Some(content) = app.get_webview(&active_id) {
            content
                .eval("window.history.back()")
                .map_err(|e| format!("Gagal kembali: {}", e))?;
        }
        Ok(())
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::go_back(&active_id);
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let _ = active_id;
        Ok(())
    }
}

#[tauri::command]
fn go_forward(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let active_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let id = state.lock().unwrap().active_tab_id.clone();
        id
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        if let Some(content) = app.get_webview(&active_id) {
            content
                .eval("window.history.forward()")
                .map_err(|e| format!("Gagal maju: {}", e))?;
        }
        Ok(())
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::go_forward(&active_id);
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let _ = active_id;
        Ok(())
    }
}

#[tauri::command]
fn reload_page(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let active_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let id = state.lock().unwrap().active_tab_id.clone();
        id
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        if let Some(content) = app.get_webview(&active_id) {
            if content.eval("window.location.reload()").is_err() {
                let current_url = content
                    .url()
                    .map_err(|e| format!("Gagal membaca URL saat ini: {}", e))?;
                content
                    .navigate(current_url)
                    .map_err(|e| format!("Gagal memuat ulang halaman: {}", e))?;
            }
        }
        Ok(())
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::reload(&active_id);
        Ok(())
    }
    #[cfg(target_os = "android")]
    {
        let _ = active_id;
        Ok(())
    }
}

#[tauri::command]
fn stop_loading(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    let active_id = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let id = guard.active_tab_id.clone();
        if let Some(tab) = guard.tabs.iter_mut().find(|t| t.id == id) {
            tab.is_loading = false;
        }
        id
    };
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(content) = app.get_webview(&active_id) {
        let _ = content.eval("window.stop()");
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::stop(&active_id);
    }
    let _ = active_id;
    emit_state(&app);
    Ok(())
}

#[tauri::command]
fn set_panel_open(app: AppHandle, webview: Webview, open: bool) -> Result<(), String> {
    ensure_chrome(&webview)?;
    {
        let state = app.state::<Mutex<BrowserState>>();
        state.lock().unwrap().panel_open = open;
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        apply_layout(&app, &window);
    }
    #[cfg(target_os = "ios")]
    {
        ios_bridge::set_overlay_open(open);
    }
    Ok(())
}

#[tauri::command]
fn toggle_bookmark(app: AppHandle, webview: Webview) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();

        let active_tab = guard
            .tabs
            .iter()
            .find(|t| t.id == guard.active_tab_id)
            .cloned()
            .ok_or_else(|| "Tab aktif tidak ditemukan.".to_string())?;

        if active_tab.url == START_PAGE_URL {
            return Ok(guard.snapshot());
        }

        if let Some(pos) = guard.bookmarks.iter().position(|b| b.url == active_tab.url) {
            guard.bookmarks.remove(pos);
        } else {
            let ts = now_unix_ms();
            guard.bookmarks.insert(
                0,
                Bookmark {
                    id: format!("b-{}", ts),
                    url: active_tab.url,
                    title: active_tab.title,
                    created_at: ts,
                },
            );
        }

        save_bookmarks(&app, &guard.bookmarks);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn remove_bookmark(
    app: AppHandle,
    webview: Webview,
    id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.bookmarks.retain(|b| b.id != id);
        save_bookmarks(&app, &guard.bookmarks);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn clear_history(app: AppHandle, webview: Webview) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.history.clear();
        save_history(&app, &guard.history);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_search_engine(
    app: AppHandle,
    webview: Webview,
    engine: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if !is_valid_search_engine(&engine) {
        return Err("Mesin pencari tidak didukung.".to_string());
    }

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.search_engine = engine;
        let settings = guard.settings();
        save_settings(&app, &settings);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_theme(
    app: AppHandle,
    webview: Webview,
    theme: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if !is_valid_theme(&theme) {
        return Err("Tema tidak didukung.".to_string());
    }

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.theme = theme;
        let settings = guard.settings();
        save_settings(&app, &settings);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn set_hibernation_minutes(
    app: AppHandle,
    webview: Webview,
    minutes: u32,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    let clamped = if minutes == 0 { 0 } else { minutes.clamp(1, 120) };

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.hibernation_minutes = clamped;
        let settings = guard.settings();
        save_settings(&app, &settings);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn update_privacy_settings(
    app: AppHandle,
    webview: Webview,
    privacy: PrivacySettings,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let (snapshot, tab_ids, updated_cfg) = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.privacy = privacy;
        let settings = guard.settings();
        save_settings(&app, &settings);
        (
            guard.snapshot(),
            guard.tabs.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            guard.privacy.clone(),
        )
    };

    broadcast_privacy_to_tabs(&app, &tab_ids, &updated_cfg);
    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn toggle_site_shield(
    app: AppHandle,
    webview: Webview,
    host: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    let norm = privacy::normalize_host(&host);
    if norm.is_empty() {
        return Err("Domain situs tidak valid.".to_string());
    }

    let (snapshot, tab_ids, updated_cfg) = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if let Some(pos) = guard
            .privacy
            .disabled_hosts
            .iter()
            .position(|h| privacy::normalize_host(h) == norm)
        {
            guard.privacy.disabled_hosts.remove(pos);
        } else {
            guard.privacy.disabled_hosts.push(norm);
        }
        let settings = guard.settings();
        save_settings(&app, &settings);
        (
            guard.snapshot(),
            guard.tabs.iter().map(|t| t.id.clone()).collect::<Vec<_>>(),
            guard.privacy.clone(),
        )
    };

    broadcast_privacy_to_tabs(&app, &tab_ids, &updated_cfg);
    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn clear_browsing_data(app: AppHandle, webview: Webview) -> Result<String, String> {
    ensure_chrome(&webview)?;

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let tab_ids: Vec<String> = {
            let state = app.state::<Mutex<BrowserState>>();
            let ids = state
                .lock()
                .unwrap()
                .tabs
                .iter()
                .map(|t| t.id.clone())
                .collect();
            ids
        };

        for id in tab_ids {
            if let Some(wv) = app.get_webview(&id) {
                let _ = wv.clear_all_browsing_data();
            }
        }

        Ok("Cookies, cache, dan data situs berhasil dihapus.".to_string())
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = app;
        #[cfg(target_os = "ios")]
        ios_bridge::clear_data();
        webview
            .clear_all_browsing_data()
            .map_err(|e| format!("Gagal menghapus data jelajah: {}", e))?;
        Ok("Cookies, cache, dan data situs berhasil dihapus.".to_string())
    }
}

#[tauri::command]
fn save_ai_config(
    app: AppHandle,
    webview: Webview,
    provider: String,
    model: String,
    api_key: Option<String>,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if !ai::is_valid_provider(&provider) {
        return Err(
            "Provider AI harus 'gemini', 'openai', 'anthropic', atau 'deepseek'.".to_string(),
        );
    }

    if let Some(key) = api_key {
        if !key.trim().is_empty() {
            ai::save_api_key(&app, &provider, &key)?;
        }
    }

    let clean_model = if model.trim().is_empty() {
        ai::default_model_for_provider(&provider).to_string()
    } else {
        model.trim().to_string()
    };

    let has_key = ai::has_api_key(&app, &provider);

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.ai = AiSettings {
            provider,
            model: clean_model,
        };
        guard.ai_has_api_key = has_key;
        let settings = guard.settings();
        save_settings(&app, &settings);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn delete_ai_key(
    app: AppHandle,
    webview: Webview,
    provider: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;
    if !ai::is_valid_provider(&provider) {
        return Err("Provider AI tidak valid.".to_string());
    }

    ai::delete_api_key(&app, &provider)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        if guard.ai.provider == provider {
            guard.ai_has_api_key = false;
        }
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
async fn ask_ai_agent(
    app: AppHandle,
    webview: Webview,
    prompt: String,
    include_page_context: bool,
) -> Result<AiReply, String> {
    ensure_chrome(&webview)?;

    let trimmed_prompt = prompt.trim().to_string();
    if trimmed_prompt.is_empty() {
        return Err("Pertanyaan tidak boleh kosong.".to_string());
    }

    let (provider, model, active_url, active_is_private) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        let tab = guard.tabs.iter().find(|t| t.id == guard.active_tab_id);
        (
            guard.ai.provider.clone(),
            guard.ai.model.clone(),
            tab.map(|t| t.url.clone()),
            tab.map(|t| t.is_private).unwrap_or(false),
        )
    };

    if include_page_context && active_is_private {
        return Err(
            "Tab Privat aktif: matikan centang 'Sertakan konteks halaman aktif' agar URL tab privat tidak dikirim ke server AI."
                .to_string(),
        );
    }

    let page_context = if include_page_context {
        if let Some(url) = active_url {
            match ai::fetch_page_context(&url).await {
                Ok(ctx) => Some(ctx),
                Err(_) => None,
            }
        } else {
            None
        }
    } else {
        None
    };

    let reply = ai::ask_ai(
        &app,
        &provider,
        &model,
        &trimmed_prompt,
        page_context.as_ref(),
        now_unix_ms(),
    )
    .await?;

    if !reply.proposed_actions.is_empty() {
        {
            let state = app.state::<Mutex<BrowserState>>();
            let mut guard = state.lock().unwrap();
            guard.pending_actions.extend(reply.proposed_actions.clone());
            if guard.pending_actions.len() > MAX_PENDING_ACTIONS {
                let excess = guard.pending_actions.len() - MAX_PENDING_ACTIONS;
                guard.pending_actions.drain(0..excess);
            }
        }
        emit_state(&app);
    }

    Ok(reply)
}

#[tauri::command]
async fn ask_ai_research(
    app: AppHandle,
    webview: Webview,
    prompt: String,
    tab_ids: Vec<String>,
) -> Result<AiReply, String> {
    ensure_chrome(&webview)?;

    let trimmed_prompt = prompt.trim().to_string();
    if trimmed_prompt.is_empty() {
        return Err("Instruksi riset tidak boleh kosong.".to_string());
    }

    let (provider, model, urls) = {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        let selected_urls: Vec<String> = guard
            .tabs
            .iter()
            .filter(|t| {
                tab_ids.contains(&t.id)
                    && !t.is_private
                    && (t.url.starts_with("http://") || t.url.starts_with("https://"))
            })
            .take(5)
            .map(|t| t.url.clone())
            .collect();
        (
            guard.ai.provider.clone(),
            guard.ai.model.clone(),
            selected_urls,
        )
    };

    if urls.is_empty() {
        return Err("Pilih minimal 1 tab non-privat yang sudah memuat halaman web.".to_string());
    }

    let mut contexts = Vec::new();
    for url in urls {
        if let Ok(ctx) = ai::fetch_page_context(&url).await {
            contexts.push(ctx);
        }
    }

    let reply = ai::ask_ai_multi_context(
        &app,
        &provider,
        &model,
        &trimmed_prompt,
        &contexts,
        now_unix_ms(),
    )
    .await?;

    if !reply.proposed_actions.is_empty() {
        {
            let state = app.state::<Mutex<BrowserState>>();
            let mut guard = state.lock().unwrap();
            guard.pending_actions.extend(reply.proposed_actions.clone());
            if guard.pending_actions.len() > MAX_PENDING_ACTIONS {
                let excess = guard.pending_actions.len() - MAX_PENDING_ACTIONS;
                guard.pending_actions.drain(0..excess);
            }
        }
        emit_state(&app);
    }

    Ok(reply)
}

#[tauri::command]
async fn approve_ai_action(
    app: AppHandle,
    webview: Webview,
    action_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let action = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        let pos = guard
            .pending_actions
            .iter()
            .position(|a| a.id == action_id)
            .ok_or_else(|| "Aksi tidak ditemukan atau sudah diproses.".to_string())?;
        guard.pending_actions.remove(pos)
    };

    match action.action_type.as_str() {
        "OPEN_TAB" => {
            create_tab(app.clone(), webview.clone(), Some(action.target), Some(false)).await?;
        }
        "NAVIGATE" | "SEARCH" => {
            navigate_to(app.clone(), webview.clone(), action.target).await?;
        }
        _ => {}
    }

    emit_state(&app);
    let state = app.state::<Mutex<BrowserState>>();
    let guard = state.lock().unwrap();
    Ok(guard.snapshot())
}

#[tauri::command]
fn reject_ai_action(
    app: AppHandle,
    webview: Webview,
    action_id: String,
) -> Result<BrowserSnapshot, String> {
    ensure_chrome(&webview)?;

    let snapshot = {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.pending_actions.retain(|a| a.id != action_id);
        guard.snapshot()
    };

    emit_state(&app);
    Ok(snapshot)
}

#[tauri::command]
fn window_minimize(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        let _ = window.minimize();
    }
    let _ = app;
    Ok(())
}

#[tauri::command]
fn window_toggle_maximize(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        if window.is_maximized().unwrap_or(false) {
            let _ = window.unmaximize();
        } else {
            let _ = window.maximize();
        }
    }
    let _ = app;
    Ok(())
}

#[tauri::command]
fn window_close(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        let _ = window.close();
    }
    let _ = app;
    Ok(())
}

fn decode_xml_entities(raw: &str) -> String {
    let stripped = raw
        .trim()
        .strip_prefix("<![CDATA[")
        .and_then(|s| s.strip_suffix("]]>"))
        .unwrap_or(raw.trim());
    stripped
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .trim()
        .to_string()
}

fn extract_xml_tag(block: &str, tag: &str) -> Option<String> {
    let open_prefix = format!("<{}", tag);
    let start_idx = block.find(&open_prefix)?;
    let after_open = &block[start_idx + open_prefix.len()..];
    let gt_offset = after_open.find('>')?;
    let content_start = &after_open[gt_offset + 1..];
    let close_tag = format!("</{}>", tag);
    let end_idx = content_start.find(&close_tag)?;
    Some(decode_xml_entities(&content_start[..end_idx]))
}

fn format_pub_date_wib(raw: &str) -> String {
    for token in raw.split_whitespace() {
        let parts: Vec<&str> = token.split(':').collect();
        if parts.len() == 3 {
            if let (Ok(h), Ok(m)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                if h < 24 && m < 60 {
                    let wib_h = (h + 7) % 24;
                    return format!("{:02}:{:02} WIB", wib_h, m);
                }
            }
        }
    }
    "Hari ini".to_string()
}

fn parse_rss_news(xml: &str, limit: usize) -> Vec<NewsItem> {
    let mut out = Vec::new();
    for chunk in xml.split("<item>").skip(1) {
        let block = chunk.split("</item>").next().unwrap_or(chunk);
        let Some(raw_title) = extract_xml_tag(block, "title") else {
            continue;
        };
        let Some(url) = extract_xml_tag(block, "link") else {
            continue;
        };
        if !url.starts_with("http://") && !url.starts_with("https://") {
            continue;
        }
        let source = extract_xml_tag(block, "source").unwrap_or_else(|| "Berita".to_string());
        let suffix = format!(" - {}", source);
        let title = raw_title
            .strip_suffix(&suffix)
            .unwrap_or(&raw_title)
            .trim()
            .to_string();
        if title.is_empty() {
            continue;
        }
        let published = extract_xml_tag(block, "pubDate")
            .map(|d| format_pub_date_wib(&d))
            .unwrap_or_else(|| "Hari ini".to_string());
        out.push(NewsItem {
            title,
            url,
            source,
            published,
        });
        if out.len() >= limit {
            break;
        }
    }
    out
}

#[tauri::command]
async fn get_daily_news(
    app: AppHandle,
    webview: Webview,
    force: Option<bool>,
) -> Result<Vec<NewsItem>, String> {
    ensure_chrome(&webview)?;
    const NEWS_CACHE_TTL_MS: u64 = 15 * 60 * 1000;
    let now = now_unix_ms();

    if !force.unwrap_or(false) {
        let state = app.state::<Mutex<BrowserState>>();
        let guard = state.lock().unwrap();
        if let Some((cached_at, items)) = &guard.news_cache {
            if now.saturating_sub(*cached_at) < NEWS_CACHE_TTL_MS && !items.is_empty() {
                return Ok(items.clone());
            }
        }
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Safari/605.1.15")
        .build()
        .map_err(|e| format!("Gagal inisialisasi HTTP client: {}", e))?;

    let resp = client
        .get("https://news.google.com/rss?hl=id&gl=ID&ceid=ID:id")
        .send()
        .await
        .map_err(|e| format!("Gagal memuat berita harian: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Server berita mengembalikan status {}", resp.status()));
    }

    let xml = resp
        .text()
        .await
        .map_err(|e| format!("Gagal membaca feed berita: {}", e))?;

    let items = parse_rss_news(&xml, 6);
    if items.is_empty() {
        return Err("Belum ada berita terbaru yang ditemukan.".to_string());
    }

    {
        let state = app.state::<Mutex<BrowserState>>();
        let mut guard = state.lock().unwrap();
        guard.news_cache = Some((now_unix_ms(), items.clone()));
    }

    Ok(items)
}

#[tauri::command]
fn window_start_dragging(app: AppHandle, webview: Webview) -> Result<(), String> {
    ensure_chrome(&webview)?;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Some(window) = app.get_window("main") {
        let _ = window.start_dragging();
    }
    let _ = app;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    builder
        .invoke_handler(tauri::generate_handler![
            get_platform,
            get_browser_state,
            get_daily_news,
            create_tab,
            switch_tab,
            reorder_tabs,
            pin_tab,
            duplicate_tab,
            hibernate_tab,
            hibernate_idle_tabs,
            reopen_closed_tab,
            create_workspace,
            switch_workspace,
            delete_workspace,
            close_tab,
            navigate_to,
            go_home,
            set_mobile_overlay_open,
            go_back,
            go_forward,
            reload_page,
            stop_loading,
            set_panel_open,
            set_omnibox_height,
            toggle_bookmark,
            remove_bookmark,
            clear_history,
            set_search_engine,
            set_theme,
            set_hibernation_minutes,
            update_privacy_settings,
            toggle_site_shield,
            clear_browsing_data,
            save_ai_config,
            delete_ai_key,
            ask_ai_agent,
            ask_ai_research,
            approve_ai_action,
            reject_ai_action,
            window_minimize,
            window_toggle_maximize,
            window_close,
            window_start_dragging
        ])
        .setup(|app| {
            let settings = load_settings(app.handle());
            let search_engine = if is_valid_search_engine(&settings.search_engine) {
                settings.search_engine
            } else {
                DEFAULT_SEARCH_ENGINE.to_string()
            };
            let theme = if is_valid_theme(&settings.theme) {
                settings.theme
            } else {
                DEFAULT_THEME.to_string()
            };

            let now = now_unix_ms();
            let (workspaces, active_workspace_id, mut tabs, next_tab_num) =
                if let Some(session) = load_session(app.handle()) {
                    let ws = if session.workspaces.is_empty() {
                        default_workspaces()
                    } else {
                        session.workspaces
                    };
                    let active_ws = if ws.iter().any(|w| w.id == session.active_workspace_id) {
                        session.active_workspace_id
                    } else {
                        ws[0].id.clone()
                    };
                    let mut restored_tabs = Vec::new();
                    let mut num: u64 = 1;
                    for st in session.tabs.into_iter().take(24) {
                        let is_start = st.url == START_PAGE_URL;
                        let valid_ws = if ws.iter().any(|w| w.id == st.workspace_id) {
                            st.workspace_id
                        } else {
                            active_ws.clone()
                        };
                        restored_tabs.push(TabMeta {
                            id: format!("tab-{}", num),
                            url: st.url.clone(),
                            title: if st.title.is_empty() {
                                START_PAGE_TITLE.to_string()
                            } else {
                                st.title
                            },
                            is_loading: false,
                            is_secure: is_start || st.url.starts_with("https://"),
                            is_private: false,
                            is_pinned: st.is_pinned,
                            is_hibernated: !is_start,
                            workspace_id: valid_ws,
                            last_active_at: now,
                            blocked_count: 0,
                        });
                        num += 1;
                    }
                    (ws, active_ws, restored_tabs, num)
                } else {
                    (
                        default_workspaces(),
                        DEFAULT_WORKSPACE_ID.to_string(),
                        Vec::new(),
                        1,
                    )
                };

            let mut final_next = next_tab_num;
            if !tabs.iter().any(|t| t.workspace_id == active_workspace_id) {
                tabs.push(TabMeta {
                    id: format!("tab-{}", final_next),
                    url: START_PAGE_URL.to_string(),
                    title: START_PAGE_TITLE.to_string(),
                    is_loading: false,
                    is_secure: true,
                    is_private: false,
                    is_pinned: false,
                    is_hibernated: false,
                    workspace_id: active_workspace_id.clone(),
                    last_active_at: now,
                    blocked_count: 0,
                });
                final_next += 1;
            }

            let active_tab_id = tabs
                .iter()
                .find(|t| t.workspace_id == active_workspace_id && t.url == START_PAGE_URL)
                .or_else(|| tabs.iter().find(|t| t.workspace_id == active_workspace_id))
                .map(|t| t.id.clone())
                .unwrap_or_else(|| tabs[0].id.clone());

            let initial_state = BrowserState {
                tabs,
                active_tab_id,
                workspaces,
                active_workspace_id,
                closed_tabs: Vec::new(),
                next_tab_num: final_next,
                panel_open: false,
                omnibox_height: 0.0,
                history: load_history(app.handle()),
                bookmarks: load_bookmarks(app.handle()),
                search_engine,
                theme,
                hibernation_minutes: settings.hibernation_minutes,
                privacy: settings.privacy,
                total_blocked: 0,
                ai_has_api_key: ai::has_api_key(app.handle(), &settings.ai.provider),
                ai: settings.ai,
                pending_actions: Vec::new(),
                news_cache: None,
            };
            app.manage(Mutex::new(initial_state));

            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                let window_builder = WindowBuilder::new(app, "main")
                    .title("SantWeb")
                    .inner_size(INITIAL_WIDTH, INITIAL_HEIGHT)
                    .min_inner_size(720.0, 500.0);

                #[cfg(target_os = "macos")]
                let window_builder = window_builder
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .hidden_title(true);

                #[cfg(target_os = "windows")]
                let window_builder = window_builder
                    .decorations(false)
                    .background_color(tauri::window::Color(12, 45, 168, 255));

                let window = window_builder.build()?;

                let logical = current_logical_size(&window);

                let chrome_builder =
                    WebviewBuilder::new("chrome", WebviewUrl::App("index.html".into()));
                window.add_child(
                    chrome_builder,
                    LogicalPosition::new(0.0, 0.0),
                    LogicalSize::new(logical.width.max(1.0), logical.height.max(1.0)),
                )?;

                apply_layout(app.handle(), &window);

                let app_for_resize = app.handle().clone();
                let window_for_resize = window.clone();
                window.on_window_event(move |event| match event {
                    WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                        apply_layout(&app_for_resize, &window_for_resize);
                    }
                    _ => {}
                });
            }

            #[cfg(any(target_os = "android", target_os = "ios"))]
            {
                WebviewWindowBuilder::new(app, "chrome", WebviewUrl::App("index.html".into()))
                    .build()?;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running SantWeb");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_urls_and_upgrades_https() {
        let u = normalize_url("http://example.com/path", "google", true).unwrap();
        assert_eq!(u.as_str(), "https://example.com/path");

        let local = normalize_url("localhost:5173", "google", true).unwrap();
        assert_eq!(local.as_str(), "http://localhost:5173/");

        let q = normalize_url("rust tauri", "duckduckgo", true).unwrap();
        assert!(q.as_str().contains("q=rust+tauri"));
    }

    #[test]
    fn rejects_disallowed_schemes() {
        assert!(normalize_url("javascript:alert(1)", "google", false).is_err());
        assert!(normalize_url("file:///etc/passwd", "google", false).is_err());
    }

    #[test]
    fn validates_themes() {
        for t in ["azure", "frost", "monolith", "glide", "prism", "arcane"] {
            assert!(is_valid_theme(t));
        }
        assert!(!is_valid_theme("invalid"));
    }
}
