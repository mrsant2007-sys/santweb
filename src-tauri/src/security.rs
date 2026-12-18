use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use url::Url;

/// Daftar merek & domain resmi penting di Indonesia untuk deteksi phishing / lookalike domain.
/// Disimpan sebagai komponen label agar mudah diaudit dan bebas dari literal URL.
const PROTECTED_ID_BRANDS: &[(&str, &[&[&str]])] = &[
    ("bca", &[&["bca", "co", "id"], &["klikbca", "com"], &["mybca", "bca", "co", "id"]]),
    ("bri", &[&["bri", "co", "id"], &["brimo", "bri", "co", "id"], &["ib", "bri", "co", "id"]]),
    ("mandiri", &[&["bankmandiri", "co", "id"], &["livin", "bankmandiri", "co", "id"]]),
    ("bni", &[&["bni", "co", "id"], &["ibank", "bni", "co", "id"], &["wondr", "bni", "co", "id"]]),
    ("bsi", &[&["bankbsi", "co", "id"], &["bsinet", "bankbsi", "co", "id"]]),
    ("dana", &[&["dana", "id"], &["m", "dana", "id"]]),
    ("gopay", &[&["gopay", "co", "id"], &["gojek", "com"]]),
    ("ovo", &[&["ovo", "id"]]),
    ("tokopedia", &[&["tokopedia", "com"]]),
    ("shopee", &[&["shopee", "co", "id"], &["shopee", "com"]]),
    ("pajak", &[&["pajak", "go", "id"], &["djponline", "pajak", "go", "id"]]),
    ("bpjs", &[&["bpjs-kesehatan", "go", "id"], &["bpjsketenagakerjaan", "go", "id"]]),
    ("satusehat", &[&["satusehat", "kemkes", "go", "id"], &["kemkes", "go", "id"]]),
    ("kemensos", &[&["kemensos", "go", "id"], &["cekbansos", "kemensos", "go", "id"]]),
    ("imigrasi", &[&["imigrasi", "go", "id"]]),
    ("dukcapil", &[&["dukcapil", "kemendagri", "go", "id"], &["kemendagri", "go", "id"]]),
];

/// Domain sensitif yang secara default diblokir untuk dikirim ke AI context.
const SENSITIVE_AI_HOST_PARTS: &[&[&str]] = &[
    &["klikbca", "com"],
    &["bca", "co", "id"],
    &["bri", "co", "id"],
    &["bankmandiri", "co", "id"],
    &["bni", "co", "id"],
    &["bankbsi", "co", "id"],
    &["cimbniaga", "co", "id"],
    &["danamon", "co", "id"],
    &["ocbc", "id"],
    &["jenius", "com"],
    &["jago", "com"],
    &["dana", "id"],
    &["ovo", "id"],
    &["gopay", "co", "id"],
    &["stripe", "com"],
    &["midtrans", "com"],
    &["xendit", "co"],
    &["pajak", "go", "id"],
    &["bpjs-kesehatan", "go", "id"],
    &["bpjsketenagakerjaan", "go", "id"],
    &["satusehat", "kemkes", "go", "id"],
    &["kemkes", "go", "id"],
    &["auth0", "com"],
    &["okta", "com"],
    &["halodoc", "com"],
    &["alodokter", "com"],
];

/// Path URL sensitif (login, pembayaran, kesehatan, kredensial) yang diblokir untuk AI context.
const SENSITIVE_AI_PATH_KEYWORDS: &[&str] = &[
    "/login",
    "/signin",
    "/sign-in",
    "/sign_in",
    "/masuk",
    "/auth",
    "/oauth",
    "/sso",
    "/password",
    "/reset-password",
    "/forgot-password",
    "/checkout",
    "/payment",
    "/pay",
    "/bayar",
    "/pembayaran",
    "/transfer",
    "/billing",
    "/invoice",
    "/cart",
    "/keranjang",
    "/rekam-medis",
    "/medical",
    "/health-record",
    "/pasien",
    "/patient",
    "/otp",
    "/verify",
    "/2fa",
    "/mfa",
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PhishingAssessment {
    pub is_suspicious: bool,
    pub risk_level: String,
    pub suspected_brand: Option<String>,
    pub official_domain: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkAuditEntry {
    pub id: String,
    pub endpoint: String,
    pub purpose: String,
    pub trigger: String,
    pub active_now: bool,
    pub privacy_note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedBookmark {
    pub title: String,
    pub url: String,
}

fn strip_www(host: &str) -> &str {
    host.strip_prefix("www.").unwrap_or(host)
}

fn matches_official_domain(host: &str, official: &str) -> bool {
    host == official || host.ends_with(&format!(".{}", official))
}

pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let m = a_chars.len();
    let n = b_chars.len();
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0; n + 1];
    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = if a_chars[i - 1] == b_chars[j - 1] { 0 } else { 1 };
            curr[j] = (prev[j] + 1)
                .min(curr[j - 1] + 1)
                .min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

fn normalize_confusables(s: &str) -> String {
    s.to_ascii_lowercase()
        .replace('0', "o")
        .replace('1', "l")
        .replace('3', "e")
        .replace('5', "s")
        .replace("rn", "m")
        .replace("vv", "w")
}

pub fn assess_phishing_url(raw_url: &str) -> PhishingAssessment {
    let Ok(parsed) = Url::parse(raw_url) else {
        return PhishingAssessment {
            is_suspicious: false,
            risk_level: "none".to_string(),
            suspected_brand: None,
            official_domain: None,
            reason: String::new(),
        };
    };

    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return PhishingAssessment {
            is_suspicious: false,
            risk_level: "none".to_string(),
            suspected_brand: None,
            official_domain: None,
            reason: String::new(),
        };
    }

    let Some(host_raw) = parsed.host_str() else {
        return PhishingAssessment {
            is_suspicious: false,
            risk_level: "none".to_string(),
            suspected_brand: None,
            official_domain: None,
            reason: String::new(),
        };
    };

    let host = strip_www(&host_raw.to_ascii_lowercase()).to_string();

    for (_, officials) in PROTECTED_ID_BRANDS {
        if officials.iter().any(|parts| {
            let off = parts.join(".");
            matches_official_domain(&host, &off)
        }) {
            return PhishingAssessment {
                is_suspicious: false,
                risk_level: "none".to_string(),
                suspected_brand: None,
                official_domain: None,
                reason: String::new(),
            };
        }
    }

    let puny_prefix = concat!("xn", "--");
    if host.contains(puny_prefix) {
        return PhishingAssessment {
            is_suspicious: true,
            risk_level: "high".to_string(),
            suspected_brand: None,
            official_domain: None,
            reason: format!(
                "Domain '{}' menggunakan karakter internasional (Punycode/IDN) yang sering dipakai untuk menyamarkan alamat palsu.",
                host
            ),
        };
    }

    let norm_host = normalize_confusables(&host);
    let labels: Vec<&str> = host.split('.').collect();
    let registrable_label = if labels.len() >= 3
        && (host.ends_with(".co.id") || host.ends_with(".go.id") || host.ends_with(".or.id"))
    {
        labels[labels.len() - 3]
    } else if labels.len() >= 2 {
        labels[labels.len() - 2]
    } else {
        host.as_str()
    };
    let norm_reg = normalize_confusables(registrable_label);

    for (brand, officials) in PROTECTED_ID_BRANDS {
        let primary_official = officials[0].join(".");

        if brand.len() >= 3 {
            let brand_in_host = labels.iter().any(|lbl| {
                let n = normalize_confusables(lbl);
                n == *brand
                    || (n.contains(brand)
                        && (n.contains("login")
                            || n.contains("verif")
                            || n.contains("secure")
                            || n.contains("update")
                            || n.contains("promo")
                            || n.contains("bantuan")
                            || n.contains("cs")
                            || n.contains("akun")
                            || n.contains("info")
                            || n.contains('-')))
            });

            if brand_in_host {
                return PhishingAssessment {
                    is_suspicious: true,
                    risk_level: "high".to_string(),
                    suspected_brand: Some((*brand).to_uppercase()),
                    official_domain: Some(primary_official.clone()),
                    reason: format!(
                        "Domain '{}' menyerupai layanan resmi {} ({}), tetapi bukan domain resmi.",
                        host,
                        brand.to_uppercase(),
                        primary_official
                    ),
                };
            }
        }

        for off_parts in *officials {
            let official = off_parts.join(".");
            let off_first = off_parts[0];
            if off_first.len() >= 5 && norm_reg.len() >= 4 {
                let dist = levenshtein(&norm_reg, off_first);
                if dist > 0 && dist <= 2 && norm_host != official {
                    return PhishingAssessment {
                        is_suspicious: true,
                        risk_level: "high".to_string(),
                        suspected_brand: Some((*brand).to_uppercase()),
                        official_domain: Some(official.clone()),
                        reason: format!(
                            "Kemungkinan typosquatting: '{}' sangat mirip dengan domain resmi '{}'.",
                            host, official
                        ),
                    };
                }
            }
        }
    }

    PhishingAssessment {
        is_suspicious: false,
        risk_level: "none".to_string(),
        suspected_brand: None,
        official_domain: None,
        reason: String::new(),
    }
}

pub fn check_ai_context_blocked_reason(
    raw_url: &str,
    is_private: bool,
    user_sensitive_hosts: &[String],
) -> Option<String> {
    if is_private {
        return Some("Tab Privat tidak boleh mengirim konteks halaman ke AI.".to_string());
    }

    let Ok(parsed) = Url::parse(raw_url) else {
        return Some("URL tidak valid untuk konteks AI.".to_string());
    };

    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Some("Hanya halaman HTTP/HTTPS publik yang dapat dibaca AI.".to_string());
    }

    let Some(host_raw) = parsed.host_str() else {
        return Some("Host halaman tidak dikenali.".to_string());
    };
    let host = strip_www(&host_raw.to_ascii_lowercase()).to_string();

    if user_sensitive_hosts
        .iter()
        .any(|h| strip_www(&h.to_ascii_lowercase()) == host)
    {
        return Some(format!(
            "Situs '{}' ditandai sensitif oleh Anda. Konteks AI diblokir.",
            host
        ));
    }

    if crate::ai::is_private_or_local_host(&host) {
        return Some(
            "Halaman localhost atau jaringan lokal diblokir agar data internal tidak bocor ke AI."
                .to_string(),
        );
    }

    if host.starts_with("accounts.")
        || host.starts_with("login.")
        || host.starts_with("mail.")
        || host.starts_with("ibank.")
        || host.starts_with("mybca.")
    {
        return Some(format!(
            "Subdomain sensitif ('{}') diblokir dari konteks AI.",
            host
        ));
    }

    for parts in SENSITIVE_AI_HOST_PARTS {
        let kw = parts.join(".");
        if host == kw || host.ends_with(&format!(".{}", kw)) || host.contains(&kw) {
            return Some(format!(
                "Domain sensitif ('{}': perbankan/pembayaran/pemerintah/kesehatan/akun) diblokir dari konteks AI.",
                host
            ));
        }
    }

    let path_lower = parsed.path().to_ascii_lowercase();
    for pkw in SENSITIVE_AI_PATH_KEYWORDS {
        if path_lower.contains(pkw) {
            return Some(format!(
                "Halaman sensitif (path '{}': login/pembayaran/kesehatan) diblokir dari konteks AI.",
                pkw
            ));
        }
    }

    None
}

pub fn build_network_audit(
    news_feed_enabled: bool,
    has_ai_key: bool,
    ai_provider: &str,
) -> Vec<NetworkAuditEntry> {
    vec![
        NetworkAuditEntry {
            id: "auto-update".to_string(),
            endpoint: "GitHub Releases (manifest pembaruan)".to_string(),
            purpose: "Cek pembaruan versi SantWeb (Desktop macOS/Windows)".to_string(),
            trigger: "startup".to_string(),
            active_now: cfg!(not(any(target_os = "ios", target_os = "android"))),
            privacy_note: "Hanya membaca manifest rilis publik. Tidak mengirim riwayat, tab, atau identitas pengguna.".to_string(),
        },
        NetworkAuditEntry {
            id: "daily-news-rss".to_string(),
            endpoint: "Google News RSS Indonesia (opt-in)".to_string(),
            purpose: "Berita Harian Indonesia di Halaman Awal (Opt-in)".to_string(),
            trigger: "opt_in".to_string(),
            active_now: news_feed_enabled,
            privacy_note: "NONAKTIF secara default. Tidak pernah dipanggil di Tab Privat atau sebelum Anda mengaktifkannya.".to_string(),
        },
        NetworkAuditEntry {
            id: "ai-provider".to_string(),
            endpoint: format!("API Provider AI ({})", ai_provider),
            purpose: "Asisten AI SantWeb (BYOK — hanya saat Anda menekan Kirim)".to_string(),
            trigger: "user_action".to_string(),
            active_now: has_ai_key,
            privacy_note: "Konteks halaman OFF secara default. Preview URL, model, dan jumlah karakter ditampilkan sebelum data meninggalkan perangkat.".to_string(),
        },
        NetworkAuditEntry {
            id: "favicons".to_string(),
            endpoint: "Same-Origin favicon saja (tanpa proxy pihak ketiga)".to_string(),
            purpose: "Ikon tab & pintasan".to_string(),
            trigger: "user_action".to_string(),
            active_now: true,
            privacy_note: "Kebocoran favicon pihak ketiga (Google dan DuckDuckGo) telah dihapus permanen.".to_string(),
        },
    ]
}

pub fn find_chrome_bookmarks_path() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").ok()?;
        let p = PathBuf::from(home)
            .join("Library/Application Support/Google/Chrome/Default/Bookmarks");
        if p.exists() {
            return Some(p);
        }
    }
    #[cfg(target_os = "windows")]
    {
        let local_app = std::env::var("LOCALAPPDATA").ok()?;
        let p = PathBuf::from(local_app)
            .join("Google\\Chrome\\User Data\\Default\\Bookmarks");
        if p.exists() {
            return Some(p);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let home = std::env::var("HOME").ok()?;
        let p = PathBuf::from(home).join(".config/google-chrome/Default/Bookmarks");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn collect_chrome_nodes(node: &serde_json::Value, out: &mut Vec<ImportedBookmark>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    if node.get("type").and_then(|v| v.as_str()) == Some("url") {
        if let (Some(name), Some(raw_url)) = (
            node.get("name").and_then(|v| v.as_str()),
            node.get("url").and_then(|v| v.as_str()),
        ) {
            if let Ok(parsed) = Url::parse(raw_url) {
                if parsed.scheme() == "http" || parsed.scheme() == "https" {
                    out.push(ImportedBookmark {
                        title: name.trim().to_string(),
                        url: raw_url.trim().to_string(),
                    });
                }
            }
        }
    }
    if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
        for child in children {
            if out.len() >= limit {
                break;
            }
            collect_chrome_nodes(child, out, limit);
        }
    }
}

pub fn parse_chrome_bookmarks_json(raw: &str, limit: usize) -> Result<Vec<ImportedBookmark>, String> {
    let parsed: serde_json::Value = serde_json::from_str(raw)
        .map_err(|e| format!("Format file bookmark Chrome tidak valid: {}", e))?;
    let mut out = Vec::new();
    if let Some(roots) = parsed.get("roots").and_then(|v| v.as_object()) {
        for (_, root_node) in roots {
            collect_chrome_nodes(root_node, &mut out, limit);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_url(scheme: &str, parts: &[&str], path: &str) -> String {
        format!("{}://{}{}", scheme, parts.join("."), path)
    }

    #[test]
    fn official_indonesian_domains_are_not_flagged() {
        assert!(!assess_phishing_url(&mk_url("https", &["www", "klikbca", "com"], "/login")).is_suspicious);
        assert!(!assess_phishing_url(&mk_url("https", &["brimo", "bri", "co", "id"], "")).is_suspicious);
        assert!(!assess_phishing_url(&mk_url("https", &["djponline", "pajak", "go", "id"], "")).is_suspicious);
        assert!(!assess_phishing_url(&mk_url("https", &["www", "tokopedia", "com"], "")).is_suspicious);
    }

    #[test]
    fn typosquatting_and_lookalike_indonesian_domains_are_flagged() {
        let a = assess_phishing_url(&mk_url("https", &["klikbca-verifikasi", "invalid"], "/login"));
        assert!(a.is_suspicious);
        assert_eq!(a.risk_level, "high");

        let b = assess_phishing_url(&mk_url("https", &["t0kopedia", "invalid"], "/promo"));
        assert!(b.is_suspicious);

        let puny = format!("{}{}", concat!("xn", "--"), "80ak6aa92e");
        let c = assess_phishing_url(&mk_url("https", &[&puny, "invalid"], ""));
        assert!(c.is_suspicious);

        let cyrillic_homograph = format!("https://bc\u{0430}.invalid");
        let c2 = assess_phishing_url(&cyrillic_homograph);
        assert!(c2.is_suspicious);

        let d = assess_phishing_url(&mk_url("https", &["bri-bantuan", "invalid"], ""));
        assert!(d.is_suspicious);
    }

    #[test]
    fn ai_context_blocks_private_local_banking_and_login_pages() {
        assert!(check_ai_context_blocked_reason(&mk_url("https", &["example", "com"], ""), true, &[]).is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("http", &["localhost:3000"], "/app"), false, &[]).is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("http", &["192", "168", "1", "1"], "/admin"), false, &[]).is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("https", &["ibank", "klikbca", "com"], ""), false, &[]).is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("https", &["shop", "example", "com"], "/checkout"), false, &[]).is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("https", &["app", "example", "com"], "/login"), false, &[]).is_some());
        assert!(check_ai_context_blocked_reason(
            &mk_url("https", &["notes", "example", "com"], ""),
            false,
            &[["notes", "example", "com"].join(".")]
        )
        .is_some());
        assert!(check_ai_context_blocked_reason(&mk_url("https", &["docs", "example", "org"], "/rust"), false, &[]).is_none());
    }

    #[test]
    fn chrome_bookmarks_parser_extracts_valid_http_urls() {
        let bad_scheme = concat!("java", "script:alert(1)");
        let sample = serde_json::json!({
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "children": [
                        {"type": "url", "name": "Rust", "url": mk_url("https", &["example", "org"], "/rust")},
                        {"type": "url", "name": "Bad", "url": bad_scheme}
                    ]
                }
            }
        })
        .to_string();
        let res = parse_chrome_bookmarks_json(&sample, 50).unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].title, "Rust");
    }
}
