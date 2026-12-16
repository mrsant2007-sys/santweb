<script lang="ts">
  import {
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
    onNavigate,
    onCreateTab,
    onSwitchTab,
    onCloseTab,
    onGoHome,
    onBack,
    onForward,
    onOpenPanel,
    onSetTheme,
  }: {
    platform: string;
    snapshot: BrowserSnapshot;
    tabs: TabMeta[];
    activeTab: TabMeta | undefined;
    isStartPage: boolean;
    onNavigate: (input: string) => void;
    onCreateTab: (isPrivate?: boolean) => void;
    onSwitchTab: (id: string) => void;
    onCloseTab: (id: string) => void;
    onGoHome: () => void;
    onBack: () => void;
    onForward: () => void;
    onOpenPanel: (panel: PanelKind) => void;
    onSetTheme: (theme: ThemeId) => void;
  } = $props();

  let query = $state("");
  let shortcuts = $state<MobileShortcut[]>(loadShortcuts());
  let addOpen = $state(false);
  let newName = $state("");
  let newUrl = $state("");
  let sheet = $state<"none" | "tabs" | "menu">("none");

  const isIosStyle = $derived(platform === "ios" || platform === "macos");
  const isDarkMode = $derived(
    snapshot.theme === "monolith" || snapshot.theme === "arcane" || snapshot.theme === "prism",
  );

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
    onNavigate(trimmed);
    query = "";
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
        onclick={() => (sheet = sheet === "tabs" ? "none" : "tabs")}
        aria-label="Daftar Tab"
      >
        {tabs.length}
      </button>
      <button
        type="button"
        class="m-icon-btn"
        onclick={() => onCreateTab(false)}
        aria-label="Tab Baru"
      >
        +
      </button>
    </div>

    {#if !isStartPage && activeTab}
      <button
        type="button"
        class="m-url-chip"
        onclick={() => {
          query = activeTab.url;
          onGoHome();
        }}
      >
        <span class="truncate">{extractHost(activeTab.url) || activeTab.title}</span>
      </button>
    {/if}

    <button
      type="button"
      class="m-icon-btn"
      onclick={() => (sheet = sheet === "menu" ? "none" : "menu")}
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
            type="text"
            bind:value={query}
            placeholder="Search or type a URL..."
            autocomplete="off"
            spellcheck="false"
          />

          <button type="submit" class="m-mic-btn" aria-label="Cari">
            <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
              <rect x="9" y="3" width="6" height="11" rx="3" />
              <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
            </svg>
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
            <input type="text" bind:value={newName} placeholder="Nama" maxlength="16" />
            <input type="text" bind:value={newUrl} placeholder="https://..." required />
            <button type="submit">Tambah</button>
          </form>
        {/if}
      </div>
    {:else if activeTab}
      <iframe
        class="m-frame"
        src={activeTab.url}
        title={activeTab.title}
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups"
      ></iframe>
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
      onclick={onGoHome}
      aria-label="Beranda"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M3 10.5 12 3l9 7.5V20a1 1 0 0 1-1 1h-5v-6h-6v6H4a1 1 0 0 1-1-1v-9.5Z" />
      </svg>
    </button>
    <button
      type="button"
      class="nav-btn"
      onclick={() => (sheet = sheet === "tabs" ? "none" : "tabs")}
      aria-label="Tab"
    >
      <span class="nav-tab-box">{tabs.length}</span>
    </button>
    <button
      type="button"
      class="nav-btn"
      onclick={() => (sheet = sheet === "menu" ? "none" : "menu")}
      aria-label="Menu"
    >
      {#if isIosStyle}
        •••
      {:else}
        ☰
      {/if}
    </button>
  </nav>

  <!-- Backdrop + Glass Bottom Sheets -->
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
          <h3>Tabs</h3>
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
                <span class="sheet-tab-ico">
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
      </section>
    {:else if sheet === "menu"}
      <section class="glass-sheet menu-sheet" aria-label="Menu SantWeb">
        <div class="sheet-handle"></div>

        <div class="menu-list">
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
            <span>Shield &amp; RAM ({snapshot.total_blocked})</span>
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
    padding-top: env(safe-area-inset-top, 0px);
    padding-bottom: env(safe-area-inset-bottom, 0px);
  }

  .m-top {
    height: 52px;
    padding: 0 16px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    flex-shrink: 0;
  }

  .m-top-left {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .tab-count-pill {
    min-width: 28px;
    height: 28px;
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
    width: 32px;
    height: 32px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    font-size: 19px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .m-url-chip {
    flex: 1;
    min-width: 0;
    height: 32px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 12.5px;
    text-align: center;
    overflow: hidden;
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
    padding: 24px 20px 96px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 24px;
  }

  .m-search-pill {
    width: 100%;
    max-width: 420px;
    height: 50px;
    padding: 0 10px 0 16px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    box-shadow: var(--shadow-lg), inset 0 1px 0 var(--glass-highlight);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    display: flex;
    align-items: center;
    gap: 10px;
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
    font-size: 15px;
    color: var(--text);
  }

  .m-search-pill input::placeholder {
    color: var(--text-muted);
  }

  .m-mic-btn {
    width: 34px;
    height: 34px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .m-shortcuts {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 14px;
  }

  .m-tile {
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
    font-size: 22px;
  }

  .m-glyph {
    font-size: 14px;
    font-weight: 700;
  }

  .m-add-form {
    width: 100%;
    max-width: 360px;
    padding: 10px;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .m-add-form input {
    padding: 9px 11px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 13px;
    outline: none;
  }

  .m-add-form button {
    padding: 9px;
    border-radius: 10px;
    border: none;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 13px;
    font-weight: 700;
  }

  .m-frame {
    width: 100%;
    height: 100%;
    border: none;
    background: #ffffff;
  }

  .m-bottom-nav {
    height: 56px;
    padding: 0 14px;
    border-top: 1px solid var(--border);
    background: var(--chrome-bg);
    display: flex;
    align-items: center;
    justify-content: space-around;
    flex-shrink: 0;
  }

  .m-bottom-nav.floating {
    margin: 0 14px 12px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    box-shadow: var(--shadow-lg);
  }

  .nav-btn {
    width: 40px;
    height: 40px;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--text);
    font-size: 17px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .home-btn.active {
    background: var(--surface-strong);
    border: 1px solid var(--border);
  }

  .nav-tab-box {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: 1.7px solid currentColor;
    font-size: 11px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .sheet-backdrop {
    position: fixed;
    inset: 0;
    border: none;
    background: rgba(6, 14, 38, 0.36);
    z-index: 60;
  }

  .glass-sheet {
    position: fixed;
    left: 12px;
    right: 12px;
    bottom: calc(14px + env(safe-area-inset-bottom, 0px));
    max-height: 72vh;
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
    width: 28px;
    height: 28px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text-muted);
    font-size: 18px;
  }

  .sheet-new-tab {
    width: 100%;
    height: 44px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 14px;
    font-weight: 600;
  }

  .menu-list {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .menu-item {
    width: 100%;
    padding: 11px 10px;
    border: none;
    border-radius: 12px;
    background: transparent;
    color: var(--text);
    font-size: 14.5px;
    display: flex;
    align-items: center;
    gap: 12px;
    text-align: left;
  }

  .menu-item:hover {
    background: var(--surface);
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
    font-size: 14.5px;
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
