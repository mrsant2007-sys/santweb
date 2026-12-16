<script lang="ts">
  import type { PanelKind, ThemeId } from "./lib/types";

  interface QuickShortcut {
    id: string;
    name: string;
    url: string;
    brand?: "youtube" | "google" | "github" | "notion";
  }

  const DEFAULT_MAC_SHORTCUTS: QuickShortcut[] = [
    { id: "sc-yt", name: "YouTube", url: "https://www.youtube.com", brand: "youtube" },
    { id: "sc-google", name: "Google", url: "https://www.google.com", brand: "google" },
    { id: "sc-gh", name: "GitHub", url: "https://github.com", brand: "github" },
    { id: "sc-notion", name: "Notion", url: "https://www.notion.so", brand: "notion" },
  ];

  const DEFAULT_WIN_SHORTCUTS: QuickShortcut[] = [
    { id: "sc-google", name: "Google", url: "https://www.google.com", brand: "google" },
    { id: "sc-yt", name: "YouTube", url: "https://www.youtube.com", brand: "youtube" },
    { id: "sc-gh", name: "GitHub", url: "https://github.com", brand: "github" },
    { id: "sc-notion", name: "Notion", url: "https://www.notion.so", brand: "notion" },
  ];

  const STORAGE_KEY = "santweb_shortcuts_v1";

  let {
    isWindows = false,
    theme,
    totalBlocked,
    liveTabsCount,
    hibernatedTabsCount,
    onNavigate,
    onOpenPalette,
    onToggleTheme,
    onOpenPanel,
    onHibernateIdle,
  }: {
    isWindows?: boolean;
    theme: ThemeId;
    totalBlocked: number;
    liveTabsCount: number;
    hibernatedTabsCount: number;
    onNavigate: (input: string) => void;
    onOpenPalette: () => void;
    onToggleTheme: () => void;
    onOpenPanel: (panel: PanelKind) => void;
    onHibernateIdle: () => void;
  } = $props();

  function loadShortcuts(win: boolean): QuickShortcut[] {
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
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
  let ramPopoverOpen = $state(false);

  $effect(() => {
    if (!shortcutsInitialized) {
      shortcuts = loadShortcuts(isWindows);
      shortcutsInitialized = true;
    }
  });

  const isLightLike = $derived(theme === "azure" || theme === "frost" || theme === "glide");

  function saveShortcuts(next: QuickShortcut[]) {
    shortcuts = next;
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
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
    ramPopoverOpen = false;
  }
</script>

<svelte:window onclick={closePopovers} />

<section class="start-canvas" class:win={isWindows} aria-label="Halaman Awal SantWeb">
  <!-- Top-right floating glass controls (macOS / Linux only; Windows puts these in the toolbar & bottom-right pill) -->
  {#if !isWindows}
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
            ramPopoverOpen = false;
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
              <span>Shield &amp; RAM Saver</span>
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

  <!-- Centered Search Pill + 5 Squircle Shortcuts -->
  <div class="center-stack">
    <form class="hero-search" onsubmit={submitSearch}>
      <svg
        class="search-ico"
        viewBox="0 0 24 24"
        width="20"
        height="20"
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

      {#if isWindows}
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
          title="Command Palette (⌘K)"
          aria-label="Buka Command Palette"
        >
          ⌘ K
        </button>
      {/if}
    </form>

    <div class="shortcut-row" class:with-labels={isWindows} aria-label="Pintasan Cepat">
      {#each shortcuts as sc (sc.id)}
        <div class="tile-col">
          <div class="tile-wrap">
            <button
              type="button"
              class="shortcut-tile"
              onclick={() => onNavigate(sc.url)}
              title={sc.name}
              aria-label={sc.name}
            >
              {#if sc.brand === "youtube"}
                <svg viewBox="0 0 28 28" width="26" height="26" aria-hidden="true">
                  <rect x="2" y="5.5" width="24" height="17" rx="5.2" fill="#FF0000" />
                  <path d="M12 10.3 18.2 14 12 17.7Z" fill="#FFFFFF" />
                </svg>
              {:else if sc.brand === "google"}
                <svg viewBox="0 0 28 28" width="24" height="24" aria-hidden="true">
                  <circle cx="14" cy="14" r="12" fill="#FFFFFF" />
                  <path d="M21.2 14.2c0-.5-.05-1-.14-1.5H14v2.9h4.06a3.48 3.48 0 0 1-1.5 2.28v1.88h2.42c1.42-1.3 2.22-3.22 2.22-5.56Z" fill="#4285F4" />
                  <path d="M14 21.5c2.02 0 3.72-.67 4.96-1.82l-2.42-1.88c-.67.45-1.53.72-2.54.72-1.95 0-3.61-1.32-4.2-3.1H7.3v1.94A7.5 7.5 0 0 0 14 21.5Z" fill="#34A853" />
                  <path d="M9.8 15.42a4.5 4.5 0 0 1 0-2.84v-1.94H7.3a7.5 7.5 0 0 0 0 6.72l2.5-1.94Z" fill="#FBBC05" />
                  <path d="M14 9.48c1.1 0 2.09.38 2.86 1.12l2.15-2.15C17.71 7.22 16.02 6.5 14 6.5a7.5 7.5 0 0 0-6.7 4.14l2.5 1.94c.59-1.78 2.25-3.1 4.2-3.1Z" fill="#EA4335" />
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
              {:else if sc.brand === "notion"}
                <svg viewBox="0 0 28 28" width="24" height="24" aria-hidden="true">
                  <rect x="4.5" y="4.5" width="19" height="19" rx="4" fill="#FFFFFF" stroke="#18181B" stroke-width="1.8" />
                  <path d="M10.2 19V9.4h2.1l4.4 6.2V9.4h1.9V19h-2l-4.5-6.3V19h-1.9Z" fill="#18181B" />
                </svg>
              {:else}
                <span class="custom-glyph">{sc.name.slice(0, 2).toUpperCase()}</span>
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
          {#if isWindows}
            <span class="tile-label">{sc.name}</span>
          {/if}
        </div>
      {/each}

      <div class="tile-col">
        <button
          type="button"
          class="shortcut-tile add-tile"
          class:win-add={isWindows}
          onclick={(e) => {
            e.stopPropagation();
            addOpen = !addOpen;
          }}
          title="Tambah pintasan cepat"
          aria-label="Tambah pintasan cepat"
        >
          <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
            <path d="M12 5v14M5 12h14" />
          </svg>
        </button>
        {#if isWindows}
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
  </div>

  <!-- Bottom-left brand signature (glass pill on Windows, subtle text on macOS) -->
  <div class="brand-footer" class:win-pill={isWindows} aria-hidden="true">
    <svg viewBox="0 0 24 24" width="17" height="17" fill="none">
      <circle cx="12" cy="12" r="5.5" fill="currentColor" fill-opacity="0.92" />
      <ellipse cx="12" cy="12" rx="10" ry="3.4" transform="rotate(-24 12 12)" stroke="currentColor" stroke-width="1.6" />
    </svg>
    <span>Fast. Minimal. Yours.</span>
  </div>

  <!-- Bottom-right RAM Saver / Light Mode pill -->
  <div class="bottom-right-wrap">
    {#if ramPopoverOpen}
      <div
        class="glass-popover ram-popover"
        role="dialog"
        aria-label="Status RAM Saver & Tema"
        tabindex="-1"
        onclick={(e) => e.stopPropagation()}
        onkeydown={(e) => {
          if (e.key === "Escape") ramPopoverOpen = false;
        }}
      >
        <div class="ram-head">
          <strong>RAM Saver Aktif</strong>
          <span class="ram-badge">Max 2 Live</span>
        </div>
        <div class="ram-row">
          <span>WebView aktif di RAM</span>
          <strong>{liveTabsCount} / 2</strong>
        </div>
        <div class="ram-row">
          <span>Tab dihibernasi (0 MB)</span>
          <strong>{hibernatedTabsCount}</strong>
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
              ramPopoverOpen = false;
            }}
          >
            Ganti Tema ({theme})
          </button>
        {/if}
        <button
          type="button"
          class="ram-btn"
          onclick={() => {
            onHibernateIdle();
            ramPopoverOpen = false;
          }}
        >
          Hibernasi Tab Idle Sekarang
        </button>
      </div>
    {/if}

    {#if isWindows}
      <button
        type="button"
        class="win-mode-pill"
        onclick={(e) => {
          e.stopPropagation();
          menuOpen = false;
          ramPopoverOpen = !ramPopoverOpen;
        }}
        title="Ganti Mode & Status RAM Saver"
        aria-label="Mode Tema dan Status RAM"
      >
        <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
          <circle cx="12" cy="12" r="4" />
          <path d="M12 2.5v2.2M12 19.3v2.2M4.7 4.7l1.6 1.6M17.7 17.7l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.7 19.3l1.6-1.6M17.7 6.3l1.6-1.6" />
        </svg>
        <span>{isLightLike ? "Light Mode" : "Dark Mode"}</span>
        <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d={ramPopoverOpen ? "m18 15-6-6-6 6" : "m6 9 6 6 6-6"} />
        </svg>
      </button>
    {:else}
      <button
        type="button"
        class="circle-glass"
        onclick={(e) => {
          e.stopPropagation();
          menuOpen = false;
          ramPopoverOpen = !ramPopoverOpen;
        }}
        title="Status RAM Saver & Tab"
        aria-label="Status RAM Saver"
      >
        <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d={ramPopoverOpen ? "m6 9 6 6 6-6" : "m18 15-6-6-6 6"} />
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
  .bottom-right-wrap {
    position: relative;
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

  .hero-search {
    width: 100%;
    height: 54px;
    padding: 0 12px 0 20px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    box-shadow: var(--shadow-lg), inset 0 1px 0 var(--glass-highlight);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    display: flex;
    align-items: center;
    gap: 13px;
    transition: border-color 0.16s ease, background 0.16s ease;
  }

  .hero-search:focus-within {
    background: var(--surface-strong);
    border-color: var(--accent);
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
    font-size: 12px;
    font-weight: 500;
    color: var(--text);
    text-shadow: 0 1px 4px rgba(0, 14, 52, 0.36);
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
    right: 18px;
    bottom: 16px;
    z-index: 10;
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
    min-width: 215px;
    padding: 6px;
    border-radius: 14px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 30;
  }

  .top-menu {
    top: 42px;
    right: 0;
  }

  .top-menu button {
    width: 100%;
    padding: 8px 11px;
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

  .top-menu button:hover {
    background: var(--surface);
  }

  .top-menu small {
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
</style>
