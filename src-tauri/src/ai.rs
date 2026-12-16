use serde::{Deserialize, Serialize};
use serde_json::json;
use std::net::IpAddr;
use std::sync::OnceLock;
use std::time::Duration;
use tauri::AppHandle;

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
use std::process::Command;

#[cfg(not(target_os = "macos"))]
use std::{fs, path::PathBuf};

#[cfg(not(target_os = "macos"))]
use tauri::Manager;

#[cfg(any(target_os = "macos", target_os = "linux"))]
const KEYCHAIN_SERVICE: &str = "com.santweb.ai";

static PAGE_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
static AI_CLIENT: OnceLock<reqwest::Client> = OnceLock::new();

fn platform_user_agent() -> &'static str {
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
    #[cfg(target_os = "ios")]
    {
        "Mozilla/5.0 (iPhone; CPU iPhone OS 18_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Mobile/15E148 Safari/604.1"
    }
    #[cfg(target_os = "android")]
    {
        "Mozilla/5.0 (Linux; Android 15; Mobile) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Mobile Safari/537.36"
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux",
        target_os = "ios",
        target_os = "android"
    )))]
    {
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.3 Safari/605.1.15"
    }
}

fn page_http_client() -> Result<&'static reqwest::Client, String> {
    if let Some(c) = PAGE_CLIENT.get() {
        return Ok(c);
    }
    let redirect_policy = reqwest::redirect::Policy::custom(|attempt| {
        if attempt.previous().len() >= 5 {
            return attempt.stop();
        }
        let next_url = attempt.url();
        if !matches!(next_url.scheme(), "http" | "https") {
            return attempt.error("Redirect ke skema tidak diizinkan.");
        }
        if let Some(host) = next_url.host_str() {
            if is_private_or_local_host(host) {
                return attempt.error("Redirect ke jaringan lokal diblokir demi keamanan.");
            }
        }
        attempt.follow()
    });
    let built = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .redirect(redirect_policy)
        .user_agent(platform_user_agent())
        .build()
        .map_err(|e| format!("Gagal membuat HTTP client: {}", e))?;
    let _ = PAGE_CLIENT.set(built);
    Ok(PAGE_CLIENT.get().expect("PAGE_CLIENT terinisialisasi"))
}

fn ai_http_client() -> Result<&'static reqwest::Client, String> {
    if let Some(c) = AI_CLIENT.get() {
        return Ok(c);
    }
    let built = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Gagal membuat HTTP client AI: {}", e))?;
    let _ = AI_CLIENT.set(built);
    Ok(AI_CLIENT.get().expect("AI_CLIENT terinisialisasi"))
}

fn is_private_v4(v4: std::net::Ipv4Addr) -> bool {
    let octets = v4.octets();
    let is_cgnat = octets[0] == 100 && (octets[1] & 0b1100_0000) == 64;
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        || is_cgnat
}

fn is_private_or_local_host(host: &str) -> bool {
    let lower = host.to_ascii_lowercase();
    if lower == "localhost"
        || lower.ends_with(".local")
        || lower.ends_with(".internal")
        || lower.ends_with(".localhost")
    {
        return true;
    }
    if let Ok(ip) = lower.trim_matches(|c| c == '[' || c == ']').parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => is_private_v4(v4),
            IpAddr::V6(v6) => {
                if let Some(mapped) = v6.to_ipv4_mapped() {
                    return is_private_v4(mapped);
                }
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
    }
    false
}

fn is_safe_model_id(model: &str) -> bool {
    !model.is_empty()
        && model.len() <= 128
        && model
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

const MAX_FETCH_BYTES: usize = 120_000;
const MAX_CONTEXT_CHARS: usize = 10_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProposedAction {
    pub id: String,
    pub action_type: String,
    pub target: String,
    pub description: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct AiReply {
    pub answer: String,
    pub used_context_url: Option<String>,
    pub proposed_actions: Vec<ProposedAction>,
}

pub struct PageContext {
    pub url: String,
    pub title: String,
    pub text: String,
}

pub fn is_valid_provider(provider: &str) -> bool {
    matches!(provider, "gemini" | "openai" | "anthropic" | "deepseek")
}

pub fn default_model_for_provider(provider: &str) -> &'static str {
    match provider {
        "openai" => "gpt-6.2-sol",
        "anthropic" => "claude-sonnet-5-5",
        "deepseek" => "deepseek-flash",
        _ => "gemini-4-hydrogen",
    }
}

#[cfg(not(target_os = "macos"))]
fn secret_file_path(app: &AppHandle, provider: &str, ext: &str) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Gagal mengakses direktori data aplikasi: {}", e))?
        .join("secrets");
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Gagal membuat direktori penyimpanan aman: {}", e))?;
    Ok(dir.join(format!("{}.{}", provider, ext)))
}

#[cfg(unix)]
#[cfg(not(target_os = "macos"))]
fn restrict_file_permissions(path: &PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

pub fn save_api_key(app: &AppHandle, provider: &str, api_key: &str) -> Result<(), String> {
    let trimmed = api_key.trim();
    if trimmed.is_empty() {
        return Err("API key tidak boleh kosong.".to_string());
    }

    #[cfg(target_os = "macos")]
    {
        let _ = app;
        let output = Command::new("/usr/bin/security")
            .args([
                "add-generic-password",
                "-U",
                "-s",
                KEYCHAIN_SERVICE,
                "-a",
                provider,
                "-w",
                trimmed,
            ])
            .output()
            .map_err(|e| format!("Gagal mengakses macOS Keychain: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Gagal menyimpan API key ke Keychain: {}", stderr.trim()));
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        let path = secret_file_path(app, provider, "dpapi")?;
        let script = r#"
Add-Type -AssemblyName System.Security
$plain = [System.Environment]::GetEnvironmentVariable('SANTWEB_SECRET')
$target = [System.Environment]::GetEnvironmentVariable('SANTWEB_SECRET_PATH')
$bytes = [System.Text.Encoding]::UTF8.GetBytes($plain)
$enc = [System.Security.Cryptography.ProtectedData]::Protect($bytes, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
[System.IO.File]::WriteAllBytes($target, $enc)
"#;
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("SANTWEB_SECRET", trimmed)
            .env("SANTWEB_SECRET_PATH", path.to_string_lossy().as_ref())
            .output()
            .map_err(|e| format!("Gagal mengakses Windows DPAPI: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!(
                "Gagal menyimpan API key dengan Windows DPAPI: {}",
                stderr.trim()
            ));
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        use std::io::Write;
        use std::process::Stdio;

        if let Ok(mut child) = Command::new("secret-tool")
            .args([
                "store",
                "--label",
                &format!("SantWeb AI ({})", provider),
                "service",
                KEYCHAIN_SERVICE,
                "account",
                provider,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(trimmed.as_bytes());
            }
            if let Ok(status) = child.wait() {
                if status.success() {
                    return Ok(());
                }
            }
        }

        // Fallback aman ke file 0600 khusus user jika daemon keyring belum aktif
        let path = secret_file_path(app, provider, "key")?;
        fs::write(&path, trimmed)
            .map_err(|e| format!("Gagal menyimpan API key di Linux: {}", e))?;
        restrict_file_permissions(&path);
        Ok(())
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let path = secret_file_path(app, provider, "key")?;
        fs::write(&path, trimmed)
            .map_err(|e| format!("Gagal menyimpan API key di perangkat: {}", e))?;
        restrict_file_permissions(&path);
        Ok(())
    }
}

pub fn load_api_key(app: &AppHandle, provider: &str) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let _ = app;
        let output = Command::new("/usr/bin/security")
            .args([
                "find-generic-password",
                "-s",
                KEYCHAIN_SERVICE,
                "-a",
                provider,
                "-w",
            ])
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let key = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if key.is_empty() {
            None
        } else {
            Some(key)
        }
    }

    #[cfg(target_os = "windows")]
    {
        let path = secret_file_path(app, provider, "dpapi").ok()?;
        if !path.exists() {
            return None;
        }
        let script = r#"
Add-Type -AssemblyName System.Security
$target = [System.Environment]::GetEnvironmentVariable('SANTWEB_SECRET_PATH')
$enc = [System.IO.File]::ReadAllBytes($target)
$dec = [System.Security.Cryptography.ProtectedData]::Unprotect($enc, $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser)
[System.Console]::Out.Write([System.Text.Encoding]::UTF8.GetString($dec))
"#;
        let output = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("SANTWEB_SECRET_PATH", path.to_string_lossy().as_ref())
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let key = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if key.is_empty() {
            None
        } else {
            Some(key)
        }
    }

    #[cfg(target_os = "linux")]
    {
        if let Ok(output) = Command::new("secret-tool")
            .args(["lookup", "service", KEYCHAIN_SERVICE, "account", provider])
            .output()
        {
            if output.status.success() {
                let key = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !key.is_empty() {
                    return Some(key);
                }
            }
        }

        let path = secret_file_path(app, provider, "key").ok()?;
        let key = fs::read_to_string(path).ok()?.trim().to_string();
        if key.is_empty() {
            None
        } else {
            Some(key)
        }
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let path = secret_file_path(app, provider, "key").ok()?;
        let key = fs::read_to_string(path).ok()?.trim().to_string();
        if key.is_empty() {
            None
        } else {
            Some(key)
        }
    }
}

pub fn delete_api_key(app: &AppHandle, provider: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let _ = app;
        let output = Command::new("/usr/bin/security")
            .args([
                "delete-generic-password",
                "-s",
                KEYCHAIN_SERVICE,
                "-a",
                provider,
            ])
            .output()
            .map_err(|e| format!("Gagal mengakses macOS Keychain: {}", e))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.contains("could not be found") {
                return Err(format!("Gagal menghapus API key: {}", stderr.trim()));
            }
        }
        Ok(())
    }

    #[cfg(target_os = "windows")]
    {
        let path = secret_file_path(app, provider, "dpapi")?;
        if path.exists() {
            fs::remove_file(path)
                .map_err(|e| format!("Gagal menghapus API key Windows: {}", e))?;
        }
        Ok(())
    }

    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("secret-tool")
            .args(["clear", "service", KEYCHAIN_SERVICE, "account", provider])
            .output();
        if let Ok(path) = secret_file_path(app, provider, "key") {
            if path.exists() {
                let _ = fs::remove_file(path);
            }
        }
        Ok(())
    }

    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        let path = secret_file_path(app, provider, "key")?;
        if path.exists() {
            fs::remove_file(path)
                .map_err(|e| format!("Gagal menghapus API key perangkat: {}", e))?;
        }
        Ok(())
    }
}

pub fn has_api_key(app: &AppHandle, provider: &str) -> bool {
    load_api_key(app, provider).is_some()
}

fn strip_tag_block(input: &str, tag: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let open_pat = format!("<{}", tag);
    let close_pat = format!("</{}>", tag);
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    while let Some(rel_start) = lower[cursor..].find(&open_pat) {
        let start = cursor + rel_start;
        out.push_str(&input[cursor..start]);

        if let Some(rel_end) = lower[start..].find(&close_pat) {
            cursor = start + rel_end + close_pat.len();
        } else {
            cursor = input.len();
            break;
        }
    }

    if cursor < input.len() {
        out.push_str(&input[cursor..]);
    }
    out
}

fn extract_title(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(start) = lower.find("<title") {
        if let Some(gt) = lower[start..].find('>') {
            let content_start = start + gt + 1;
            if let Some(end) = lower[content_start..].find("</title>") {
                return html[content_start..content_start + end]
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
    }
    String::new()
}

fn html_to_clean_text(html: &str) -> String {
    let mut s = strip_tag_block(html, "script");
    s = strip_tag_block(&s, "style");
    s = strip_tag_block(&s, "noscript");
    s = strip_tag_block(&s, "svg");

    let mut plain = String::with_capacity(s.len().min(MAX_CONTEXT_CHARS * 2));
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => {
                in_tag = true;
                plain.push(' ');
            }
            '>' => in_tag = false,
            _ if !in_tag => plain.push(ch),
            _ => {}
        }
    }

    let decoded = plain
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");

    let collapsed = decoded.split_whitespace().collect::<Vec<_>>().join(" ");
    collapsed.chars().take(MAX_CONTEXT_CHARS).collect()
}

pub async fn fetch_page_context(url: &str) -> Result<PageContext, String> {
    let parsed = reqwest::Url::parse(url)
        .map_err(|_| "URL halaman tidak valid untuk diambil konteksnya.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Konteks halaman hanya tersedia untuk URL http/https.".to_string());
    }
    if let Some(host) = parsed.host_str() {
        if is_private_or_local_host(host) {
            return Err("Demi keamanan, halaman localhost atau jaringan lokal tidak dikirim ke server AI.".to_string());
        }
    }

    let client = page_http_client()?;

    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Gagal mengambil halaman: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Halaman mengembalikan status {}.", resp.status()));
    }

    let bytes = resp
        .bytes()
        .await
        .map_err(|e| format!("Gagal membaca isi halaman: {}", e))?;
    let slice = &bytes[..bytes.len().min(MAX_FETCH_BYTES)];
    let html = String::from_utf8_lossy(slice);

    let title = extract_title(&html);
    let text = html_to_clean_text(&html);

    Ok(PageContext {
        url: url.to_string(),
        title,
        text,
    })
}

fn parse_proposed_actions(raw_answer: &str, base_ts: u64) -> (String, Vec<ProposedAction>) {
    let mut clean_lines = Vec::new();
    let mut actions = Vec::new();
    let mut idx = 0usize;

    for line in raw_answer.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("[ACTION:") && trimmed.ends_with(']') {
            let inner = &trimmed[8..trimmed.len() - 1];
            if let Some((kind, target)) = inner.split_once('|') {
                let kind_upper = kind.trim().to_ascii_uppercase();
                let target_clean = target.trim().to_string();
                if !target_clean.is_empty()
                    && matches!(kind_upper.as_str(), "OPEN_TAB" | "NAVIGATE" | "SEARCH")
                {
                    let description = match kind_upper.as_str() {
                        "OPEN_TAB" => format!("Buka tab baru ke {}", target_clean),
                        "NAVIGATE" => format!("Arahkan tab aktif ke {}", target_clean),
                        "SEARCH" => format!("Cari \"{}\" di mesin pencari", target_clean),
                        _ => target_clean.clone(),
                    };
                    actions.push(ProposedAction {
                        id: format!("act-{}-{}", base_ts, idx),
                        action_type: kind_upper,
                        target: target_clean,
                        description,
                    });
                    idx += 1;
                    continue;
                }
            }
        }
        clean_lines.push(line);
    }

    (clean_lines.join("\n").trim().to_string(), actions)
}

pub async fn ask_ai(
    app: &AppHandle,
    provider: &str,
    model: &str,
    prompt: &str,
    context: Option<&PageContext>,
    now_ts: u64,
) -> Result<AiReply, String> {
    let user_message = if let Some(ctx) = context {
        format!(
            "Halaman yang sedang dibuka:\nURL: {}\nJudul: {}\nCuplikan konten:\n{}\n\nPermintaan pengguna:\n{}",
            ctx.url,
            if ctx.title.is_empty() { "-" } else { &ctx.title },
            ctx.text,
            prompt
        )
    } else {
        prompt.to_string()
    };

    let mut reply = ask_ai_with_message(app, provider, model, &user_message, now_ts).await?;
    reply.used_context_url = context.map(|c| c.url.clone());
    Ok(reply)
}

pub async fn ask_ai_multi_context(
    app: &AppHandle,
    provider: &str,
    model: &str,
    prompt: &str,
    contexts: &[PageContext],
    now_ts: u64,
) -> Result<AiReply, String> {
    if contexts.is_empty() {
        return Err("Tidak ada konten tab yang berhasil diambil untuk riset.".to_string());
    }

    let per_tab_limit = (MAX_CONTEXT_CHARS / contexts.len()).max(1800);
    let mut sections = Vec::with_capacity(contexts.len());
    for (idx, ctx) in contexts.iter().enumerate() {
        let excerpt: String = ctx.text.chars().take(per_tab_limit).collect();
        sections.push(format!(
            "[Sumber {}]\nJudul: {}\nURL: {}\nCuplikan:\n{}",
            idx + 1,
            if ctx.title.is_empty() { "-" } else { &ctx.title },
            ctx.url,
            excerpt
        ));
    }

    let user_message = format!(
        "Berikut adalah {} tab yang dipilih pengguna untuk riset perbandingan/sintesis:\n\n{}\n\nInstruksi riset pengguna:\n{}\n\nSajikan sintesis yang terstruktur, sebutkan sumber [Sumber N] untuk setiap poin penting, dan jangan mengarang fakta di luar konteks.",
        contexts.len(),
        sections.join("\n\n---\n\n"),
        prompt
    );

    let mut reply = ask_ai_with_message(app, provider, model, &user_message, now_ts).await?;
    reply.used_context_url = Some(format!("{} tab riset", contexts.len()));
    Ok(reply)
}

async fn ask_ai_with_message(
    app: &AppHandle,
    provider: &str,
    model: &str,
    user_message: &str,
    now_ts: u64,
) -> Result<AiReply, String> {
    let api_key = load_api_key(app, provider).ok_or_else(|| {
        format!(
            "API key untuk {} belum diatur. Masukkan API key di pengaturan AI Agent.",
            provider
        )
    })?;

    let system_prompt = "Kamu adalah SantWeb AI, asisten browsing bawaan di SantWeb. \
Jawab dengan ringkas, jelas, dan akurat dalam bahasa yang sama dengan pengguna. \
Jangan pernah mengarang fakta yang tidak ada di konteks halaman. \
Jika pengguna meminta membuka situs, membuka tab baru, atau mencari sesuatu di web, \
tulis usulan aksi di baris terpisah dengan format persis salah satu dari:\n\
[ACTION:OPEN_TAB|https://...]\n\
[ACTION:NAVIGATE|https://...]\n\
[ACTION:SEARCH|kata kunci]\n\
Aksi tersebut TIDAK akan dijalankan otomatis sebelum pengguna menyetujuinya.";

    let effective_model = if model.trim().is_empty() {
        default_model_for_provider(provider)
    } else {
        model.trim()
    };
    if !is_safe_model_id(effective_model) {
        return Err("Format Model ID tidak valid. Gunakan huruf, angka, '-', '_', atau '.'.".to_string());
    }

    let client = ai_http_client()?;

    let raw_text = match provider {
        "openai" | "deepseek" => {
            let (endpoint, provider_label) = if provider == "deepseek" {
                ("https://api.deepseek.com/chat/completions", "DeepSeek")
            } else {
                ("https://api.openai.com/v1/chat/completions", "OpenAI")
            };
            let body = json!({
                "model": effective_model,
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_message }
                ]
            });

            let resp = client
                .post(endpoint)
                .header("Authorization", format!("Bearer {}", api_key))
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Gagal menghubungi {} API: {}", provider_label, e))?;

            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Gagal membaca respons {}: {}", provider_label, e))?;

            if !status.is_success() {
                let err_msg = val["error"]["message"]
                    .as_str()
                    .unwrap_or("Permintaan API ditolak.");
                return Err(format!("{} Error ({}): {}", provider_label, status, err_msg));
            }

            val["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string()
        }
        "anthropic" => {
            let body = json!({
                "model": effective_model,
                "max_tokens": 4096,
                "system": system_prompt,
                "messages": [
                    { "role": "user", "content": user_message }
                ]
            });

            let resp = client
                .post("https://api.anthropic.com/v1/messages")
                .header("x-api-key", api_key)
                .header("anthropic-version", "2023-06-01")
                .header("content-type", "application/json")
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Gagal menghubungi Anthropic API: {}", e))?;

            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Gagal membaca respons Anthropic: {}", e))?;

            if !status.is_success() {
                let err_msg = val["error"]["message"]
                    .as_str()
                    .unwrap_or("Permintaan Anthropic ditolak.");
                return Err(format!("Anthropic Error ({}): {}", status, err_msg));
            }

            val["content"]
                .as_array()
                .map(|blocks| {
                    blocks
                        .iter()
                        .filter_map(|b| b["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default()
        }
        _ => {
            let endpoint = format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
                effective_model
            );
            let body = json!({
                "system_instruction": {
                    "parts": [{ "text": system_prompt }]
                },
                "contents": [{
                    "parts": [{ "text": user_message }]
                }]
            });

            let resp = client
                .post(&endpoint)
                .header("x-goog-api-key", api_key)
                .header("Content-Type", "application/json")
                .json(&body)
                .send()
                .await
                .map_err(|e| format!("Gagal menghubungi Gemini API: {}", e))?;

            let status = resp.status();
            let val: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Gagal membaca respons Gemini: {}", e))?;

            if !status.is_success() {
                let err_msg = val["error"]["message"]
                    .as_str()
                    .unwrap_or("Permintaan Gemini ditolak.");
                return Err(format!("Gemini Error ({}): {}", status, err_msg));
            }

            val["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .unwrap_or("")
                .to_string()
        }
    };

    let (clean_answer, proposed_actions) = parse_proposed_actions(&raw_text, now_ts);

    Ok(AiReply {
        answer: if clean_answer.is_empty() {
            "Tidak ada respons teks dari model AI.".to_string()
        } else {
            clean_answer
        },
        used_context_url: None,
        proposed_actions,
    })
}
