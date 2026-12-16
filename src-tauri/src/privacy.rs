pub const AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googleads.g.doubleclick.net",
    "ad.doubleclick.net",
    "static.doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "adservice.google.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "ads.youtube.com",
    "s0.2mdn.net",
    "imasdk.googleapis.com",
    "fundingchoicesmessages.google.com",
    "adnxs.com",
    "adsrvr.org",
    "amazon-adsystem.com",
    "criteo.com",
    "criteo.net",
    "taboola.com",
    "outbrain.com",
    "pubmatic.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "moatads.com",
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "revcontent.com",
    "mgid.com",
    "media.net",
    "zedo.com",
    "bidswitch.net",
    "sharethrough.com",
    "yieldmo.com",
    "adform.net",
    "smartadserver.com",
    "33across.com",
    "triplelift.com",
    "indexww.com",
    "gumgum.com",
];

pub const TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "googletagservices.com",
    "analytics.google.com",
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
    "clarity.ms",
    "scorecardresearch.com",
    "quantserve.com",
    "newrelic.com",
    "nr-data.net",
    "sentry.io",
    "bugsnag.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "optimizely.com",
    "crazyegg.com",
    "mouseflow.com",
    "chartbeat.com",
    "omtrdc.net",
    "demdex.net",
    "krxd.net",
    "bluekai.com",
    "exelator.com",
    "heapanalytics.com",
    "kissmetrics.com",
    "pendo.io",
    "intercom.io",
];

fn host_matches_list(host: &str, list: &[&str]) -> bool {
    let lower = host.to_ascii_lowercase();
    list.iter().any(|domain| {
        lower == *domain
            || lower
                .strip_suffix(domain)
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

pub fn normalize_host(host: &str) -> String {
    host.trim()
        .to_ascii_lowercase()
        .trim_start_matches("www.")
        .to_string()
}

pub fn is_host_disabled(host: &str, disabled_hosts: &[String]) -> bool {
    let norm = normalize_host(host);
    if norm.is_empty() {
        return false;
    }
    disabled_hosts.iter().any(|h| normalize_host(h) == norm)
}

pub fn is_blocked_host(host: &str, block_ads: bool, block_trackers: bool) -> bool {
    if block_ads && host_matches_list(host, AD_DOMAINS) {
        return true;
    }
    if block_trackers && host_matches_list(host, TRACKER_DOMAINS) {
        return true;
    }
    false
}

pub fn build_shield_script(
    block_ads: bool,
    block_trackers: bool,
    block_third_party_cookies: bool,
    disabled_hosts: &[String],
) -> String {
    let ad_json = serde_json::to_string(AD_DOMAINS).unwrap_or_else(|_| "[]".to_string());
    let tracker_json = serde_json::to_string(TRACKER_DOMAINS).unwrap_or_else(|_| "[]".to_string());
    let disabled_norm: Vec<String> = disabled_hosts.iter().map(|h| normalize_host(h)).collect();
    let disabled_json = serde_json::to_string(&disabled_norm).unwrap_or_else(|_| "[]".to_string());

    format!(
        r#"(function() {{
  if (window.__santwebPrivacyInitialized) return;
  window.__santwebPrivacyInitialized = true;

  const AD_DOMAINS = {ad_json};
  const TRACKER_DOMAINS = {tracker_json};

  const cfg = {{
    blockAds: {block_ads},
    blockTrackers: {block_trackers},
    block3pCookies: {block_third_party_cookies},
    disabledHosts: {disabled_json}
  }};

  const HOST = ((window.location && window.location.hostname) || '').toLowerCase();
  const NORM_HOST = HOST.replace(/^www\./, '');
  const IS_YOUTUBE =
    HOST === 'youtube.com' ||
    HOST.endsWith('.youtube.com') ||
    HOST === 'youtu.be';

  function isSiteExempt() {{
    return Array.isArray(cfg.disabledHosts) && cfg.disabledHosts.includes(NORM_HOST);
  }}

  function hostInList(host, list) {{
    for (let i = 0; i < list.length; i++) {{
      const d = list[i];
      if (host === d || host.endsWith('.' + d)) return true;
    }}
    return false;
  }}

  function isBlockedUrl(raw) {{
    if (!raw || isSiteExempt() || (!cfg.blockAds && !cfg.blockTrackers)) return false;
    try {{
      const parsed = new URL(String(raw), window.location.href);
      const host = parsed.hostname.toLowerCase();
      const path = parsed.pathname.toLowerCase();

      if (cfg.blockAds && hostInList(host, AD_DOMAINS)) return true;
      if (cfg.blockTrackers && hostInList(host, TRACKER_DOMAINS)) return true;

      if (cfg.blockAds && (host === 'youtube.com' || host.endsWith('.youtube.com'))) {{
        if (
          path.startsWith('/pagead/') ||
          path.startsWith('/ptracking') ||
          path.startsWith('/api/stats/ads') ||
          path.startsWith('/get_midroll_info')
        ) {{
          return true;
        }}
      }}
    }} catch (_) {{}}
    return false;
  }}

  // 1. Privacy Signals (Global Privacy Control + Do Not Track)
  try {{
    Object.defineProperty(navigator, 'globalPrivacyControl', {{
      configurable: true,
      get: () => cfg.blockTrackers && !isSiteExempt()
    }});
    Object.defineProperty(navigator, 'doNotTrack', {{
      configurable: true,
      get: () => (cfg.blockTrackers && !isSiteExempt() ? '1' : null)
    }});
  }} catch (_) {{}}

  // 2. Network Request Interception (fetch, XHR, sendBeacon, dynamic script/iframe)
  const origFetch = window.fetch;
  if (typeof origFetch === 'function') {{
    window.fetch = function(input, init) {{
      const url = typeof input === 'string' ? input : (input && input.url) || '';
      if (isBlockedUrl(url)) {{
        return Promise.resolve(
          new Response('', {{ status: 204, statusText: 'Blocked by SantWeb Shield' }})
        );
      }}
      return origFetch.apply(this, arguments);
    }};
  }}

  const origXhrOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {{
    this.__santwebBlocked = isBlockedUrl(url);
    return origXhrOpen.apply(this, arguments);
  }};

  const origXhrSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function() {{
    if (this.__santwebBlocked) return;
    return origXhrSend.apply(this, arguments);
  }};

  if (navigator && typeof navigator.sendBeacon === 'function') {{
    const origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function(url, data) {{
      if (isBlockedUrl(url)) return true;
      return origBeacon(url, data);
    }};
  }}

  const origAppendChild = Node.prototype.appendChild;
  Node.prototype.appendChild = function(node) {{
    if (node && node.tagName) {{
      const tag = node.tagName.toUpperCase();
      if ((tag === 'SCRIPT' || tag === 'IFRAME' || tag === 'IMG') && isBlockedUrl(node.src)) {{
        return node;
      }}
    }}
    return origAppendChild.apply(this, arguments);
  }};

  const origInsertBefore = Node.prototype.insertBefore;
  Node.prototype.insertBefore = function(node, ref) {{
    if (node && node.tagName) {{
      const tag = node.tagName.toUpperCase();
      if ((tag === 'SCRIPT' || tag === 'IFRAME' || tag === 'IMG') && isBlockedUrl(node.src)) {{
        return node;
      }}
    }}
    return origInsertBefore.apply(this, arguments);
  }};

  // 3. Cosmetic CSS Ad Filtering (live-toggleable & per-site aware)
  const AD_CSS_ID = '__santweb-adblock-css';
  const AD_SELECTORS = [
    'ins.adsbygoogle',
    '[id^="google_ads_iframe"]',
    '[id^="div-gpt-ad"]',
    '[data-ad-slot]',
    '[data-ad-client]',
    'iframe[src*="doubleclick.net"]',
    'iframe[src*="googlesyndication.com"]',
    '.adsbygoogle',
    '.ad-container',
    '.ad-banner',
    '.sponsored-ad',
    'ytd-ad-slot-renderer',
    'ytd-in-feed-ad-layout-renderer',
    'ytd-banner-promo-renderer',
    'ytd-promoted-sparkles-web-renderer',
    'ytd-promoted-video-renderer',
    'ytd-display-ad-renderer',
    'ytd-companion-slot-renderer',
    'ytd-action-companion-ad-renderer',
    'ytd-video-masthead-ad-v3-renderer',
    'ytd-primetime-promo-renderer',
    'ytd-statement-banner-renderer',
    'ytd-merch-shelf-renderer',
    '#masthead-ad',
    '#player-ads',
    '#rendering-content ytd-ad-slot-renderer',
    '.ytp-ad-overlay-container',
    '.ytp-ad-text-overlay',
    '.ytp-ad-module .ytp-ad-player-overlay',
    '.ytd-mealbar-promo-renderer',
    'ytm-promoted-sparkles-web-renderer',
    'ad-slot-renderer'
  ];

  function syncCosmeticCss() {{
    const existing = document.getElementById(AD_CSS_ID);
    if (!cfg.blockAds || isSiteExempt()) {{
      if (existing) existing.remove();
      return;
    }}
    if (existing) return;
    const target = document.head || document.documentElement;
    if (!target) return;
    const style = document.createElement('style');
    style.id = AD_CSS_ID;
    style.textContent =
      AD_SELECTORS.join(',') +
      ' {{ display: none !important; visibility: hidden !important; height: 0 !important; min-height: 0 !important; }}';
    target.appendChild(style);
  }}

  if (document.readyState === 'loading') {{
    document.addEventListener('DOMContentLoaded', syncCosmeticCss, {{ once: true }});
  }} else {{
    syncCosmeticCss();
  }}

  // 4. WebKit-Safe YouTube In-Player Ad Skipper
  if (IS_YOUTUBE) {{
    let wasMutedBeforeAd = null;
    let savedPlaybackRate = 1;

    const handleYouTubeAd = () => {{
      if (!cfg.blockAds || isSiteExempt()) return;
      const player = document.getElementById('movie_player');
      if (!player) return;
      const video = player.querySelector('video.html5-main-video');
      if (!video) return;

      const isAdPlaying =
        player.classList.contains('ad-showing') ||
        player.classList.contains('ad-interrupting');

      if (isAdPlaying) {{
        if (wasMutedBeforeAd === null) {{
          wasMutedBeforeAd = video.muted;
          savedPlaybackRate = video.playbackRate > 0 && video.playbackRate <= 2 ? video.playbackRate : 1;
        }}
        video.muted = true;
        try {{
          if (
            Number.isFinite(video.duration) &&
            video.duration > 0.5 &&
            video.currentTime < video.duration - 0.25
          ) {{
            video.currentTime = video.duration - 0.1;
          }} else if (video.playbackRate < 2) {{
            video.playbackRate = 2;
          }}
        }} catch (_) {{}}

        const skipBtns = player.querySelectorAll(
          '.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-ad-overlay-close-button, button[id^="skip-button"]'
        );
        skipBtns.forEach((btn) => {{
          try {{ btn.click(); }} catch (_) {{}}
        }});
      }} else if (wasMutedBeforeAd !== null) {{
        video.muted = wasMutedBeforeAd;
        try {{ video.playbackRate = savedPlaybackRate; }} catch (_) {{}}
        wasMutedBeforeAd = null;
      }}
    }};

    const startYouTubeWatcher = () => {{
      syncCosmeticCss();
      handleYouTubeAd();
      setInterval(handleYouTubeAd, 350);
    }};

    if (document.readyState === 'loading') {{
      document.addEventListener('DOMContentLoaded', startYouTubeWatcher, {{ once: true }});
    }} else {{
      startYouTubeWatcher();
    }}
  }}

  // 5. Third-party iframe cookie isolation
  if (window.self !== window.top) {{
    try {{
      const desc =
        Object.getOwnPropertyDescriptor(Document.prototype, 'cookie') ||
        Object.getOwnPropertyDescriptor(HTMLDocument.prototype, 'cookie');
      if (desc && desc.configurable) {{
        Object.defineProperty(document, 'cookie', {{
          configurable: true,
          get() {{
            if (cfg.block3pCookies && !isSiteExempt()) return '';
            return desc.get ? desc.get.call(document) : '';
          }},
          set(v) {{
            if (cfg.block3pCookies && !isSiteExempt()) return;
            if (desc.set) desc.set.call(document, v);
          }}
        }});
      }}
    }} catch (_) {{}}
  }}

  // Live update hook called by SantWeb when user toggles Privacy Shield or per-site override
  window.__santwebUpdatePrivacy = function(next) {{
    if (!next || typeof next !== 'object') return;
    if (typeof next.blockAds === 'boolean') cfg.blockAds = next.blockAds;
    if (typeof next.blockTrackers === 'boolean') cfg.blockTrackers = next.blockTrackers;
    if (typeof next.block3pCookies === 'boolean') cfg.block3pCookies = next.block3pCookies;
    if (Array.isArray(next.disabledHosts)) cfg.disabledHosts = next.disabledHosts;
    syncCosmeticCss();
  }};
}})();"#,
        ad_json = ad_json,
        tracker_json = tracker_json,
        disabled_json = disabled_json,
        block_ads = if block_ads { "true" } else { "false" },
        block_trackers = if block_trackers { "true" } else { "false" },
        block_third_party_cookies = if block_third_party_cookies {
            "true"
        } else {
            "false"
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_known_ad_and_tracker_subdomains() {
        assert!(is_blocked_host("ads.doubleclick.net", true, false));
        assert!(!is_blocked_host("ads.doubleclick.net", false, true));
        assert!(is_blocked_host("www.google-analytics.com", false, true));
        assert!(!is_blocked_host("youtube.com", true, true));
    }

    #[test]
    fn respects_per_site_exemption() {
        let disabled = vec!["www.example.com".to_string()];
        assert!(is_host_disabled("example.com", &disabled));
        assert!(!is_host_disabled("other.com", &disabled));
    }
}
