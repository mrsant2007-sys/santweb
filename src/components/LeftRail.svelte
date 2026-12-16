<script lang="ts">
  import type { PanelKind, Workspace } from "../lib/types";

  let {
    activePanel,
    activeWorkspace,
    totalBlocked,
    onHome,
    onTogglePanel,
    onOpenPalette,
  }: {
    activePanel: PanelKind;
    activeWorkspace: Workspace | undefined;
    totalBlocked: number;
    onHome: () => void;
    onTogglePanel: (panel: PanelKind) => void;
    onOpenPalette: () => void;
  } = $props();
</script>

<aside class="left-rail" aria-label="Navigasi samping SantWeb">
  <div class="rail-pill">
    <button
      type="button"
      class="rail-btn"
      onclick={onHome}
      title="Start Page / Tab Baru"
      aria-label="Start Page"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M3 10.5 12 3l9 7.5" />
        <path d="M5.5 9.5V20h13V9.5" />
      </svg>
    </button>

    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "history"}
      onclick={() => onTogglePanel("history")}
      title="Riwayat"
      aria-label="Riwayat"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <circle cx="12" cy="12" r="9" />
        <polyline points="12 7 12 12 15.5 14" />
      </svg>
    </button>

    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "workspaces"}
      onclick={() => onTogglePanel("workspaces")}
      title={activeWorkspace ? `Workspaces (${activeWorkspace.name})` : "Workspaces"}
      aria-label="Workspaces"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <rect x="3.5" y="3.5" width="7" height="7" rx="1.6" />
        <rect x="13.5" y="3.5" width="7" height="7" rx="1.6" />
        <rect x="3.5" y="13.5" width="7" height="7" rx="1.6" />
        <rect x="13.5" y="13.5" width="7" height="7" rx="1.6" />
      </svg>
    </button>

    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "bookmarks"}
      onclick={() => onTogglePanel("bookmarks")}
      title="Bookmark"
      aria-label="Bookmark"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M6 4h12a1 1 0 0 1 1 1v16l-7-4-7 4V5a1 1 0 0 1 1-1Z" />
      </svg>
    </button>

    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "privacy"}
      onclick={() => onTogglePanel("privacy")}
      title={`Privacy Shield (${totalBlocked} diblokir)`}
      aria-label="Privacy Shield"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6l-7-3Z" />
        <path d="m9.5 12 1.8 1.8 3.5-3.8" />
      </svg>
      {#if totalBlocked > 0}
        <span class="rail-badge">{totalBlocked > 99 ? "99+" : totalBlocked}</span>
      {/if}
    </button>

    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "ai"}
      onclick={() => onTogglePanel("ai")}
      title="SantWeb AI & Riset Multi-Tab"
      aria-label="SantWeb AI"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor">
        <path d="M12 2.5 14.3 9.7 21.5 12 14.3 14.3 12 21.5 9.7 14.3 2.5 12 9.7 9.7 12 2.5Z" />
      </svg>
    </button>

    <button
      type="button"
      class="rail-btn"
      onclick={onOpenPalette}
      title="Command Palette (⌘K)"
      aria-label="Command Palette"
    >
      <svg viewBox="0 0 24 24" width="17" height="17" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M18 3a3 3 0 0 0-3 3v12a3 3 0 0 0 3 3 3 3 0 0 0 3-3 3 3 0 0 0-3-3H6a3 3 0 0 0-3 3 3 3 0 0 0 3 3 3 3 0 0 0 3-3V6a3 3 0 0 0-3-3 3 3 0 0 0-3 3 3 3 0 0 0 3 3h12a3 3 0 0 0 3-3 3 3 0 0 0-3-3Z" />
      </svg>
    </button>
  </div>

  <div class="rail-pill rail-bottom">
    <button
      type="button"
      class="rail-btn"
      class:active={activePanel === "settings"}
      onclick={() => onTogglePanel("settings")}
      title="Pengaturan & 5 Tema SantWeb"
      aria-label="Pengaturan"
    >
      <svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <circle cx="12" cy="12" r="3" />
        <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.08a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.08a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z" />
      </svg>
    </button>
  </div>
</aside>

<style>
  .left-rail {
    position: fixed;
    left: 0;
    top: var(--chrome-height);
    bottom: 0;
    width: var(--rail-width);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: space-between;
    padding: 10px 0 12px;
    background: var(--rail-bg);
    border-right: 1px solid var(--border);
    backdrop-filter: blur(20px);
    -webkit-backdrop-filter: blur(20px);
    z-index: 25;
  }

  .rail-pill {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }

  .rail-btn {
    position: relative;
    width: 36px;
    height: 36px;
    border-radius: 12px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.16s ease, color 0.16s ease, border-color 0.16s ease, transform 0.14s ease;
  }

  .rail-btn:hover {
    background: var(--surface-hover);
    color: var(--text);
    border-color: var(--border);
  }

  .rail-btn.active {
    background: var(--surface-strong);
    color: var(--accent);
    border-color: var(--border-strong);
    box-shadow: var(--shadow-sm);
  }

  .rail-badge {
    position: absolute;
    top: 2px;
    right: 2px;
    min-width: 14px;
    height: 14px;
    padding: 0 3px;
    border-radius: 999px;
    background: var(--ok);
    color: #fff;
    font-size: 9px;
    font-weight: 700;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    line-height: 1;
  }
</style>
