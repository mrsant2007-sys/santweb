use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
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
    pub active_tab_id: Option<String>,
    #[serde(default)]
    pub active_tab_url: Option<String>,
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SitePermissionRecord {
    pub host: String,
    pub permission: String, // "camera" | "microphone" | "screen"
    pub decision: String,   // "allow" | "deny"
    pub updated_at: u64,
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
    pub data_saver_enabled: bool,
    #[serde(default)]
    pub news_feed_enabled: bool,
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
            data_saver_enabled: false,
            news_feed_enabled: false, // STRICTLY OPT-IN (P0-D)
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
    #[serde(default)]
    pub allowed_context_hosts: Vec<String>,
    #[serde(default)]
    pub sensitive_hosts: Vec<String>,
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            provider: DEFAULT_AI_PROVIDER.to_string(),
            model: DEFAULT_AI_MODEL.to_string(),
            allowed_context_hosts: Vec::new(),
            sensitive_hosts: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrowserSettings {
    #[serde(default = "default_search_engine")]
    pub search_engine: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub privacy: PrivacySettings,
    #[serde(default)]
    pub ai: AiSettings,
    #[serde(default)]
    pub site_permissions: Vec<SitePermissionRecord>,
}

impl Default for BrowserSettings {
    fn default() -> Self {
        Self {
            search_engine: DEFAULT_SEARCH_ENGINE.to_string(),
            theme: DEFAULT_THEME.to_string(),
            privacy: PrivacySettings::default(),
            ai: AiSettings::default(),
            site_permissions: Vec::new(),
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

/// Menulis file privat secara atomik (temp file unik -> chmod 0600 -> sync_all -> rename)
/// dan mengembalikan Result eksplisit agar error tidak hilang diam-diam.
pub fn write_private_file_atomic(path: &PathBuf, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Gagal membuat direktori data: {}", e))?;
    }

    let nonce = now_unix_ms();
    let pid = std::process::id();
    let tmp_name = format!(
        "{}.{}.{}.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("data"),
        pid,
        nonce
    );
    let tmp_path = path.with_file_name(tmp_name);

    {
        let mut file = fs::File::create(&tmp_path)
            .map_err(|e| format!("Gagal membuat file sementara: {}", e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
        }
        file.write_all(content.as_bytes())
            .map_err(|e| format!("Gagal menulis data sementara: {}", e))?;
        file.sync_all()
            .map_err(|e| format!("Gagal melakukan sync disk: {}", e))?;
    }

    #[cfg(target_os = "windows")]
    {
        if path.exists() {
            let _ = fs::remove_file(path);
        }
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Gagal melakukan rename atomik: {}", err));
    }

    Ok(())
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

pub fn save_settings(app: &AppHandle, settings: &BrowserSettings) -> Result<(), String> {
    let path = data_file_path(app, "settings.json")
        .ok_or_else(|| "Direktori data aplikasi tidak tersedia.".to_string())?;
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Gagal serialisasi pengaturan: {}", e))?;
    write_private_file_atomic(&path, &json)
}

pub fn load_session(app: &AppHandle) -> Option<SessionData> {
    let path = data_file_path(app, "session.json")?;
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str::<SessionData>(&raw).ok()
}

pub fn save_session(app: &AppHandle, session: &SessionData) -> Result<(), String> {
    let path = data_file_path(app, "session.json")
        .ok_or_else(|| "Direktori data aplikasi tidak tersedia.".to_string())?;
    let json = serde_json::to_string_pretty(session)
        .map_err(|e| format!("Gagal serialisasi sesi: {}", e))?;
    write_private_file_atomic(&path, &json)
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

pub fn save_history(app: &AppHandle, history: &[HistoryEntry]) -> Result<(), String> {
    let path = data_file_path(app, "history.json")
        .ok_or_else(|| "Direktori data aplikasi tidak tersedia.".to_string())?;
    let json = serde_json::to_string_pretty(history)
        .map_err(|e| format!("Gagal serialisasi riwayat: {}", e))?;
    write_private_file_atomic(&path, &json)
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

pub fn save_bookmarks(app: &AppHandle, bookmarks: &[Bookmark]) -> Result<(), String> {
    let path = data_file_path(app, "bookmarks.json")
        .ok_or_else(|| "Direktori data aplikasi tidak tersedia.".to_string())?;
    let json = serde_json::to_string_pretty(bookmarks)
        .map_err(|e| format!("Gagal serialisasi bookmark: {}", e))?;
    write_private_file_atomic(&path, &json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_write_persists_and_overwrites_cleanly() {
        let dir = std::env::temp_dir().join(format!("santweb_storage_test_{}", now_unix_ms()));
        let file = dir.join("session.json");
        write_private_file_atomic(&file, r#"{"active_tab_id":"tab-2"}"#).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            r#"{"active_tab_id":"tab-2"}"#
        );
        write_private_file_atomic(&file, r#"{"active_tab_id":"tab-3"}"#).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            r#"{"active_tab_id":"tab-3"}"#
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_privacy_settings_disable_news_feed_opt_in() {
        let p = PrivacySettings::default();
        assert!(!p.news_feed_enabled);
        assert!(!p.data_saver_enabled);
        assert!(p.ad_blocker_enabled);
    }
}
