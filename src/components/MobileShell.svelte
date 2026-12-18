<script lang="ts">
  import {
    SEARCH_ENGINES,
    START_PAGE_URL,
    extractHost,
    type BrowserSnapshot,
    type PanelKind,
    type TabMeta,
    type ThemeId,
  } from "../lib/types";

  interface MobileShortcut {
    id: string;
    name: string;
    url: string;
    brand?: "google" | "youtube" | "github";
  }

  const DEFAULT_MOBILE_SHORTCUTS: MobileShortcut[] = [
    { id: "msc-google", name: "Google", url: "https://www.google.com", brand: "google" },
    { id: "msc-yt", name: "YouTube", url: "https://www.youtube.com", brand: "youtube" },
    { id: "msc-gh", name: "GitHub", url: "https://github.com", brand: "github" },
  ];

  const STORAGE_KEY = "santweb_mobile_shortcuts_v1";

  function loadShortcuts(): MobileShortcut[] {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (!raw) return DEFAULT_MOBILE_SHORTCUTS;
      const parsed = JSON.parse(raw);
      if (Array.isArray(parsed) && parsed.length > 0) return parsed;
    } catch {
      // ignore storage errors
    }
    return DEFAULT_MOBILE_SHORTCUTS;
  }

  let {
    platform,
    snapshot,
    tabs,
    activeTab,
    isStartPage,
    isBookmarked = false,
    onNavigate,
    onCreateTab,
    onSwitchTab,
    onCloseTab,
    onGoHome,
    onBack,
    onForward,
    onReload,
    onToggleBookmark,
    onOpenPanel,
    onSetTheme,
    onOverlayChange,
  }: {
    platform: string;
    snapshot: BrowserSnapshot;
    tabs: TabMeta[];
    activeTab: TabMeta | undefined;
    isStartPage: boolean;
    isBookmarked?: boolean;
    onNavigate: (input: string) => void;
    onCreateTab: (isPrivate?: boolean) => void;
    onSwitchTab: (id: string) => void;
    onCloseTab: (id: string) => void;
    onGoHome: () => void;
    onBack: () => void;
    onForward: () => void;
    onReload?: () => void;
    onToggleBookmark?: () => void;
    onOpenPanel: (panel: PanelKind) => void;
    onSetTheme: (theme: ThemeId) => void;
    onOverlayChange?: (open: boolean) => void;
  } = $props();

  let query = $state("");
  let shortcuts = $state<MobileShortcut[]>(loadShortcuts());
  let addOpen = $state(false);
  let newName = $state("");
  let newUrl = $state("");
  let sheet = $state<"none" | "tabs" | "menu">("none");
  let urlEditorOpen = $state(false);
  let urlInputEl = $state<HTMLInputElement | null>(null);

  const isIosStyle = $derived(platform === "ios" || platform === "macos");
  const isNativeIos = $derived(platform === "ios");
  const isDarkMode = $derived(
    snapshot.theme === "monolith" || snapshot.theme === "arcane" || snapshot.theme === "prism",
  );
  const engineName = $derived(
    SEARCH_ENGINES.find((e) => e.id === snapshot.search_engine)?.name ?? "DuckDuckGo",
  );

  // Hide native iOS WKWebView whenever any sheet or inline URL editor is open
  $effect(() => {
    onOverlayChange?.(sheet !== "none" || urlEditorOpen);
  });

  function saveShortcuts(next: MobileShortcut[]) {
    shortcuts = next;
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    } catch {
      // ignore
    }
  }

  function submitSearch(e: Event) {
    e.preventDefault();
    const trimmed = query.trim();
    if (!trimmed) return;
    urlEditorOpen = false;
    urlInputEl?.blur();
    onNavigate(trimmed);
    query = "";
  }

  function openUrlEditor() {
    query = activeTab && activeTab.url !== START_PAGE_URL ? activeTab.url : "";
    sheet = "none";
    urlEditorOpen = true;
    setTimeout(() => {
      urlInputEl?.focus();
      urlInputEl?.select();
    }, 20);
  }

  function submitAddShortcut(e: Event) {
    e.preventDefault();
    const cleanUrl = newUrl.trim();
    if (!cleanUrl) return;
    const normalized = /^https?:\/\//i.test(cleanUrl) ? cleanUrl : `https://${cleanUrl}`;
    const host = cleanUrl.replace(/^https?:\/\//i, "").replace(/^www\./i, "").split("/")[0];
    const cleanName = (newName.trim() || host || "Link").slice(0, 16);
    saveShortcuts([...shortcuts.slice(0, 5), { id: `msc-${Date.now()}`, name: cleanName, url: normalized }]);
    newName = "";
    newUrl = "";
    addOpen = false;
  }

  function toggleDarkMode() {
    onSetTheme(isDarkMode ? "azure" : "monolith");
  }

  function openMenuAction(panel: PanelKind) {
    sheet = "none";
    urlEditorOpen = false;
    onOpenPanel(panel);
  }
</script>

<div class="mobile-shell" class:ios={isIosStyle}>
  <!-- Top Mobile Bar -->
  <header class="m-top">
    <div class="m-top-left">
      <button
        type="button"
        class="tab-count-pill"
        onclick={() => {
          urlEditorOpen = false;
          sheet = sheet === "tabs" ? "none" : "tabs";
        }}
        aria-label="Daftar Tab"
      >
        {tabs.length}
      </button>
      <button
        type="button"
        class="m-icon-btn"
        onclick={() => {
          sheet = "none";
          urlEditorOpen = false;
          onCreateTab(false);
        }}
        aria-label="Tab Baru"
      >
        +
      </button>
    </div>

    {#if !isStartPage && activeTab}
      <div class="m-url-bar">
        <button
          type="button"
          class="m-url-chip"
          class:private={activeTab.is_private}
          onclick={openUrlEditor}
        >
          <span class="m-lock">{activeTab.is_secure ? "🔒" : "⚠"}</span>
          <span class="truncate">{extractHost(activeTab.url) || activeTab.title}</span>
        </button>
        {#if onReload}
          <button type="button" class="m-icon-btn m-reload-btn" onclick={onReload} aria-label="Muat Ulang">
            ↻
          </button>
        {/if}
      </div>
    {/if}

    <button
      type="button"
      class="m-icon-btn"
      onclick={() => {
        urlEditorOpen = false;
        sheet = sheet === "menu" ? "none" : "menu";
      }}
      aria-label="Menu"
    >
      {#if isIosStyle}
        •••
      {:else}
        ⋮
      {/if}
    </button>
  </header>

  <!-- Main Content -->
  <main class="m-content">
    {#if isStartPage}
      <div class="m-start">
        <div class="m-brand">
          <span class="m-brand-title">SantWeb</span>
          <span class="m-brand-sub">{engineName} · Shield Aktif</span>
        </div>

        <form class="m-search-pill" onsubmit={submitSearch}>
          <svg
            class="m-search-ico"
            viewBox="0 0 24 24"
            width="18"
            height="18"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
          >
            <circle cx="11" cy="11" r="7.2" />
            <path d="m20 20-3.8-3.8" />
          </svg>

          <input
            type="search"
            inputmode="search"
            enterkeyhint="go"
            bind:value={query}
            placeholder="Cari atau ketik alamat web..."
            autocomplete="off"
            autocapitalize="none"
            autocorrect="off"
            spellcheck="false"
          />

          {#if query.length > 0}
            <button
              type="button"
              class="m-clear-btn"
              onclick={() => (query = "")}
              aria-label="Hapus teks"
            >
              ×
            </button>
          {/if}

          <button type="submit" class="m-go-btn" aria-label="Buka">
            →
          </button>
        </form>

        <div class="m-shortcuts" aria-label="Pintasan Cepat">
          {#each shortcuts as sc (sc.id)}
            <button
              type="button"
              class="m-tile"
              onclick={() => onNavigate(sc.url)}
              aria-label={sc.name}
            >
              {#if sc.brand === "google"}
                <svg viewBox="0 0 28 28" width="24" height="24" aria-hidden="true">
                  <circle cx="14" cy="14" r="12" fill="#FFFFFF" />
                  <path d="M21.2 14.2c0-.5-.05-1-.14-1.5H14v2.9h4.06a3.48 3.48 0 0 1-1.5 2.28v1.88h2.42c1.42-1.3 2.22-3.22 2.22-5.56Z" fill="#4285F4" />
                  <path d="M14 21.5c2.02 0 3.72-.67 4.96-1.82l-2.42-1.88c-.67.45-1.53.72-2.54.72-1.95 0-3.61-1.32-4.2-3.1H7.3v1.94A7.5 7.5 0 0 0 14 21.5Z" fill="#34A853" />
                  <path d="M9.8 15.42a4.5 4.5 0 0 1 0-2.84v-1.94H7.3a7.5 7.5 0 0 0 0 6.72l2.5-1.94Z" fill="#FBBC05" />
                  <path d="M14 9.48c1.1 0 2.09.38 2.86 1.12l2.15-2.15C17.71 7.22 16.02 6.5 14 6.5a7.5 7.5 0 0 0-6.7 4.14l2.5 1.94c.59-1.78 2.25-3.1 4.2-3.1Z" fill="#EA4335" />
                </svg>
              {:else if sc.brand === "youtube"}
                <svg viewBox="0 0 28 28" width="25" height="25" aria-hidden="true">
                  <rect x="2" y="5.5" width="24" height="17" rx="5.2" fill="#FF0000" />
                  <path d="M12 10.3 18.2 14 12 17.7Z" fill="#FFFFFF" />
                </svg>
              {:else if sc.brand === "github"}
                <svg viewBox="0 0 28 28" width="24" height="24" aria-hidden="true">
                  <circle cx="14" cy="14" r="11.5" fill="#FFFFFF" />
                  <path
                    fill="#111827"
                    fill-rule="evenodd"
                    d="M14 4.2a9.8 9.8 0 0 0-3.1 19.1c.49.09.67-.21.67-.47v-1.66c-2.72.59-3.3-1.31-3.3-1.31-.44-1.13-1.09-1.43-1.09-1.43-.89-.61.07-.6.07-.6.98.07 1.5 1.01 1.5 1.01.88 1.5 2.3 1.07 2.86.82.09-.64.34-1.07.62-1.32-2.17-.25-4.46-1.09-4.46-4.84 0-1.07.38-1.94 1.01-2.63-.1-.25-.44-1.24.1-2.59 0 0 .82-.26 2.7 1a9.4 9.4 0 0 1 4.92 0c1.88-1.26 2.7-1 2.7-1 .54 1.35.2 2.34.1 2.59.63.69 1.01 1.56 1.01 2.63 0 3.76-2.29 4.59-4.47 4.83.35.3.66.9.66 1.82v2.7c0 .26.18.57.68.47A9.8 9.8 0 0 0 14 4.2Z"
                  />
                </svg>
              {:else}
                <span class="m-glyph">{sc.name.slice(0, 2).toUpperCase()}</span>
              {/if}
            </button>
          {/each}

          <button
            type="button"
            class="m-tile m-add"
            onclick={() => (addOpen = !addOpen)}
            aria-label="Tambah pintasan"
          >
            +
          </button>
        </div>

        {#if addOpen}
          <form class="m-add-form" onsubmit={submitAddShortcut}>
            <input type="text" bind:value={newName} placeholder="Nama pintasan" maxlength="16" />
            <input type="url" inputmode="url" bind:value={newUrl} placeholder="https://..." required />
            <button type="submit">Tambah</button>
          </form>
        {/if}
      </div>
    {:else if activeTab}
      {#if isNativeIos}
        <div class="m-native-stage" aria-label={activeTab.title}>
          <span class="m-native-hint">Memuat {extractHost(activeTab.url) || activeTab.title}...</span>
        </div>
      {:else}
        <div class="android-preview-banner" role="note">
          <span>Mode pratinjau Android: situs dengan X-Frame-Options/CSP mungkin tidak terbuka hingga bridge Android WebView native selesai dibangun.</span>
        </div>
        <iframe
          class="m-frame"
          src={activeTab.url}
          title={activeTab.title}
          sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
        ></iframe>
      {/if}
    {/if}
  </main>

  <!-- Bottom Navigation Bar -->
  <nav class="m-bottom-nav" class:floating={isIosStyle} aria-label="Navigasi Mobile">
    <button type="button" class="nav-btn" onclick={onBack} aria-label="Kembali">←</button>
    <button type="button" class="nav-btn" onclick={onForward} aria-label="Maju">→</button>
    <button
      type="button"
      class="nav-btn home-btn"
      class:active={isStartPage}
      onclick={() => {
        sheet = "none";
        urlEditorOpen = false;
        onGoHome();
      }}
      aria-label="Beranda"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1v-9.5Z" />
      </svg>
    </button>
    <button
      type="button"
      class="nav-btn"
      onclick={() => {
        urlEditorOpen = false;
        sheet = sheet === "tabs" ? "none" : "tabs";
      }}
      aria-label="Tab"
    >
      <span class="nav-tab-box">{tabs.length}</span>
    </button>
    <button
      type="button"
      class="nav-btn"
      onclick={() => {
        urlEditorOpen = false;
        sheet = sheet === "menu" ? "none" : "menu";
      }}
      aria-label="Menu"
    >
      {#if isIosStyle}
        •••
      {:else}
        ☰
      {/if}
    </button>
  </nav>

  <!-- Inline URL / Search Editor Overlay (when tapping URL bar on a loaded page) -->
  {#if urlEditorOpen}
    <div class="url-overlay">
      <form class="url-overlay-bar" onsubmit={submitSearch}>
        <input
          bind:this={urlInputEl}
          type="search"
          inputmode="url"
          enterkeyhint="go"
          bind:value={query}
          placeholder="Cari atau ketik URL..."
          autocomplete="off"
          autocapitalize="none"
          autocorrect="off"
          spellcheck="false"
        />
        {#if query.length > 0}
          <button type="button" class="m-clear-btn" onclick={() => (query = "")} aria-label="Hapus">×</button>
        {/if}
        <button type="button" class="url-cancel" onclick={() => (urlEditorOpen = false)}>Batal</button>
      </form>

      {#if snapshot.bookmarks.length > 0 || snapshot.history.length > 0}
        <div class="url-quick-list">
          {#each snapshot.bookmarks.slice(0, 4) as bm (bm.id)}
            <button
              type="button"
              class="url-quick-row"
              onclick={() => {
                urlEditorOpen = false;
                onNavigate(bm.url);
              }}
            >
              <span>★</span>
              <span class="truncate">{bm.title}</span>
            </button>
          {/each}
          {#each snapshot.history.slice(0, 5) as h (h.id)}
            <button
              type="button"
              class="url-quick-row"
              onclick={() => {
                urlEditorOpen = false;
                onNavigate(h.url);
              }}
            >
              <span>↺</span>
              <span class="truncate">{h.title}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}

  <!-- Backdrop + Bottom Sheets -->
  {#if sheet !== "none"}
    <button
      type="button"
      class="sheet-backdrop"
      onclick={() => (sheet = "none")}
      aria-label="Tutup panel"
    ></button>

    {#if sheet === "tabs"}
      <section class="glass-sheet" aria-label="Daftar Tab">
        <div class="sheet-handle"></div>
        <header class="sheet-head">
          <h3>Tabs ({tabs.length})</h3>
          <button type="button" class="done-btn" onclick={() => (sheet = "none")}>Done</button>
        </header>

        <div class="sheet-tab-list">
          {#each tabs as tab (tab.id)}
            <div class="sheet-tab-row" class:active={tab.id === snapshot.active_tab_id}>
              <button
                type="button"
                class="sheet-tab-main"
                onclick={() => {
                  onSwitchTab(tab.id);
                  sheet = "none";
                }}
              >
                <span class="sheet-tab-ico" class:private={tab.is_private}>
                  {(tab.url === START_PAGE_URL ? "S" : (extractHost(tab.url)[0] || "W")).toUpperCase()}
                </span>
                <span class="sheet-tab-text">
                  <strong>{tab.title}</strong>
                  <small>{tab.url === START_PAGE_URL ? "santweb://start" : extractHost(tab.url)}</small>
                </span>
              </button>
              <button
                type="button"
                class="sheet-tab-close"
                onclick={() => onCloseTab(tab.id)}
                aria-label={`Tutup ${tab.title}`}
              >
                ×
              </button>
            </div>
          {/each}
        </div>

        <div class="sheet-tab-actions">
          <button
            type="button"
            class="sheet-new-tab"
            onclick={() => {
              onCreateTab(false);
              sheet = "none";
            }}
          >
            + New Tab
          </button>
          <button
            type="button"
            class="sheet-new-tab private-btn"
            onclick={() => {
              onCreateTab(true);
              sheet = "none";
            }}
          >
            + Private
          </button>
        </div>
      </section>
    {:else if sheet === "menu"}
      <section class="glass-sheet menu-sheet" aria-label="Menu SantWeb">
        <div class="sheet-handle"></div>

        <div class="menu-list">
          {#if !isStartPage && onToggleBookmark}
            <button
              type="button"
              class="menu-item"
              onclick={() => {
                onToggleBookmark();
                sheet = "none";
              }}
            >
              <span>{isBookmarked ? "★" : "☆"}</span>
              <span>{isBookmarked ? "Hapus Bookmark Halaman Ini" : "Simpan ke Bookmarks"}</span>
            </button>
          {/if}
          <button type="button" class="menu-item" onclick={() => openMenuAction("bookmarks")}>
            <span>☆</span>
            <span>Bookmarks</span>
          </button>
          <button type="button" class="menu-item" onclick={() => openMenuAction("history")}>
            <span>↺</span>
            <span>History</span>
          </button>
          <button type="button" class="menu-item" onclick={() => openMenuAction("privacy")}>
            <span>🛡</span>
            <span>Privacy Shield ({snapshot.total_blocked})</span>
          </button>
          <button type="button" class="menu-item" onclick={() => openMenuAction("ai")}>
            <span>✦</span>
            <span>SantWeb AI</span>
          </button>
          <button type="button" class="menu-item" onclick={() => openMenuAction("settings")}>
            <span>⚙</span>
            <span>Settings</span>
          </button>
        </div>

        <div class="menu-divider"></div>

        <button type="button" class="dark-row" onclick={toggleDarkMode}>
          <span class="dark-label">
            <span>☾</span>
            <span>Dark Mode</span>
          </span>
          <span class="switch" class:on={isDarkMode}>
            <span class="knob"></span>
          </span>
        </button>
      </section>
    {/if}
  {/if}
</div>

<style>
  .mobile-shell {
    position: relative;
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    padding-top: max(env(safe-area-inset-top, 0px), 12px);
    padding-bottom: max(env(safe-area-inset-bottom, 0px), 8px);
  }

  .m-top {
    height: 54px;
    padding: 0 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    flex-shrink: 0;
  }

  .m-top-left {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .tab-count-pill {
    min-width: 30px;
    height: 30px;
    padding: 0 8px;
    border-radius: 9px;
    border: 1px solid var(--border-strong);
    background: var(--surface-strong);
    color: var(--text);
    font-size: 13px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .m-icon-btn {
    width: 34px;
    height: 34px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font-size: 19px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .m-url-bar {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 4px;
  }

  .m-url-chip {
    flex: 1;
    min-width: 0;
    height: 34px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--surface-strong);
    color: var(--text);
    font-size: 13px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    overflow: hidden;
  }

  .m-url-chip.private {
    border-color: var(--private);
  }

  .m-lock {
    font-size: 11px;
    opacity: 0.85;
    flex-shrink: 0;
  }

  .m-reload-btn {
    font-size: 17px;
  }

  .truncate {
    display: block;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .m-content {
    flex: 1;
    min-height: 0;
    position: relative;
    display: flex;
    flex-direction: column;
  }

  .m-start {
    flex: 1;
    padding: 20px 18px 80px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 22px;
  }

  .m-brand {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }

  .m-brand-title {
    font-size: 28px;
    font-weight: 800;
    letter-spacing: -0.03em;
    color: var(--text);
  }

  .m-brand-sub {
    font-size: 12px;
    color: var(--text-muted);
  }

  /* Zero backdrop-filter here so typing in iOS WKWebView stays 60-120fps with zero lag */
  .m-search-pill {
    width: 100%;
    max-width: 420px;
    height: 50px;
    padding: 0 8px 0 16px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-sm);
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .m-search-ico {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .m-search-pill input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 16px;
    color: var(--text);
    -webkit-appearance: none;
    appearance: none;
  }

  .m-search-pill input::-webkit-search-cancel-button {
    -webkit-appearance: none;
    appearance: none;
  }

  .m-search-pill input::placeholder {
    color: var(--text-muted);
  }

  .m-clear-btn {
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 50%;
    background: var(--surface);
    color: var(--text-muted);
    font-size: 17px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .m-go-btn {
    width: 36px;
    height: 36px;
    border: none;
    border-radius: 50%;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 16px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .m-shortcuts {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 14px;
  }

  .m-tile {
    width: 54px;
    height: 54px;
    border-radius: 16px;
    border: 1px solid var(--border);
    background: var(--surface-strong);
    color: var(--text);
    box-shadow: var(--shadow-sm);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 22px;
  }

  .m-glyph {
    font-size: 14px;
    font-weight: 700;
  }

  .m-add-form {
    width: 100%;
    max-width: 360px;
    padding: 12px;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .m-add-form input {
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 16px;
    outline: none;
  }

  .m-add-form button {
    padding: 10px;
    border-radius: 10px;
    border: none;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 14px;
    font-weight: 700;
  }

  .m-native-stage {
    flex: 1;
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: var(--surface-muted);
  }

  .m-native-hint {
    font-size: 13px;
    color: var(--text-muted);
  }

  .android-preview-banner {
    padding: 6px 12px;
    background: var(--warn-soft);
    color: var(--text);
    font-size: 11px;
    line-height: 1.35;
    border-bottom: 1px solid var(--warn);
  }

  .m-frame {
    width: 100%;
    height: 100%;
    border: none;
    background: #ffffff;
  }

  .m-bottom-nav {
    height: 60px;
    padding: 0 12px;
    border-top: 1px solid var(--border);
    background: var(--sidebar-bg);
    display: flex;
    align-items: center;
    justify-content: space-around;
    flex-shrink: 0;
  }

  .m-bottom-nav.floating {
    margin: 6px 14px 10px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-sm);
  }

  .nav-btn {
    width: 44px;
    height: 44px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    font-size: 18px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .home-btn.active {
    background: var(--surface-strong);
    border: 1px solid var(--border);
  }

  .nav-tab-box {
    width: 23px;
    height: 23px;
    border-radius: 6px;
    border: 1.8px solid currentColor;
    font-size: 11.5px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .url-overlay {
    position: fixed;
    inset: 0;
    z-index: 85;
    background: var(--sidebar-bg);
    padding: calc(max(env(safe-area-inset-top, 0px), 12px) + 10px) 14px 20px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .url-overlay-bar {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 10px 6px 14px;
    border-radius: 14px;
    border: 1px solid var(--accent);
    background: var(--surface);
  }

  .url-overlay-bar input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 16px;
    color: var(--text);
  }

  .url-cancel {
    border: none;
    background: transparent;
    color: var(--accent);
    font-size: 14px;
    font-weight: 600;
    padding: 4px 6px;
    flex-shrink: 0;
  }

  .url-quick-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    overflow-y: auto;
    -webkit-overflow-scrolling: touch;
  }

  .url-quick-row {
    width: 100%;
    padding: 11px 12px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 14px;
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
  }

  .sheet-backdrop {
    position: fixed;
    inset: 0;
    border: none;
    background: rgba(6, 14, 38, 0.45);
    z-index: 60;
  }

  .glass-sheet {
    position: fixed;
    left: 12px;
    right: 12px;
    bottom: calc(14px + env(safe-area-inset-bottom, 0px));
    max-height: 74vh;
    padding: 10px 14px 16px;
    border-radius: 22px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    z-index: 70;
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
    -webkit-overflow-scrolling: touch;
  }

  .sheet-handle {
    width: 40px;
    height: 4px;
    border-radius: 999px;
    background: var(--border-strong);
    margin: 0 auto;
  }

  .sheet-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .sheet-head h3 {
    font-size: 16px;
    font-weight: 700;
  }

  .done-btn {
    border: none;
    background: transparent;
    color: var(--accent);
    font-size: 14px;
    font-weight: 600;
  }

  .sheet-tab-list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .sheet-tab-row {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
  }

  .sheet-tab-row.active {
    border-color: var(--accent);
    background: var(--surface-strong);
  }

  .sheet-tab-main {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
  }

  .sheet-tab-ico {
    width: 30px;
    height: 30px;
    border-radius: 9px;
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 13px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .sheet-tab-ico.private {
    background: var(--private-soft);
    color: var(--private);
  }

  .sheet-tab-text {
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .sheet-tab-text strong {
    font-size: 13.5px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sheet-tab-text small {
    font-size: 11.5px;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .sheet-tab-close {
    width: 30px;
    height: 30px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    font-size: 19px;
  }

  .sheet-tab-actions {
    display: flex;
    gap: 8px;
  }

  .sheet-new-tab {
    flex: 1;
    height: 44px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 14px;
    font-weight: 600;
  }

  .sheet-new-tab.private-btn {
    border-color: var(--private);
    color: var(--private);
  }

  .menu-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .menu-item {
    width: 100%;
    padding: 12px 10px;
    border: none;
    border-radius: 12px;
    background: transparent;
    color: var(--text);
    font-size: 15px;
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
  }

  .menu-divider {
    height: 1px;
    background: var(--border);
  }

  .dark-row {
    width: 100%;
    padding: 8px 10px;
    border: none;
    border-radius: 12px;
    background: transparent;
    color: var(--text);
    font-size: 15px;
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .dark-label {
    display: inline-flex;
    align-items: center;
    gap: 12px;
  }

  .switch {
    width: 44px;
    height: 26px;
    border-radius: 999px;
    background: var(--surface-muted);
    border: 1px solid var(--border);
    padding: 2px;
    display: inline-flex;
    align-items: center;
    transition: background 0.16s ease;
  }

  .switch.on {
    background: var(--accent);
  }

  .knob {
    width: 20px;
    height: 20px;
    border-radius: 50%;
    background: #ffffff;
    transform: translateX(0);
    transition: transform 0.16s ease;
  }

  .switch.on .knob {
    transform: translateX(18px);
  }
</style>
