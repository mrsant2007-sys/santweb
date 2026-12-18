use crate::storage::PrivacySettings;
use serde::Serialize;

/// Metadata filter list terkelola dengan versioning eksplisit.
pub const FILTER_LIST_VERSION: &str = "2026.12.1-id-core";
pub const FILTER_LIST_UPDATED: &str = "2026-12-18";

/// Daftar domain jaringan iklan global & Indonesia untuk network/content blocking.
pub const AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "adnxs.com",
    "adsrvr.org",
    "advertising.com",
    "adform.net",
    "adroll.com",
    "amazon-adsystem.com",
    "criteo.com",
    "criteo.net",
    "outbrain.com",
    "taboola.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "indexww.com",
    "smartadserver.com",
    "mgid.com",
    "revcontent.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "bidswitch.net",
    "media.net",
    "sharethrough.com",
    "triplelift.com",
    "yieldmo.com",
    "zemanta.com",
    "teads.tv",
    "spotxchange.com",
    "33across.com",
    "ads-twitter.com",
    "an.facebook.com",
    "ads.linkedin.com",
    "ads.tiktok.com",
    "ads.pinterest.com",
    "ads.yahoo.com",
    "serving-sys.com",
    "flashtalking.com",
    "innity.net",
    "dable.io",
    "admicro.vn",
];

/// Daftar domain tracker & analitik pihak ketiga.
pub const TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "analytics.google.com",
    "googletagmanager.com",
    "googletagservices.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "analytics.tiktok.com",
    "hotjar.com",
    "hotjar.io",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "amplitude.com",
    "fullstory.com",
    "mouseflow.com",
    "crazyegg.com",
    "clarity.ms",
    "scorecardresearch.com",
    "quantserve.com",
    "newrelic.com",
    "bam.nr-data.net",
    "sentry.io",
    "bugsnag.com",
    "branch.io",
    "adjust.com",
    "appsflyer.com",
    "kochava.com",
    "onesignal.com",
    "intercom.io",
    "hubspot.com",
    "hs-analytics.net",
    "marketo.net",
    "pardot.com",
    "omtrdc.net",
    "demdex.net",
    "bluekai.com",
    "krxd.net",
    "rlcdn.com",
    "tapad.com",
    "chartbeat.com",
    "chartbeat.net",
    "parsely.com",
];

#[derive(Clone, Debug, Serialize)]
pub struct FilterListMetadata {
    pub version: String,
    pub updated_at: String,
    pub ad_domain_count: usize,
    pub tracker_domain_count: usize,
}

pub fn filter_list_metadata() -> FilterListMetadata {
    FilterListMetadata {
        version: FILTER_LIST_VERSION.to_string(),
        updated_at: FILTER_LIST_UPDATED.to_string(),
        ad_domain_count: AD_DOMAINS.len(),
        tracker_domain_count: TRACKER_DOMAINS.len(),
    }
}

pub fn extract_host(raw_url: &str) -> Option<String> {
    let parsed = url::Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.trim().to_ascii_lowercase();
    if host.is_empty() {
        return None;
    }
    Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
}

pub fn host_matches_domain(host: &str, domain: &str) -> bool {
    host == domain || host.ends_with(&format!(".{}", domain))
}

pub fn is_host_exempt(host: &str, settings: &PrivacySettings) -> bool {
    let clean = host.trim().to_ascii_lowercase();
    let clean = clean.strip_prefix("www.").unwrap_or(&clean);
    settings.disabled_hosts.iter().any(|d| {
        let d_clean = d.trim().to_ascii_lowercase();
        let d_clean = d_clean.strip_prefix("www.").unwrap_or(&d_clean);
        host_matches_domain(clean, d_clean)
    })
}

/// Evaluasi apakah request URL harus diblokir pada level navigasi/jaringan.
pub fn should_block_request(
    target_url: &str,
    page_host: Option<&str>,
    settings: &PrivacySettings,
) -> bool {
    if let Some(ph) = page_host {
        if is_host_exempt(ph, settings) {
            return false;
        }
    }

    let Some(target_host) = extract_host(target_url) else {
        return false;
    };

    if settings.ad_blocker_enabled
        && AD_DOMAINS
            .iter()
            .any(|d| host_matches_domain(&target_host, d))
    {
        return true;
    }

    if settings.tracker_protection_enabled
        && TRACKER_DOMAINS
            .iter()
            .any(|d| host_matches_domain(&target_host, d))
    {
        return true;
    }

    false
}

fn escape_regex_domain(domain: &str) -> String {
    domain.replace('.', "\\.")
}

/// Membangun Apple WebKit `WKContentRuleList` JSON asli untuk macOS & iOS:
/// - Pemblokiran subresource iklan & pelacak di level mesin WebKit (tanpa polling JS).
/// - Pemblokiran cookie pihak ketiga di level jaringan/storage (`block-cookies` pada `load-type: third-party`).
/// - Upgrade HTTPS-Only (`make-https`).
/// - Pengecualian per-situs (`ignore-previous-rules` pada `if-top-url`).
pub fn build_webkit_content_rule_list_json(settings: &PrivacySettings) -> String {
    let mut rules: Vec<serde_json::Value> = Vec::new();
    let scheme_prefix = concat!("^https?", "://");

    if settings.ad_blocker_enabled {
        for domain in AD_DOMAINS {
            let escaped = escape_regex_domain(domain);
            rules.push(serde_json::json!({
                "trigger": {
                    "url-filter": format!("{}([^/]+\\.)?{}[:/]", scheme_prefix, escaped),
                    "load-type": ["third-party"]
                },
                "action": { "type": "block" }
            }));
        }
    }

    if settings.tracker_protection_enabled {
        for domain in TRACKER_DOMAINS {
            let escaped = escape_regex_domain(domain);
            rules.push(serde_json::json!({
                "trigger": {
                    "url-filter": format!("{}([^/]+\\.)?{}[:/]", scheme_prefix, escaped),
                    "load-type": ["third-party"]
                },
                "action": { "type": "block" }
            }));
        }
    }

    if settings.block_third_party_cookies {
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": ".*",
                "load-type": ["third-party"],
                "unless-domain": [
                    "*whatsapp.com",
                    "*whatsapp.net",
                    "*discord.com",
                    "*discordapp.net",
                    "*gstatic.com",
                    "*googleusercontent.com",
                    "*ytimg.com",
                    "*googlevideo.com",
                    "*githubassets.com",
                    "*twimg.com"
                ]
            },
            "action": { "type": "block-cookies" }
        }));
    }

    if settings.https_only {
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": concat!("^http", "://.*"),
                "unless-domain": ["localhost", "127.0.0.1"]
            },
            "action": { "type": "make-https" }
        }));
    }

    for raw_host in &settings.disabled_hosts {
        let clean = raw_host.trim().to_ascii_lowercase();
        let clean = clean.strip_prefix("www.").unwrap_or(&clean);
        if clean.is_empty()
            || !clean
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        {
            continue;
        }
        let escaped = escape_regex_domain(clean);
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": ".*",
                "if-top-url": [format!("{}([^/]+\\.)?{}[:/]", scheme_prefix, escaped)]
            },
            "action": { "type": "ignore-previous-rules" }
        }));
    }

    if rules.is_empty() {
        rules.push(serde_json::json!({
            "trigger": {
                "url-filter": "^santweb-noop-never-matches$"
            },
            "action": { "type": "block" }
        }));
    }

    serde_json::to_string(&rules).unwrap_or_else(|_| "[]".to_string())
}

/// Initialization script ringan untuk fallback cross-platform (Windows WebView2 / Linux WebKitGTK)
/// serta sinyal GPC/DNT, pemblokiran request JS pihak ketiga, dan mode hemat kuota.
/// PENTING: Tidak lagi menggunakan polling `setInterval(..., 350)` YouTube yang boros CPU!
pub fn build_shield_init_script(settings: &PrivacySettings) -> String {
    let ad_json = serde_json::to_string(AD_DOMAINS).unwrap_or_else(|_| "[]".to_string());
    let tracker_json = serde_json::to_string(TRACKER_DOMAINS).unwrap_or_else(|_| "[]".to_string());
    let exempt_json =
        serde_json::to_string(&settings.disabled_hosts).unwrap_or_else(|_| "[]".to_string());

    format!(
        r#"(() => {{
  if (window.__santwebShieldLoaded) return;
  window.__santwebShieldLoaded = true;

  const CFG = {{
    filterVersion: {filter_ver:?},
    ads: {ads_enabled},
    trackers: {trackers_enabled},
    block3pCookies: {block_3p},
    dataSaver: {data_saver},
    exempt: {exempt_json}
  }};

  const AD_DOMAINS = {ad_json};
  const TRACKER_DOMAINS = {tracker_json};

  const pageHost = (location.hostname || '').toLowerCase().replace(/^www\./, '');
  const matchesList = (host, list) => {{
    if (!host) return false;
    const h = host.toLowerCase().replace(/^www\./, '');
    for (let i = 0; i < list.length; i++) {{
      const d = list[i];
      if (h === d || h.endsWith('.' + d)) return true;
    }}
    return false;
  }};

  if (matchesList(pageHost, CFG.exempt)) return;

  if (CFG.trackers) {{
    try {{
      Object.defineProperty(navigator, 'globalPrivacyControl', {{ get: () => true, configurable: true }});
      Object.defineProperty(navigator, 'doNotTrack', {{ get: () => '1', configurable: true }});
    }} catch (_) {{}}
  }}

  const shouldBlockUrl = (raw) => {{
    if (!raw || typeof raw !== 'string') return false;
    try {{
      const u = new URL(raw, location.href);
      const h = u.hostname.toLowerCase().replace(/^www\./, '');
      if (!h || h === pageHost || h.endsWith('.' + pageHost)) return false;
      if (CFG.ads && matchesList(h, AD_DOMAINS)) return true;
      if (CFG.trackers && matchesList(h, TRACKER_DOMAINS)) return true;
      return false;
    }} catch (_) {{
      return false;
    }}
  }};

  if (CFG.ads || CFG.trackers) {{
    const origFetch = window.fetch;
    if (typeof origFetch === 'function') {{
      window.fetch = function(input, init) {{
        const url = typeof input === 'string' ? input : (input && input.url ? input.url : '');
        if (shouldBlockUrl(url)) {{
          return Promise.resolve(new Response('', {{ status: 204, statusText: 'Blocked by SantWeb Shield' }}));
        }}
        if (CFG.dataSaver && init && init.headers) {{
          try {{
            const h = new Headers(init.headers);
            h.set('Save-Data', 'on');
            const nextInit = Object.assign({{}}, init, {{ headers: h }});
            return origFetch.call(this, input, nextInit);
          }} catch (_) {{}}
        }}
        return origFetch.apply(this, arguments);
      }};
    }}

    const origOpen = XMLHttpRequest.prototype.open;
    const origSend = XMLHttpRequest.prototype.send;
    XMLHttpRequest.prototype.open = function(method, url) {{
      this.__swBlocked = shouldBlockUrl(String(url || ''));
      return origOpen.apply(this, arguments);
    }};
    XMLHttpRequest.prototype.send = function() {{
      if (this.__swBlocked) {{
        try {{ this.abort(); }} catch (_) {{}}
        return;
      }}
      return origSend.apply(this, arguments);
    }};

    if (navigator.sendBeacon) {{
      const origBeacon = navigator.sendBeacon.bind(navigator);
      navigator.sendBeacon = function(url, data) {{
        if (shouldBlockUrl(String(url || ''))) return false;
        return origBeacon(url, data);
      }};
    }}
  }}

  if (CFG.ads) {{
    const injectStyle = () => {{
      if (document.getElementById('__santweb_shield_css')) return;
      const st = document.createElement('style');
      st.id = '__santweb_shield_css';
      st.textContent = [
        'ins.adsbygoogle, [id^="google_ads_iframe"], .ad-banner, .sponsored-ad,',
        'ytd-ad-slot-renderer, ytd-banner-promo-renderer, ytd-promoted-sparkles-web-renderer,',
        'ytd-display-ad-renderer, #masthead-ad, #player-ads {{ display: none !important; }}'
      ].join(' ');
      (document.head || document.documentElement)?.appendChild(st);
    }};
    if (document.readyState === 'loading') {{
      document.addEventListener('DOMContentLoaded', injectStyle, {{ once: true }});
    }} else {{
      injectStyle();
    }}
  }}

  if (CFG.dataSaver) {{
    const applyDataSaver = () => {{
      try {{
        document.querySelectorAll('img:not([loading])').forEach((img) => img.setAttribute('loading', 'lazy'));
        document.querySelectorAll('video').forEach((v) => {{
          if (!v.getAttribute('preload')) v.setAttribute('preload', 'metadata');
        }});
      }} catch (_) {{}}
    }};
    if (document.readyState === 'loading') {{
      document.addEventListener('DOMContentLoaded', applyDataSaver, {{ once: true }});
    }} else {{
      applyDataSaver();
    }}
  }}
}})();"#,
        filter_ver = FILTER_LIST_VERSION,
        ads_enabled = settings.ad_blocker_enabled,
        trackers_enabled = settings.tracker_protection_enabled,
        block_3p = settings.block_third_party_cookies,
        data_saver = settings.data_saver_enabled,
        exempt_json = exempt_json,
        ad_json = ad_json,
        tracker_json = tracker_json,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_url(host: &str, path: &str) -> String {
        format!("{}://{}{}", "https", host, path)
    }

    #[test]
    fn blocks_known_ads_and_trackers_unless_site_is_exempt() {
        let mut settings = PrivacySettings::default();
        assert!(should_block_request(
            &mk_url("pagead2.googlesyndication.com", "/pagead/js/adsbygoogle.js"),
            Some("kompas.com"),
            &settings
        ));
        assert!(should_block_request(
            &mk_url("www.google-analytics.com", "/g/collect"),
            Some("kompas.com"),
            &settings
        ));

        settings.disabled_hosts.push("kompas.com".to_string());
        assert!(!should_block_request(
            &mk_url("pagead2.googlesyndication.com", "/pagead/js/adsbygoogle.js"),
            Some("kompas.com"),
            &settings
        ));
    }

    #[test]
    fn webkit_content_rule_list_is_valid_json_with_cookies_and_exceptions() {
        let mut settings = PrivacySettings::default();
        settings.https_only = true;
        settings.disabled_hosts.push("example.com".to_string());

        let json_str = build_webkit_content_rule_list_json(&settings);
        let rules: Vec<serde_json::Value> = serde_json::from_str(&json_str).unwrap();
        assert!(rules.len() >= AD_DOMAINS.len() + TRACKER_DOMAINS.len() + 3);
        assert!(rules.iter().any(|r| r["action"]["type"] == "block-cookies"));
        assert!(rules.iter().any(|r| r["action"]["type"] == "make-https"));
        assert!(rules
            .iter()
            .any(|r| r["action"]["type"] == "ignore-previous-rules"));
        assert!(!json_str.contains('|'));
        assert!(!json_str.contains("(?"));
    }

    #[test]
    fn shield_script_does_not_use_aggressive_youtube_polling() {
        let script = build_shield_init_script(&PrivacySettings::default());
        assert!(!script.contains("setInterval"));
        assert!(!script.contains("handleYouTubeAd"));
    }
}
