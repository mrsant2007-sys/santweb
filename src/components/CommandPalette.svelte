<script lang="ts">
  import { THEMES, type TabMeta, type ThemeId, type Workspace } from "../lib/types";

  export interface PaletteAction {
    id: string;
    group: string;
    label: string;
    hint?: string;
    run: () => void;
  }

  let {
    open,
    tabs,
    workspaces,
    currentTheme,
    closedTabsCount,
    onClose,
    onSwitchTab,
    onSwitchWorkspace,
    onSetTheme,
    onCreateTab,
    onReopenClosed,
    onHibernateIdle,
    onOpenAi,
    onOpenPrivacy,
  }: {
    open: boolean;
    tabs: TabMeta[];
    workspaces: Workspace[];
    currentTheme: ThemeId;
    closedTabsCount: number;
    onClose: () => void;
    onSwitchTab: (id: string) => void;
    onSwitchWorkspace: (id: string) => void;
    onSetTheme: (theme: ThemeId) => void;
    onCreateTab: (isPrivate?: boolean) => void;
    onReopenClosed: () => void;
    onHibernateIdle: () => void;
    onOpenAi: () => void;
    onOpenPrivacy: () => void;
  } = $props();

  let query = $state("");
  let selectedIdx = $state(0);
  let inputEl = $state<HTMLInputElement | null>(null);

  $effect(() => {
    if (open) {
      query = "";
      selectedIdx = 0;
      setTimeout(() => inputEl?.focus(), 10);
    }
  });

  const allActions = $derived.by<PaletteAction[]>(() => {
    const list: PaletteAction[] = [
      {
        id: "act-new-tab",
        group: "Aksi Cepat",
        label: "Buka Tab Baru",
        hint: "⌘T",
        run: () => onCreateTab(false),
      },
      {
        id: "act-private-tab",
        group: "Aksi Cepat",
        label: "Buka Tab Privat Baru",
        hint: "⇧⌘N",
        run: () => onCreateTab(true),
      },
      {
        id: "act-ai",
        group: "Aksi Cepat",
        label: "Buka SantWeb AI & Riset Multi-Tab",
        hint: "AI",
        run: onOpenAi,
      },
      {
        id: "act-privacy",
        group: "Aksi Cepat",
        label: "Buka Privacy Shield & Per-Site Control",
        hint: "Shield",
        run: onOpenPrivacy,
      },
      {
        id: "act-hibernate",
        group: "Memori",
        label: "Hibernasi Tab Idle Sekarang",
        hint: "RAM",
        run: onHibernateIdle,
      },
    ];

    if (closedTabsCount > 0) {
      list.push({
        id: "act-reopen",
        group: "Tab",
        label: "Buka Kembali Tab Terakhir Ditutup",
        hint: "⇧⌘T",
        run: onReopenClosed,
      });
    }

    for (const ws of workspaces) {
      list.push({
        id: `ws-${ws.id}`,
        group: "Workspace",
        label: `Pindah ke Workspace: ${ws.name}`,
        run: () => onSwitchWorkspace(ws.id),
      });
    }

    for (const theme of THEMES) {
      list.push({
        id: `theme-${theme.id}`,
        group: "Tema",
        label: `Ganti Tema: ${theme.name} — ${theme.subtitle}`,
        hint: currentTheme === theme.id ? "Aktif" : undefined,
        run: () => onSetTheme(theme.id),
      });
    }

    for (const tab of tabs) {
      list.push({
        id: `tab-${tab.id}`,
        group: "Tab Terbuka",
        label: tab.title,
        hint: tab.is_hibernated ? "Hibernasi" : undefined,
        run: () => onSwitchTab(tab.id),
      });
    }

    return list;
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return allActions.slice(0, 12);
    return allActions
      .filter(
        (a) =>
          a.label.toLowerCase().includes(q) || a.group.toLowerCase().includes(q),
      )
      .slice(0, 12);
  });

  function runSelected(action?: PaletteAction) {
    const target = action ?? filtered[selectedIdx];
    if (!target) return;
    onClose();
    target.run();
  }

  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      selectedIdx = filtered.length ? (selectedIdx + 1) % filtered.length : 0;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      selectedIdx = filtered.length
        ? (selectedIdx - 1 + filtered.length) % filtered.length
        : 0;
    } else if (e.key === "Enter") {
      e.preventDefault();
      runSelected();
    }
  }
</script>

{#if open}
  <div
    class="palette-backdrop"
    role="presentation"
    onclick={onClose}
  >
    <div
      class="palette-card"
      role="dialog"
      aria-modal="true"
      aria-label="Command Palette"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={handleKeyDown}
    >
      <div class="palette-input-row">
        <span class="palette-icon">⌘</span>
        <input
          bind:this={inputEl}
          bind:value={query}
          type="text"
          placeholder="Ketik perintah, tab, workspace, atau tema..."
          oninput={() => (selectedIdx = 0)}
        />
        <kbd>ESC</kbd>
      </div>

      <div class="palette-list">
        {#if filtered.length === 0}
          <div class="palette-empty">Tidak ada perintah yang cocok.</div>
        {:else}
          {#each filtered as action, idx (action.id)}
            <button
              type="button"
              class="palette-item"
              class:selected={idx === selectedIdx}
              onclick={() => runSelected(action)}
              onmouseenter={() => (selectedIdx = idx)}
            >
              <span class="palette-group">{action.group}</span>
              <span class="palette-label">{action.label}</span>
              {#if action.hint}
                <span class="palette-hint">{action.hint}</span>
              {/if}
            </button>
          {/each}
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .palette-backdrop {
    position: fixed;
    inset: 0;
    background: rgba(8, 12, 24, 0.42);
    backdrop-filter: blur(8px);
    -webkit-backdrop-filter: blur(8px);
    z-index: 120;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 108px;
  }

  .palette-card {
    width: min(580px, 92vw);
    border-radius: 18px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    overflow: hidden;
  }

  .palette-input-row {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 13px 16px;
    border-bottom: 1px solid var(--border);
  }

  .palette-icon {
    color: var(--accent);
    font-size: 16px;
    font-weight: 700;
  }

  .palette-input-row input {
    flex: 1;
    border: none;
    outline: none;
    background: transparent;
    font-size: 14px;
    color: var(--text);
  }

  .palette-input-row kbd {
    font-size: 10.5px;
    padding: 3px 6px;
    border-radius: 6px;
    border: 1px solid var(--border);
    color: var(--text-subtle);
  }

  .palette-list {
    max-height: 360px;
    overflow-y: auto;
    padding: 6px;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .palette-item {
    width: 100%;
    padding: 9px 12px;
    border: none;
    border-radius: 10px;
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
  }

  .palette-item.selected,
  .palette-item:hover {
    background: var(--accent-soft);
  }

  .palette-group {
    font-size: 10.5px;
    font-weight: 700;
    color: var(--text-subtle);
    min-width: 78px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .palette-label {
    flex: 1;
    font-size: 13px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .palette-hint {
    font-size: 11px;
    color: var(--accent);
    font-weight: 600;
  }

  .palette-empty {
    padding: 20px;
    text-align: center;
    color: var(--text-subtle);
    font-size: 13px;
  }
</style>
