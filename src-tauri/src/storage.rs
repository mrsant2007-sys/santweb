use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const MAX_HISTORY_ITEMS: usize = 500;
pub const DEFAULT_SEARCH_ENGINE: &str = "duckduckgo";
pub const DEFAULT_AI_PROVIDER: &str = "gemini";
pub const DEFAULT_AI_MODEL: &str = "gemini-4-hydrogen";
pub const DEFAULT_THEME: &str = "azure";
pub const DEFAULT_WORKSPACE_ID: &str = "ws-default";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedTab {
    pub url: String,
    pub title: String,
    pub is_pinned: bool,
    pub workspace_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionData {
    #[serde(default)]
    pub workspaces: Vec<Workspace>,
    #[serde(default)]
    pub active_workspace_id: String,
    #[serde(default)]
    pub tabs: Vec<SavedTab>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub url: String,
    pub title: String,
    pub visited_at: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub url: String,
    pub title: String,
    pub created_at: u64,
}

fn default_true() -> bool {
    true
}

fn default_search_engine() -> String {
    DEFAULT_SEARCH_ENGINE.to_string()
}

fn default_theme() -> String {
    DEFAULT_THEME.to_string()
}

fn default_hibernation_minutes() -> u32 {
    30
}

fn default_ai_provider() -> String {
    DEFAULT_AI_PROVIDER.to_string()
}

fn default_ai_model() -> String {
    DEFAULT_AI_MODEL.to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PrivacySettings {
    #[serde(default = "default_true")]
    pub ad_blocker_enabled: bool,
    #[serde(default = "default_true")]
    pub tracker_protection_enabled: bool,
    #[serde(default = "default_true")]
    pub block_third_party_cookies: bool,
    #[serde(default)]
    pub https_only: bool,
    #[serde(default)]
    pub disabled_hosts: Vec<String>,
}

impl Default for PrivacySettings {
    fn default() -> Self {
        Self {
            ad_blocker_enabled: true,
            tracker_protection_enabled: true,
            block_third_party_cookies: true,
            https_only: false,
            disabled_hosts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AiSettings {
    #[serde(default = "default_ai_provider")]
    pub provider: String,
    #[serde(default = "default_ai_model")]
    pub model: String,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: DEFAULT_AI_PROVIDER.to_string(),
            model: DEFAULT_AI_MODEL.to_string(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrowserSettings {
    #[serde(default = "default_search_engine")]
    pub search_engine: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_hibernation_minutes")]
    pub hibernation_minutes: u32,
    #[serde(default)]
    pub privacy: PrivacySettings,
    #[serde(default)]
    pub ai: AiSettings,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: DEFAULT_SEARCH_ENGINE.to_string(),
            theme: DEFAULT_THEME.to_string(),
            hibernation_minutes: default_hibernation_minutes(),
            privacy: PrivacySettings::default(),
            ai: AiSettings::default(),
        }
    }
}

pub fn default_workspaces() -> Vec<Workspace> {
    vec![
        Workspace {
            id: DEFAULT_WORKSPACE_ID.to_string(),
            name: "Umum".to_string(),
            icon: "home".to_string(),
        },
        Workspace {
            id: "ws-riset".to_string(),
            name: "Riset".to_string(),
            icon: "spark".to_string(),
        },
    ]
}

pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn data_file_path(app: &AppHandle, filename: &str) -> Option<PathBuf> {
    let dir = app.path().app_data_dir().ok()?;
    let _ = fs::create_dir_all(&dir);
    Some(dir.join(filename))
}

fn write_private_file_atomic(path: &PathBuf, content: &str) {
    let tmp_path = path.with_extension("tmp");
    if fs::write(&tmp_path, content).is_ok() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
        }
        #[cfg(target_os = "windows")]
        {
            // On Windows, fs::rename fails if the target file already exists
            if path.exists() {
                let _ = fs::remove_file(path);
            }
        }
        if fs::rename(&tmp_path, path).is_err() {
            let _ = fs::write(path, content);
            let _ = fs::remove_file(&tmp_path);
        }
    }
}

pub fn load_settings(app: &AppHandle) -> BrowserSettings {
    let Some(path) = data_file_path(app, "settings.json") else {
        return BrowserSettings::default();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<BrowserSettings>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_settings(app: &AppHandle, settings: &BrowserSettings) {
    if let Some(path) = data_file_path(app, "settings.json") {
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            write_private_file_atomic(&path, &json);
        }
    }
}

pub fn load_session(app: &AppHandle) -> Option<SessionData> {
    let path = data_file_path(app, "session.json")?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<SessionData>(&raw).ok()
}

pub fn save_session(app: &AppHandle, session: &SessionData) {
    if let Some(path) = data_file_path(app, "session.json") {
        if let Ok(json) = serde_json::to_string_pretty(session) {
            write_private_file_atomic(&path, &json);
        }
    }
}

pub fn load_history(app: &AppHandle) -> Vec<HistoryEntry> {
    let Some(path) = data_file_path(app, "history.json") else {
        return Vec::new();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<HistoryEntry>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_history(app: &AppHandle, history: &[HistoryEntry]) {
    if let Some(path) = data_file_path(app, "history.json") {
        if let Ok(json) = serde_json::to_string_pretty(history) {
            write_private_file_atomic(&path, &json);
        }
    }
}

pub fn record_history_entry(history: &mut Vec<HistoryEntry>, url: String, title: String) {
    if let Some(latest) = history.first() {
        if latest.url == url {
            return;
        }
    }

    let ts = now_unix_ms();
    history.insert(
        0,
        HistoryEntry {
            id: format!("h-{}", ts),
            url,
            title,
            visited_at: ts,
        },
    );

    if history.len() > MAX_HISTORY_ITEMS {
        history.truncate(MAX_HISTORY_ITEMS);
    }
}

pub fn load_bookmarks(app: &AppHandle) -> Vec<Bookmark> {
    let Some(path) = data_file_path(app, "bookmarks.json") else {
        return Vec::new();
    };
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<Bookmark>>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_bookmarks(app: &AppHandle, bookmarks: &[Bookmark]) {
    if let Some(path) = data_file_path(app, "bookmarks.json") {
        if let Ok(json) = serde_json::to_string_pretty(bookmarks) {
            write_private_file_atomic(&path, &json);
        }
    }
}
