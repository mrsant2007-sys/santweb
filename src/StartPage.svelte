<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import {
    extractHost,
    type Bookmark,
    type HistoryEntry,
    type PanelKind,
    type ThemeId,
  } from "./lib/types";

  interface QuickShortcut {
    id: string;
    name: string;
    url: string;
    brand?: "youtube" | "google" | "github" | "notion" | "x";
  }

  interface SuggestionItem {
    id: string;
    title: string;
    domain: string;
    url: string;
    brand?: "chatgpt" | "youtube" | "gdrive";
  }

  interface NewsItem {
    title: string;
    url: string;
    source: string;
    published: string;
  }

  const FALLBACK_NEWS: NewsItem[] = [
    {
      title: "Berita Utama Indonesia Hari Ini",
      url: "https://news.google.com/?hl=id&gl=ID&ceid=ID:id",
      source: "Google News",
      published: "Portal",
    },
    {
      title: "Kabar Nasional, Teknologi & Ekonomi Terkini",
      url: "https://www.kompas.com",
      source: "Kompas.com",
      published: "Portal",
    },
    {
      title: "Headline Berita Cepat & Analisis Harian",
      url: "https://www.cnnindonesia.com",
      source: "CNN Indonesia",
      published: "Portal",
    },
  ];

  const DEFAULT_MAC_SHORTCUTS: QuickShortcut[] = [
    { id: "sc-yt", name: "YouTube", url: "https://www.youtube.com", brand: "youtube" },
    { id: "sc-google", name: "Google", url: "https://www.google.com", brand: "google" },
    { id: "sc-gh", name: "GitHub", url: "https://github.com", brand: "github" },
    { id: "sc-notion", name: "Notion", url: "https://www.notion.so", brand: "notion" },
    { id: "sc-x", name: "X", url: "https://x.com", brand: "x" },
  ];

  const DEFAULT_WIN_SHORTCUTS: QuickShortcut[] = [
    { id: "sc-google", name: "Google", url: "https://www.google.com", brand: "google" },
    { id: "sc-yt", name: "YouTube", url: "https://www.youtube.com", brand: "youtube" },
    { id: "sc-gh", name: "GitHub", url: "https://github.com", brand: "github" },
    { id: "sc-notion", name: "Notion", url: "https://www.notion.so", brand: "notion" },
  ];

  const DEFAULT_SUGGESTIONS: SuggestionItem[] = [
    {
      id: "sug-chatgpt",
      title: "ChatGPT",
      domain: "chatgpt.com",
      url: "https://chatgpt.com",
      brand: "chatgpt",
    },
    {
      id: "sug-youtube",
      title: "YouTube",
      domain: "youtube.com",
      url: "https://www.youtube.com",
      brand: "youtube",
    },
    {
      id: "sug-gdrive",
      title: "Google Drive",
      domain: "drive.google.com",
      url: "https://drive.google.com",
      brand: "gdrive",
    },
  ];

  const STORAGE_KEY_MAC = "santweb_shortcuts_mac_v2";
  const STORAGE_KEY_WIN = "santweb_shortcuts_v1";

  let {
    isMac = false,
    isWindows = false,
    theme,
    searchEngineName = "Google",
    history = [],
    bookmarks = [],
    totalBlocked,
    liveTabsCount,
    newsFeedEnabled = false,
    isPrivate = false,
    onNavigate,
    onOpenPalette,
    onToggleTheme,
    onOpenPanel,
    onEnableNewsFeed,
  }: {
    isMac?: boolean;
    isWindows?: boolean;
    theme: ThemeId;
    searchEngineName?: string;
    history?: HistoryEntry[];
    bookmarks?: Bookmark[];
    totalBlocked: number;
    liveTabsCount: number;
    newsFeedEnabled?: boolean;
    isPrivate?: boolean;
    onNavigate: (input: string) => void;
    onOpenPalette: () => void;
    onToggleTheme: () => void;
    onOpenPanel: (panel: PanelKind) => void;
    onEnableNewsFeed?: () => void;
  } = $props();

  function loadShortcuts(win: boolean): QuickShortcut[] {
    const key = win ? STORAGE_KEY_WIN : STORAGE_KEY_MAC;
    try {
      const raw = localStorage.getItem(key);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed) && parsed.length > 0) return parsed;
      }
    } catch {
      // ignore storage errors
    }
    return win ? DEFAULT_WIN_SHORTCUTS : DEFAULT_MAC_SHORTCUTS;
  }

  let query = $state("");
  let shortcuts = $state<QuickShortcut[]>(loadShortcuts(false));
  let shortcutsInitialized = $state(false);
  let addOpen = $state(false);
  let newName = $state("");
  let newUrl = $state("");
  let menuOpen = $state(false);
  let statusPopoverOpen = $state(false);
  let newsItems = $state<NewsItem[]>([]);
  let newsLoading = $state(false);
  let newsLoaded = $state(false);
  let iconStep = $state<Record<string, number>>({});

  function faviconCandidates(rawUrl: string): string[] {
    if (isPrivate) return [];
    try {
      const parsed = new URL(rawUrl);
      if (parsed.protocol !== "http:" && parsed.protocol !== "https:") return [];
      if (parsed.origin && parsed.origin !== "null") {
        return [`${parsed.origin}/favicon.ico`];
      }
    } catch {
      // ignore invalid URL
    }
    return [];
  }

  function advanceIcon(key: string, currentStep: number) {
    iconStep = { ...iconStep, [key]: currentStep + 1 };
  }

  async function loadDailyNews(force = false) {
    if (!newsFeedEnabled || isPrivate) {
      newsItems = [];
      return;
    }
    newsLoading = true;
    try {
      const fetched = await invoke<NewsItem[]>("get_daily_news", { force });
      newsItems = Array.isArray(fetched) && fetched.length > 0 ? fetched.slice(0, 3) : FALLBACK_NEWS;
    } catch {
      if (newsItems.length === 0) newsItems = FALLBACK_NEWS;
    } finally {
      newsLoading = false;
      newsLoaded = true;
    }
  }

  $effect(() => {
    if (!shortcutsInitialized) {
      shortcuts = loadShortcuts(isWindows);
      shortcutsInitialized = true;
    }
  });

  $effect(() => {
    if (isMac && newsFeedEnabled && !isPrivate && !newsLoaded) {
      void loadDailyNews(false);
    } else if (!newsFeedEnabled || isPrivate) {
      newsItems = [];
      newsLoaded = false;
    }
  });

  const isLightLike = $derived(theme === "azure" || theme === "frost" || theme === "glide");

  const suggestions = $derived.by<SuggestionItem[]>(() => {
    const out: SuggestionItem[] = [];
    const seen = new Set<string>();

    const detectBrand = (domain: string): SuggestionItem["brand"] => {
      if (domain.includes("chatgpt.com") || domain.includes("openai.com")) return "chatgpt";
      if (domain.includes("youtube.com") || domain.includes("youtu.be")) return "youtube";
      if (domain.includes("drive.google.com")) return "gdrive";
      return undefined;
    };

    for (const h of history) {
      const dom = extractHost(h.url);
      if (!dom || seen.has(dom)) continue;
      seen.add(dom);
      out.push({
        id: `h-${h.id}`,
        title: h.title || dom,
        domain: dom,
        url: h.url,
        brand: detectBrand(dom),
      });
      if (out.length >= 3) return out;
    }

    for (const b of bookmarks) {
      const dom = extractHost(b.url);
      if (!dom || seen.has(dom)) continue;
      seen.add(dom);
      out.push({
        id: `b-${b.id}`,
        title: b.title || dom,
        domain: dom,
        url: b.url,
        brand: detectBrand(dom),
      });
      if (out.length >= 3) return out;
    }

    for (const def of DEFAULT_SUGGESTIONS) {
      if (!seen.has(def.domain)) {
        seen.add(def.domain);
        out.push(def);
      }
      if (out.length >= 3) break;
    }

    return out;
  });

  function saveShortcuts(next: QuickShortcut[]) {
    shortcuts = next;
    const key = isWindows ? STORAGE_KEY_WIN : STORAGE_KEY_MAC;
    try {
      localStorage.setItem(key, JSON.stringify(next));
    } catch {
      // ignore storage errors
    }
  }

  function submitSearch(e: Event) {
    e.preventDefault();
    const trimmed = query.trim();
    if (!trimmed) return;
    onNavigate(trimmed);
    query = "";
  }

  function submitAddShortcut(e: Event) {
    e.preventDefault();
    const cleanUrl = newUrl.trim();
    if (!cleanUrl) return;
    const normalized = /^https?:\/\//i.test(cleanUrl) ? cleanUrl : `https://${cleanUrl}`;
    const fallbackName = cleanUrl.replace(/^https?:\/\//i, "").replace(/^www\./i, "").split("/")[0];
    const cleanName = (newName.trim() || fallbackName || "Link").slice(0, 18);
    const next: QuickShortcut[] = [
      ...shortcuts.slice(0, 7),
      { id: `sc-${Date.now()}`, name: cleanName, url: normalized },
    ];
    saveShortcuts(next);
    newName = "";
    newUrl = "";
    addOpen = false;
  }

  function removeShortcut(id: string) {
    saveShortcuts(shortcuts.filter((s) => s.id !== id));
  }

  function closePopovers() {
    menuOpen = false;
    statusPopoverOpen = false;
  }
</script>

<svelte:window onclick={closePopovers} />

<section class="start-canvas" class:win={isWindows} class:mac={isMac} aria-label="Halaman Awal SantWeb">
  <!-- Non-Mac/Non-Win (Linux) top-right quick controls -->
  {#if !isWindows && !isMac}
    <div class="top-right-controls" role="toolbar" aria-label="Kontrol Cepat">
      <button
        type="button"
        class="circle-glass"
        onclick={(e) => {
          e.stopPropagation();
          onToggleTheme();
        }}
        title={`Ganti Tema (Aktif: ${theme})`}
        aria-label="Ganti Tema"
      >
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
          <circle cx="12" cy="12" r="4" />
          <path d="M12 2.5v2.2M12 19.3v2.2M4.7 4.7l1.6 1.6M17.7 17.7l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.7 19.3l1.6-1.6M17.7 6.3l1.6-1.6" />
        </svg>
      </button>

      <div class="menu-wrap">
        <button
          type="button"
          class="circle-glass"
          onclick={(e) => {
            e.stopPropagation();
            statusPopoverOpen = false;
            menuOpen = !menuOpen;
          }}
          title="Menu SantWeb"
          aria-label="Menu SantWeb"
        >
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor">
            <circle cx="6" cy="12" r="1.5" />
            <circle cx="12" cy="12" r="1.5" />
            <circle cx="18" cy="12" r="1.5" />
          </svg>
        </button>

        {#if menuOpen}
          <div
            class="glass-popover top-menu"
            role="menu"
            tabindex="-1"
            onclick={(e) => e.stopPropagation()}
            onkeydown={(e) => {
              if (e.key === "Escape") menuOpen = false;
            }}
          >
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("privacy"); }}>
              <span>Privacy Shield</span>
              <small>{totalBlocked} blokir</small>
            </button>
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("ai"); }}>
              <span>SantWeb AI</span>
              <small>✦</small>
            </button>
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("workspaces"); }}>
              <span>Workspaces</span>
            </button>
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("bookmarks"); }}>
              <span>Bookmark</span>
            </button>
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("history"); }}>
              <span>Riwayat</span>
            </button>
            <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("settings"); }}>
              <span>Tema &amp; Pengaturan</span>
            </button>
          </div>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Centered Search Pill + Shortcuts (+ macOS Split Glass Card) -->
  <div class="center-stack" class:mac-stack={isMac}>
    <form class="hero-search" class:mac-hero={isMac} class:light-hero={isMac && isLightLike} onsubmit={submitSearch}>
      <svg
        class="search-ico"
        viewBox="0 0 24 24"
        width="19"
        height="19"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
      >
        <circle cx="11" cy="11" r="7.2" />
        <path d="m20 20-3.8-3.8" />
      </svg>

      <input
        type="text"
        bind:value={query}
        placeholder={isMac ? `Search ${searchEngineName} or type a URL...` : "Search or type a URL..."}
        autocomplete="off"
        spellcheck="false"
      />

      {#if isMac}
        <button
          type="button"
          class="engine-badge-btn"
          onclick={onOpenPalette}
          title="Command Palette (⌘K)"
          aria-label="Command Palette"
        >
          <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
            <path d="M21.35 12.2c0-.64-.06-1.26-.17-1.85H12v3.52h5.26a4.5 4.5 0 0 1-1.95 2.95v2.45h3.15c1.85-1.7 2.89-4.2 2.89-7.07Z" fill="#4285F4" />
            <path d="M12 21.75c2.63 0 4.84-.87 6.46-2.37l-3.15-2.45c-.87.59-1.99.94-3.31.94-2.54 0-4.7-1.72-5.47-4.03H3.28v2.52A9.75 9.75 0 0 0 12 21.75Z" fill="#34A853" />
            <path d="M6.53 13.84a5.85 5.85 0 0 1 0-3.68V7.64H3.28a9.75 9.75 0 0 0 0 8.72l3.25-2.52Z" fill="#FBBC05" />
            <path d="M12 6.13c1.43 0 2.71.49 3.72 1.46l2.79-2.79C16.83 3.24 14.63 2.25 12 2.25A9.75 9.75 0 0 0 3.28 7.64l3.25 2.52C7.3 7.85 9.46 6.13 12 6.13Z" fill="#EA4335" />
          </svg>
        </button>
      {:else if isWindows}
        <button
          type="button"
          class="mic-btn"
          onclick={onOpenPalette}
          title="Command Palette (Ctrl+K)"
          aria-label="Command Palette"
        >
          <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
            <rect x="9" y="3" width="6" height="11" rx="3" />
            <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
          </svg>
        </button>
      {:else}
        <button
          type="button"
          class="cmd-chip"
          onclick={onOpenPalette}
          title="Command Palette (Ctrl+K)"
          aria-label="Buka Command Palette"
        >
          Ctrl+K
        </button>
      {/if}
    </form>

    <div class="shortcut-row" class:with-labels={isWindows || isMac} class:mac-row={isMac} aria-label="Pintasan Cepat">
      {#each shortcuts as sc (sc.id)}
        <div class="tile-col">
          <div class="tile-wrap">
            <button
              type="button"
              class="shortcut-tile"
              class:mac-tile={isMac}
              onclick={() => onNavigate(sc.url)}
              title={sc.name}
              aria-label={sc.name}
            >
              {#if sc.brand === "youtube"}
                <svg viewBox="0 0 28 28" width="28" height="28" aria-hidden="true">
                  <rect x="2" y="5.5" width="24" height="17" rx="5.2" fill="#FF0000" />
                  <path d="M12 10.3 18.2 14 12 17.7Z" fill="#FFFFFF" />
                </svg>
              {:else if sc.brand === "google"}
                <svg viewBox="0 0 28 28" width="26" height="26" aria-hidden="true">
                  <circle cx="14" cy="14" r="12" fill="#FFFFFF" />
                  <path d="M21.2 14.2c0-.5-.05-1-.14-1.5H14v2.9h4.06a3.48 3.48 0 0 1-1.5 2.28v1.88h2.42c1.42-1.3 2.22-3.22 2.22-5.56Z" fill="#4285F4" />
                  <path d="M14 21.5c2.02 0 3.72-.67 4.96-1.82l-2.42-1.88c-.67.45-1.53.72-2.54.72-1.95 0-3.61-1.32-4.2-3.1H7.3v1.94A7.5 7.5 0 0 0 14 21.5Z" fill="#34A853" />
                  <path d="M9.8 15.42a4.5 4.5 0 0 1 0-2.84v-1.94H7.3a7.5 7.5 0 0 0 0 6.72l2.5-1.94Z" fill="#FBBC05" />
                  <path d="M14 9.48c1.1 0 2.09.38 2.86 1.12l2.15-2.15C17.71 7.22 16.02 6.5 14 6.5a7.5 7.5 0 0 0-6.7 4.14l2.5 1.94c.59-1.78 2.25-3.1 4.2-3.1Z" fill="#EA4335" />
                </svg>
              {:else if sc.brand === "github"}
                <svg viewBox="0 0 28 28" width="26" height="26" aria-hidden="true">
                  <circle cx="14" cy="14" r="11.5" fill="#111827" />
                  <path
                    fill="#FFFFFF"
                    fill-rule="evenodd"
                    d="M14 4.2a9.8 9.8 0 0 0-3.1 19.1c.49.09.67-.21.67-.47v-1.66c-2.72.59-3.3-1.31-3.3-1.31-.44-1.13-1.09-1.43-1.09-1.43-.89-.61.07-.6.07-.6.98.07 1.5 1.01 1.5 1.01.88 1.5 2.3 1.07 2.86.82.09-.64.34-1.07.62-1.32-2.17-.25-4.46-1.09-4.46-4.84 0-1.07.38-1.94 1.01-2.63-.1-.25-.44-1.24.1-2.59 0 0 .82-.26 2.7 1a9.4 9.4 0 0 1 4.92 0c1.88-1.26 2.7-1 2.7-1 .54 1.35.2 2.34.1 2.59.63.69 1.01 1.56 1.01 2.63 0 3.76-2.29 4.59-4.47 4.83.35.3.66.9.66 1.82v2.7c0 .26.18.57.68.47A9.8 9.8 0 0 0 14 4.2Z"
                  />
                </svg>
              {:else if sc.brand === "notion"}
                <svg viewBox="0 0 28 28" width="26" height="26" aria-hidden="true">
                  <rect x="4.2" y="4.2" width="19.6" height="19.6" rx="4.2" fill="#FFFFFF" stroke="#18181B" stroke-width="1.8" />
                  <path d="M10.2 19V9.4h2.1l4.4 6.2V9.4h1.9V19h-2l-4.5-6.3V19h-1.9Z" fill="#18181B" />
                </svg>
              {:else if sc.brand === "x"}
                <svg viewBox="0 0 28 28" width="26" height="26" aria-hidden="true">
                  <rect x="3.2" y="3.2" width="21.6" height="21.6" rx="5.5" fill="#0B0D12" />
                  <path d="M15.3 12.9 20.1 7.4h-1.15l-4.16 4.8-3.32-4.8H7.6l5.04 7.34L7.6 20.6h1.15l4.4-5.08 3.52 5.08h3.88l-5.25-7.7Zm-1.57 1.82-.51-.73-4.08-5.83h1.76l3.3 4.72.51.73 4.28 6.12h-1.76l-3.5-5.01Z" fill="#FFFFFF" />
                </svg>
              {:else}
                {@const favs = faviconCandidates(sc.url)}
                {@const step = iconStep[sc.id] ?? 0}
                {#if favs[step]}
                  <img
                    class="shortcut-favicon"
                    src={favs[step]}
                    alt={sc.name}
                    loading="lazy"
                    referrerpolicy="no-referrer"
                    onerror={() => advanceIcon(sc.id, step)}
                  />
                {:else}
                  <span class="custom-glyph">{sc.name.slice(0, 2).toUpperCase()}</span>
                {/if}
              {/if}
            </button>

            {#if !sc.brand}
              <button
                type="button"
                class="tile-del"
                onclick={(e) => {
                  e.stopPropagation();
                  removeShortcut(sc.id);
                }}
                title="Hapus pintasan"
                aria-label={`Hapus ${sc.name}`}
              >
                ×
              </button>
            {/if}
          </div>
          {#if isWindows || isMac}
            <span class="tile-label">{sc.name}</span>
          {/if}
        </div>
      {/each}

      <div class="tile-col">
        <button
          type="button"
          class="shortcut-tile add-tile"
          class:win-add={isWindows || isMac}
          class:mac-tile={isMac}
          onclick={(e) => {
            e.stopPropagation();
            addOpen = !addOpen;
          }}
          title="Tambah pintasan cepat"
          aria-label="Tambah pintasan cepat"
        >
          <svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
        {#if isWindows || isMac}
          <span class="tile-label">Add</span>
        {/if}
      </div>
    </div>

    {#if addOpen}
      <form class="add-form" onsubmit={submitAddShortcut}>
        <input type="text" bind:value={newName} placeholder="Nama (opsional)" maxlength="18" />
        <input type="text" bind:value={newUrl} placeholder="https://contoh.com" required />
        <button type="submit">Tambah</button>
      </form>
    {/if}

    <!-- macOS Split Frosted Glass Dashboard Card -->
    {#if isMac}
      <div class="mac-dash-card" aria-label="Suggestions dan Ringkasan">
        <!-- Left Half: Suggestions -->
        <div class="dash-col dash-suggestions">
          <div class="dash-head">
            <span class="dash-title">
              <svg viewBox="0 0 24 24" width="15" height="15" fill="currentColor" aria-hidden="true">
                <path d="M12 2l1.8 5.2L19 9l-5.2 1.8L12 16l-1.8-5.2L5 9l5.2-1.8L12 2Zm7 12l.9 2.6 2.6.9-2.6.9L19 21l-.9-2.6-2.6-.9 2.6-.9L19 14Z" />
              </svg>
              <span>Suggestions</span>
            </span>
            <button
              type="button"
              class="see-all-btn"
              onclick={() => onOpenPanel("history")}
            >
              See All →
            </button>
          </div>

          <div class="sug-list">
            {#each suggestions as item (item.id)}
              <button
                type="button"
                class="sug-row"
                onclick={() => onNavigate(item.url)}
              >
                <span class="sug-ico">
                  {#if item.brand === "chatgpt"}
                    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
                      <rect x="2" y="2" width="20" height="20" rx="5.5" fill="#FFFFFF" />
                      <path d="M16.5 9.8a3.2 3.2 0 0 0-.28-2.64 3.25 3.25 0 0 0-3.5-1.55 3.25 3.25 0 0 0-5.44 1.15 3.25 3.25 0 0 0-2.17 4.74 3.25 3.25 0 0 0 1.38 4.44 3.25 3.25 0 0 0 3.5 1.55 3.25 3.25 0 0 0 5.44-1.15 3.25 3.25 0 0 0 2.17-4.74 3.2 3.2 0 0 0-1.1-1.8Z" fill="none" stroke="#111827" stroke-width="1.5" stroke-linejoin="round" />
                      <circle cx="12" cy="12" r="2.2" fill="none" stroke="#111827" stroke-width="1.4" />
                    </svg>
                  {:else if item.brand === "youtube"}
                    <svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true">
                      <rect x="2" y="5" width="20" height="14" rx="4.2" fill="#FF0000" />
                      <path d="M10.2 9.1 15.6 12l-5.4 2.9Z" fill="#FFFFFF" />
                    </svg>
                  {:else if item.brand === "gdrive"}
                    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true">
                      <rect x="2" y="2" width="20" height="20" rx="5.5" fill="#FFFFFF" />
                      <path d="M9.6 6.2h4.8l4.3 7.4h-4.8Z" fill="#FBBC05" />
                      <path d="M5.3 13.6 9.6 6.2l2.4 4.2-4.3 7.4Z" fill="#34A853" />
                      <path d="M7.7 17.8h8.6l2.4-4.2h-8.6Z" fill="#4285F4" />
                    </svg>
                  {:else}
                    {@const favs = faviconCandidates(item.url)}
                    {@const step = iconStep[item.id] ?? 0}
                    {#if favs[step]}
                      <img
                        class="sug-favicon"
                        src={favs[step]}
                        alt={item.title}
                        loading="lazy"
                        referrerpolicy="no-referrer"
                        onerror={() => advanceIcon(item.id, step)}
                      />
                    {:else}
                      <span class="sug-fallback">{item.title.slice(0, 1).toUpperCase()}</span>
                    {/if}
                  {/if}
                </span>
                <span class="sug-meta">
                  <strong>{item.title}</strong>
                  <small>{item.domain}</small>
                </span>
              </button>
            {/each}
          </div>
        </div>

        <!-- Right Half: Berita Harian + Status Strip -->
        <div class="dash-col dash-greeting">
          <div class="news-section">
            <div class="dash-head">
              <span class="dash-title">
                <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                  <path d="M4 6a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6Z" />
                  <path d="M18 8h2a1 1 0 0 1 1 1v9a2 2 0 0 1-2 2h-1" />
                  <path d="M8 8h6M8 12h6M8 16h4" />
                </svg>
                <span>Berita Harian</span>
              </span>
              <div class="news-actions">
                <button
                  type="button"
                  class="news-refresh"
                  class:spinning={newsLoading}
                  onclick={() => loadDailyNews(true)}
                  title="Muat ulang berita"
                  aria-label="Muat ulang berita"
                >
                  <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M20 12a8 8 0 1 1-2.34-5.66" />
                    <path d="M20 4v5h-5" />
                  </svg>
                </button>
                <button
                  type="button"
                  class="see-all-btn"
                  onclick={() => onNavigate("https://news.google.com/?hl=id&gl=ID&ceid=ID:id")}
                >
                  Semua →
                </button>
              </div>
            </div>

            <div class="news-list">
              {#if isPrivate}
                <div class="news-optin">
                  <small>Feed berita dinonaktifkan otomatis di Tab Privat demi privasi Anda.</small>
                </div>
              {:else if !newsFeedEnabled}
                <div class="news-optin">
                  <small>Berita Harian (sumber: Google News RSS Indonesia) bersifat opt-in agar SantWeb tidak melakukan koneksi eksternal saat startup.</small>
                  {#if onEnableNewsFeed}
                    <button type="button" class="optin-btn" onclick={onEnableNewsFeed}>
                      Aktifkan Berita Harian
                    </button>
                  {/if}
                </div>
              {:else if newsLoading && newsItems.length === 0}
                {#each [0, 1, 2] as idx (idx)}
                  <div class="news-skeleton">
                    <span class="sk-line"></span>
                    <span class="sk-line short"></span>
                  </div>
                {/each}
              {:else}
                {#each newsItems.slice(0, 3) as item (item.url)}
                  <button
                    type="button"
                    class="news-row"
                    onclick={() => onNavigate(item.url)}
                    title={item.title}
                  >
                    <strong class="news-headline">{item.title}</strong>
                    <small class="news-meta">{item.source} · {item.published}</small>
                  </button>
                {/each}
              {/if}
            </div>
          </div>

          <div class="greet-divider"></div>

          <button
            type="button"
            class="status-strip"
            onclick={() => onOpenPanel("privacy")}
            title="Buka Privacy Shield & Audit Koneksi"
          >
            <span class="status-left">
              <strong>Shield</strong>
              <span class="status-dot">•</span>
              <span class="status-loc">{totalBlocked} diblokir · {liveTabsCount} tab aktif</span>
            </span>
            <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
              <path d="m9 6 6 6-6 6" />
            </svg>
          </button>
        </div>
      </div>
    {/if}
  </div>

  <!-- Bottom-left control: macOS Sliders Circle (with quick menu + Shield stats) vs Windows/Linux Brand Footer -->
  {#if isMac}
    <div class="bottom-left-wrap">
      {#if menuOpen}
        <div
          class="glass-popover bottom-left-menu"
          role="menu"
          tabindex="-1"
          onclick={(e) => e.stopPropagation()}
          onkeydown={(e) => {
            if (e.key === "Escape") menuOpen = false;
          }}
        >
          <div class="ram-head">
            <strong>SantWeb Shield</strong>
            <span class="ram-badge">{liveTabsCount} Tab Aktif</span>
          </div>
          <div class="ram-row">
            <span>Iklan &amp; pelacak diblokir</span>
            <strong>{totalBlocked}</strong>
          </div>
          <div class="menu-sep"></div>
          <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("privacy"); }}>
            <span>Privacy Shield</span>
            <small>🛡</small>
          </button>
          <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("ai"); }}>
            <span>SantWeb AI</span>
            <small>✦</small>
          </button>
          <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("workspaces"); }}>
            <span>Workspaces</span>
          </button>
          <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("bookmarks"); }}>
            <span>Bookmark</span>
          </button>
          <button type="button" role="menuitem" onclick={() => { menuOpen = false; onOpenPanel("history"); }}>
            <span>Riwayat</span>
          </button>
        </div>
      {/if}

      <button
        type="button"
        class="circle-glass mac-bottom-circle"
        onclick={(e) => {
          e.stopPropagation();
          statusPopoverOpen = false;
          menuOpen = !menuOpen;
        }}
        title="Kontrol Cepat & Privacy Shield"
        aria-label="Kontrol Cepat SantWeb"
      >
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
          <path d="M4 7h10M18 7h2M4 12h4M12 12h8M4 17h12M20 17h0" />
          <circle cx="16" cy="7" r="2" />
          <circle cx="10" cy="12" r="2" />
          <circle cx="18" cy="17" r="2" />
        </svg>
      </button>
    </div>
  {:else}
    <div class="brand-footer" class:win-pill={isWindows} aria-hidden="true">
      <svg viewBox="0 0 24 24" width="17" height="17" fill="none">
        <circle cx="12" cy="12" r="5.5" fill="currentColor" fill-opacity="0.92" />
        <ellipse cx="12" cy="12" rx="10" ry="3.4" transform="rotate(-24 12 12)" stroke="currentColor" stroke-width="1.6" />
      </svg>
      <span>Tenang. Hemat Kuota. Transparan.</span>
    </div>
  {/if}

  <!-- Bottom-right control: macOS Customize Pill vs Windows Light/Dark Pill vs Linux Status Circle -->
  <div class="bottom-right-wrap">
    {#if statusPopoverOpen && !isMac}
      <div
        class="glass-popover ram-popover"
        role="dialog"
        aria-label="Status Privacy Shield & Tema"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
          if (e.key === "Escape") statusPopoverOpen = false;
        }}
      >
        <div class="ram-head">
          <strong>SantWeb Shield</strong>
          <span class="ram-badge">Aktif</span>
        </div>
        <div class="ram-row">
          <span>Tab web aktif</span>
          <strong>{liveTabsCount}</strong>
        </div>
        <div class="ram-row">
          <span>Iklan &amp; pelacak diblokir</span>
          <strong>{totalBlocked}</strong>
        </div>
        {#if isWindows}
          <button
            type="button"
            class="ram-btn"
            onclick={() => {
              onToggleTheme();
              statusPopoverOpen = false;
            }}
          >
            Ganti Tema ({theme})
          </button>
        {/if}
      </div>
    {/if}

    {#if isMac}
      <button
        type="button"
        class="mac-customize-pill"
        onclick={(e) => {
          e.stopPropagation();
          menuOpen = false;
          onOpenPanel("settings");
        }}
        title="Sesuaikan Tema, Mesin Pencari & Pengaturan"
        aria-label="Customize SantWeb"
      >
        <svg viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 20h9" />
          <path d="M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z" />
        </svg>
        <span>Customize</span>
      </button>
    {:else if isWindows}
      <button
        type="button"
        class="win-mode-pill"
        onclick={(e) => {
          e.stopPropagation();
          menuOpen = false;
          statusPopoverOpen = !statusPopoverOpen;
        }}
        title="Ganti Mode & Status Privacy Shield"
        aria-label="Mode Tema dan Status Shield"
      >
        <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
          <circle cx="12" cy="12" r="4" />
          <path d="M12 2.5v2.2M12 19.3v2.2M4.7 4.7l1.6 1.6M17.7 17.7l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.7 19.3l1.6-1.6M17.7 6.3l1.6-1.6" />
        </svg>
        <span>{isLightLike ? "Light Mode" : "Dark Mode"}</span>
        <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d={statusPopoverOpen ? "m18 15-6-6-6 6" : "m6 9 6 6 6-6"} />
        </svg>
      </button>
    {:else}
      <button
        type="button"
        class="circle-glass"
        onclick={(e) => {
          e.stopPropagation();
          menuOpen = false;
          statusPopoverOpen = !statusPopoverOpen;
        }}
        title="Status Privacy Shield & Tab"
        aria-label="Status Privacy Shield"
      >
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d={statusPopoverOpen ? "m6 9 6 6 6-6" : "m18 15-6-6-6 6"} />
        </svg>
      </button>
    {/if}
  </div>
</section>

<style>
  .start-canvas {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    padding: 24px;
  }

  .top-right-controls {
    position: absolute;
    top: 16px;
    right: 18px;
    display: flex;
    align-items: center;
    gap: 10px;
    z-index: 10;
  }

  .menu-wrap,
  .bottom-right-wrap,
  .bottom-left-wrap {
    position: relative;
  }

  .bottom-left-wrap {
    position: absolute;
    left: 20px;
    bottom: 18px;
    z-index: 10;
  }

  .circle-glass {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    box-shadow: var(--shadow-sm);
    transition: background 0.14s ease, transform 0.14s ease;
  }

  .mac-bottom-circle {
    width: 38px;
    height: 38px;
    background: rgba(15, 32, 82, 0.34);
    border-color: rgba(255, 255, 255, 0.28);
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
  }

  .circle-glass:hover {
    background: var(--surface-hover);
    transform: translateY(-1px);
  }

  .center-stack {
    width: min(630px, 90vw);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 28px;
    margin-top: -22px;
  }

  .center-stack.mac-stack {
    width: min(620px, 88vw);
    gap: 24px;
    margin-top: 22px;
  }

  .hero-search {
    width: 100%;
    height: 54px;
    padding: 0 12px 0 20px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    box-shadow: var(--shadow-lg), inset 0 1px 0 var(--glass-highlight);
    backdrop-filter: blur(10px);
    -webkit-backdrop-filter: blur(10px);
    display: flex;
    align-items: center;
    gap: 13px;
    transition: border-color 0.16s ease, background 0.16s ease;
  }

  .hero-search.mac-hero {
    max-width: 580px;
    height: 50px;
    padding: 0 14px 0 18px;
  }

  .hero-search.mac-hero.light-hero {
    background: rgba(235, 246, 255, 0.72);
    border-color: rgba(255, 255, 255, 0.72);
    color: #0f172a;
    box-shadow: 0 12px 34px rgba(5, 18, 64, 0.24), inset 0 1px 0 rgba(255, 255, 255, 0.85);
  }

  .hero-search.mac-hero.light-hero .search-ico {
    color: #334155;
  }

  .hero-search.mac-hero.light-hero input {
    color: #0f172a;
    font-size: 15px;
    font-weight: 450;
  }

  .hero-search.mac-hero.light-hero input::placeholder {
    color: rgba(15, 23, 42, 0.72);
  }

  .hero-search:focus-within {
    background: var(--surface-strong);
    border-color: var(--accent);
  }

  .hero-search.mac-hero.light-hero:focus-within {
    background: rgba(244, 250, 255, 0.88);
    border-color: #ffffff;
  }

  .search-ico {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .hero-search input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 15.5px;
    color: var(--text);
  }

  .hero-search input::placeholder {
    color: var(--text-muted);
    opacity: 0.9;
  }

  .engine-badge-btn {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: none;
    background: transparent;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    transition: transform 0.14s ease, background 0.14s ease;
  }

  .engine-badge-btn:hover {
    background: rgba(15, 23, 42, 0.08);
    transform: scale(1.06);
  }

  .cmd-chip {
    height: 30px;
    padding: 0 11px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface-muted);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.03em;
    flex-shrink: 0;
    transition: background 0.14s ease;
  }

  .cmd-chip:hover {
    background: var(--surface-hover);
  }

  .mic-btn {
    width: 36px;
    height: 36px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.9;
    flex-shrink: 0;
  }

  .mic-btn:hover {
    background: var(--surface-hover);
    opacity: 1;
  }

  .shortcut-row {
    display: flex;
    align-items: flex-start;
    justify-content: center;
    flex-wrap: wrap;
    gap: 20px;
  }

  .shortcut-row.mac-row {
    gap: 24px;
  }

  .tile-col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .tile-wrap {
    position: relative;
  }

  .shortcut-tile {
    width: 52px;
    height: 52px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--glass-highlight);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: transform 0.14s ease, background 0.14s ease;
  }

  .shortcut-tile.mac-tile {
    width: 56px;
    height: 56px;
    border-radius: 16px;
    background: rgba(255, 255, 255, 0.22);
    border-color: rgba(255, 255, 255, 0.34);
    backdrop-filter: blur(14px);
    -webkit-backdrop-filter: blur(14px);
    box-shadow: 0 8px 22px rgba(6, 20, 72, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.45);
  }

  .shortcut-tile:hover {
    transform: translateY(-2px);
    background: var(--surface-hover);
  }

  .add-tile {
    border-radius: 50%;
  }

  .add-tile.win-add {
    border-radius: 16px;
  }

  .tile-label {
    font-size: 11.5px;
    font-weight: 500;
    color: var(--text);
    text-shadow: 0 1px 5px rgba(0, 14, 52, 0.45);
  }

  .shortcut-favicon {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    object-fit: contain;
    display: block;
  }

  .sug-favicon {
    width: 20px;
    height: 20px;
    border-radius: 5px;
    object-fit: contain;
    display: block;
  }

  .custom-glyph {
    font-size: 14px;
    font-weight: 700;
    letter-spacing: 0.02em;
  }

  .tile-del {
    position: absolute;
    top: -5px;
    right: -5px;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: var(--sidebar-bg);
    color: var(--text);
    font-size: 12px;
    line-height: 1;
    display: none;
    align-items: center;
    justify-content: center;
  }

  .tile-wrap:hover .tile-del {
    display: inline-flex;
  }

  .add-form {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 14px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    max-width: 100%;
  }

  .add-form input {
    width: 160px;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    outline: none;
  }

  .add-form button {
    padding: 7px 13px;
    border-radius: 9px;
    border: none;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 12.5px;
    font-weight: 700;
  }

  /* macOS Split Glass Dashboard Card */
  .mac-dash-card {
    width: 100%;
    margin-top: 8px;
    border-radius: 20px;
    border: 1px solid rgba(255, 255, 255, 0.30);
    background: rgba(255, 255, 255, 0.16);
    box-shadow: 0 16px 42px rgba(5, 18, 68, 0.28), inset 0 1px 0 rgba(255, 255, 255, 0.38);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    display: grid;
    grid-template-columns: 1fr 1fr;
    overflow: hidden;
  }

  .dash-col {
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
  }

  .dash-suggestions {
    border-right: 1px solid rgba(255, 255, 255, 0.16);
    gap: 10px;
  }

  .dash-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .dash-title {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
  }

  .see-all-btn {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 500;
    padding: 2px 4px;
    border-radius: 6px;
    transition: color 0.14s ease, background 0.14s ease;
  }

  .see-all-btn:hover {
    color: var(--text);
    background: rgba(255, 255, 255, 0.12);
  }

  .sug-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .sug-row {
    width: 100%;
    padding: 6px 8px;
    border: none;
    border-radius: 11px;
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition: background 0.14s ease;
  }

  .sug-row:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .sug-ico {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .sug-fallback {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    background: rgba(255, 255, 255, 0.24);
    color: var(--text);
    font-size: 12px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .sug-meta {
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .sug-meta strong {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sug-meta small {
    font-size: 11px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dash-greeting {
    justify-content: space-between;
    gap: 10px;
    min-width: 0;
  }

  .news-section {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
  }

  .news-actions {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .news-refresh {
    width: 22px;
    height: 22px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.14s ease, color 0.14s ease;
  }

  .news-refresh:hover {
    background: rgba(255, 255, 255, 0.14);
    color: var(--text);
  }

  .news-refresh.spinning svg {
    animation: spin-news 0.75s linear infinite;
  }

  @keyframes spin-news {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  .news-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
    min-width: 0;
  }

  .news-row {
    width: 100%;
    padding: 5px 7px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    display: flex;
    flex-direction: column;
    gap: 2px;
    text-align: left;
    min-width: 0;
    transition: background 0.14s ease;
  }

  .news-row:hover {
    background: rgba(255, 255, 255, 0.14);
  }

  .news-headline {
    font-size: 11.8px;
    font-weight: 600;
    line-height: 1.32;
    color: var(--text);
    display: -webkit-box;
    -webkit-line-clamp: 1;
    line-clamp: 1;
    -webkit-box-orient: vertical;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .news-meta {
    font-size: 10.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .news-skeleton {
    padding: 6px 7px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .sk-line {
    height: 9px;
    width: 92%;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.22);
  }

  .sk-line.short {
    height: 7px;
    width: 48%;
    opacity: 0.7;
  }

  .greet-divider {
    height: 1px;
    background: rgba(255, 255, 255, 0.16);
  }

  .status-strip {
    width: 100%;
    padding: 4px 6px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    justify-content: space-between;
    transition: background 0.14s ease;
  }

  .status-strip:hover {
    background: rgba(255, 255, 255, 0.12);
  }

  .status-left {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
  }

  .status-dot {
    opacity: 0.65;
  }

  .status-loc {
    color: var(--text-muted);
    font-weight: 500;
  }

  .brand-footer {
    position: absolute;
    left: 20px;
    bottom: 18px;
    display: inline-flex;
    align-items: center;
    gap: 9px;
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-muted);
    letter-spacing: 0.01em;
    pointer-events: none;
  }

  .brand-footer.win-pill {
    padding: 7px 13px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface-muted);
    color: var(--text);
    box-shadow: var(--shadow-sm);
  }

  .bottom-right-wrap {
    position: absolute;
    right: 20px;
    bottom: 18px;
    z-index: 10;
  }

  .mac-customize-pill {
    height: 38px;
    padding: 0 16px;
    border-radius: 999px;
    border: 1px solid rgba(255, 255, 255, 0.34);
    background: rgba(255, 255, 255, 0.20);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    box-shadow: 0 8px 22px rgba(5, 18, 66, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.4);
    backdrop-filter: blur(16px);
    -webkit-backdrop-filter: blur(16px);
    transition: background 0.14s ease, transform 0.14s ease;
  }

  .mac-customize-pill:hover {
    background: rgba(255, 255, 255, 0.30);
    transform: translateY(-1px);
  }

  .win-mode-pill {
    height: 34px;
    padding: 0 13px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    box-shadow: var(--shadow-sm);
    transition: background 0.14s ease;
  }

  .win-mode-pill:hover {
    background: var(--surface-hover);
  }

  .glass-popover {
    position: absolute;
    min-width: 225px;
    padding: 8px;
    border-radius: 14px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    gap: 3px;
    z-index: 30;
  }

  .top-menu {
    top: 42px;
    right: 0;
  }

  .bottom-left-menu {
    bottom: 46px;
    left: 0;
    min-width: 240px;
    padding: 10px;
    gap: 6px;
  }

  .menu-sep {
    height: 1px;
    background: var(--border);
    margin: 2px 0;
  }

  .top-menu button,
  .bottom-left-menu button[role="menuitem"] {
    width: 100%;
    padding: 8px 10px;
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    text-align: left;
  }

  .top-menu button:hover,
  .bottom-left-menu button[role="menuitem"]:hover {
    background: var(--surface);
  }

  .top-menu small,
  .bottom-left-menu small {
    font-size: 11px;
    color: var(--accent);
    font-weight: 600;
  }

  .ram-popover {
    bottom: 44px;
    right: 0;
    min-width: 235px;
    padding: 12px;
    gap: 8px;
  }

  .ram-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12.5px;
  }

  .ram-badge {
    font-size: 10.5px;
    font-weight: 700;
    padding: 2px 7px;
    border-radius: 999px;
    background: var(--ok-soft);
    color: var(--ok);
  }

  .ram-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 12px;
    color: var(--text-muted);
  }

  .ram-row strong {
    color: var(--text);
  }

  .ram-btn {
    margin-top: 4px;
    width: 100%;
    padding: 7px 10px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
  }

  .ram-btn:hover {
    background: var(--surface-hover);
  }

  .news-optin {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 4px;
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-muted);
  }

  .optin-btn {
    align-self: flex-start;
    padding: 5px 10px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.34);
    background: rgba(255, 255, 255, 0.2);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .optin-btn:hover {
    background: rgba(255, 255, 255, 0.32);
  }
</style>
