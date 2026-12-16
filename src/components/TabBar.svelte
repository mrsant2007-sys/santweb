<script lang="ts">
  import type { TabMeta, Workspace } from "../lib/types";
  import { START_PAGE_URL } from "../lib/types";

  let {
    tabs,
    activeTabId,
    activeWorkspace,
    closedTabsCount,
    isMac,
    onSwitchTab,
    onCloseTab,
    onCreateTab,
    onReorderTabs,
    onPinTab,
    onDuplicateTab,
    onHibernateTab,
    onReopenClosed,
    onOpenWorkspaces,
  }: {
    tabs: TabMeta[];
    activeTabId: string;
    activeWorkspace: Workspace | undefined;
    closedTabsCount: number;
    isMac: boolean;
    onSwitchTab: (id: string) => void;
    onCloseTab: (id: string) => void;
    onCreateTab: (isPrivate?: boolean) => void;
    onReorderTabs: (fromId: string, toId: string) => void;
    onPinTab: (id: string) => void;
    onDuplicateTab: (id: string) => void;
    onHibernateTab: (id: string) => void;
    onReopenClosed: () => void;
    onOpenWorkspaces: () => void;
  } = $props();

  let draggingTabId = $state<string | null>(null);
  let dragOverTabId = $state<string | null>(null);
  let contextMenuTab = $state<TabMeta | null>(null);
  let contextMenuPos = $state({ x: 0, y: 0 });

  function handleDragStart(e: DragEvent, tabId: string) {
    draggingTabId = tabId;
    if (e.dataTransfer) {
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", tabId);
    }
  }

  function handleDragOver(e: DragEvent, tabId: string) {
    if (!draggingTabId || draggingTabId === tabId) return;
    e.preventDefault();
    dragOverTabId = tabId;
  }

  function handleDrop(e: DragEvent, targetId: string) {
    e.preventDefault();
    const fromId = draggingTabId || e.dataTransfer?.getData("text/plain") || "";
    draggingTabId = null;
    dragOverTabId = null;
    if (fromId && fromId !== targetId) {
      onReorderTabs(fromId, targetId);
    }
  }

  function handleDragEnd() {
    draggingTabId = null;
    dragOverTabId = null;
  }

  function openContextMenu(e: MouseEvent, tab: TabMeta) {
    e.preventDefault();
    contextMenuTab = tab;
    contextMenuPos = {
      x: Math.min(e.clientX, window.innerWidth - 190),
      y: Math.min(e.clientY, window.innerHeight - 180),
    };
  }

  function closeContextMenu() {
    contextMenuTab = null;
  }
</script>

<svelte:window onclick={closeContextMenu} />

<div class="tabbar" class:mac={isMac} data-tauri-drag-region>
  <button
    type="button"
    class="ws-chip"
    onclick={onOpenWorkspaces}
    title="Ganti atau kelola Workspace"
  >
    <span class="ws-dot"></span>
    <span>{activeWorkspace?.name ?? "Umum"}</span>
  </button>

  <div class="tabs-scroll" role="tablist" aria-label="Tab Browser">
    {#each tabs as tab (tab.id)}
      <div
        class="tab-pill"
        class:active={tab.id === activeTabId}
        class:private={tab.is_private}
        class:pinned={tab.is_pinned}
        class:hibernated={tab.is_hibernated}
        class:dragging={draggingTabId === tab.id}
        class:drag-over={dragOverTabId === tab.id}
        role="tab"
        tabindex="0"
        aria-selected={tab.id === activeTabId}
        draggable="true"
        onclick={() => onSwitchTab(tab.id)}
        onkeydown={(e) => {
          if (e.key === "Enter" || e.key === " ") {
            e.preventDefault();
            onSwitchTab(tab.id);
          }
        }}
        oncontextmenu={(e) => openContextMenu(e, tab)}
        ondragstart={(e) => handleDragStart(e, tab.id)}
        ondragover={(e) => handleDragOver(e, tab.id)}
        ondragleave={() => {
          if (dragOverTabId === tab.id) dragOverTabId = null;
        }}
        ondrop={(e) => handleDrop(e, tab.id)}
        ondragend={handleDragEnd}
      >
        <span class="tab-leading">
          {#if tab.is_loading}
            <span class="spinner" aria-hidden="true"></span>
          {:else if tab.is_hibernated}
            <span class="sleep-tag" title="Tab dihibernasi untuk hemat RAM">zZ</span>
          {:else if tab.is_private}
            <span class="priv-dot" title="Tab Privat"></span>
          {:else if tab.url === START_PAGE_URL}
            <svg viewBox="0 0 24 24" width="12" height="12" fill="currentColor" class="star-mini">
              <path d="M12 2.5 14.3 9.7 21.5 12 14.3 14.3 12 21.5 9.7 14.3 2.5 12 9.7 9.7 12 2.5Z" />
            </svg>
          {:else}
            <span class="site-dot"></span>
          {/if}
        </span>

        {#if !tab.is_pinned}
          <span class="tab-title">{tab.title}</span>
          <button
            type="button"
            class="tab-close"
            onclick={(e) => {
              e.stopPropagation();
              onCloseTab(tab.id);
            }}
            aria-label={`Tutup ${tab.title}`}
            title="Tutup Tab (⌘W)"
          >
            ×
          </button>
        {:else}
          <span class="tab-title pinned-title">{tab.title.slice(0, 10)}</span>
        {/if}
      </div>
    {/each}
  </div>

  <div class="tabbar-actions">
    <button
      type="button"
      class="tab-icon-btn"
      onclick={() => onCreateTab(false)}
      title="Tab Baru (⌘T)"
      aria-label="Tab Baru"
    >
      +
    </button>
    <button
      type="button"
      class="tab-icon-btn private-btn"
      onclick={() => onCreateTab(true)}
      title="Tab Privat Baru (⇧⌘N)"
      aria-label="Tab Privat"
    >
      <svg viewBox="0 0 24 24" width="13" height="13" fill="none" stroke="currentColor" stroke-width="2">
        <path d="M12 3 5 6v6c0 4.5 3 7.8 7 9 4-1.2 7-4.5 7-9V6l-7-3Z" />
      </svg>
    </button>
    {#if closedTabsCount > 0}
      <button
        type="button"
        class="tab-icon-btn"
        onclick={onReopenClosed}
        title="Buka Kembali Tab Terakhir Ditutup (⇧⌘T)"
        aria-label="Buka Kembali Tab"
      >
        ↺
      </button>
    {/if}
  </div>

  <div class="drag-spacer" data-tauri-drag-region></div>
</div>

{#if contextMenuTab}
  {@const t = contextMenuTab}
  <div
    class="tab-ctx"
    style={`left:${contextMenuPos.x}px; top:${contextMenuPos.y}px;`}
    role="menu"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => {
      if (e.key === "Escape") closeContextMenu();
    }}
  >
    <button
      type="button"
      role="menuitem"
      onclick={() => {
        onPinTab(t.id);
        closeContextMenu();
      }}
    >
      {t.is_pinned ? "Lepas Pin Tab" : "Pin Tab"}
    </button>
    <button
      type="button"
      role="menuitem"
      onclick={() => {
        onDuplicateTab(t.id);
        closeContextMenu();
      }}
    >
      Duplikat Tab
    </button>
    {#if t.id !== activeTabId && t.url !== START_PAGE_URL && !t.is_hibernated}
      <button
        type="button"
        role="menuitem"
        onclick={() => {
          onHibernateTab(t.id);
          closeContextMenu();
        }}
      >
        Hibernasi Tab (Hemat RAM)
      </button>
    {/if}
    <button
      type="button"
      class="danger"
      role="menuitem"
      onclick={() => {
        onCloseTab(t.id);
        closeContextMenu();
      }}
    >
      Tutup Tab
    </button>
  </div>
{/if}

<style>
  .tabbar {
    height: 38px;
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 10px 0;
  }

  .tabbar.mac {
    padding-left: 78px;
  }

  .ws-chip {
    flex-shrink: 0;
    height: 26px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    transition: background 0.15s ease;
  }

  .ws-chip:hover {
    background: var(--surface-hover);
  }

  .ws-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
  }

  .tabs-scroll {
    flex: 0 1 auto;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 4px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .drag-spacer {
    flex: 1;
    min-width: 16px;
    height: 100%;
  }

  .tabs-scroll::-webkit-scrollbar {
    display: none;
  }

  .tab-pill {
    position: relative;
    height: 29px;
    min-width: 110px;
    max-width: 205px;
    padding: 0 8px 0 10px;
    border-radius: 10px 10px 6px 6px;
    border: 1px solid transparent;
    background: var(--surface-muted);
    color: var(--text-muted);
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    gap: 7px;
    cursor: pointer;
    transition: background 0.15s ease, color 0.15s ease, border-color 0.15s ease, opacity 0.15s ease;
  }

  .tab-pill.pinned {
    min-width: 66px;
    max-width: 96px;
    padding: 0 8px;
  }

  .tab-pill:hover {
    background: var(--surface);
    color: var(--text);
  }

  .tab-pill.active {
    background: var(--surface-strong);
    color: var(--text);
    border-color: var(--border);
    box-shadow: var(--shadow-sm);
    font-weight: 600;
  }

  .tab-pill.private.active {
    border-color: var(--private);
    background: var(--private-soft);
  }

  .tab-pill.hibernated {
    opacity: 0.68;
  }

  .tab-pill.dragging {
    opacity: 0.4;
  }

  .tab-pill.drag-over {
    border-left: 2px solid var(--accent);
  }

  .tab-leading {
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: 14px;
  }

  .star-mini {
    color: var(--accent);
  }

  .site-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent);
    opacity: 0.75;
  }

  .priv-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--private);
  }

  .sleep-tag {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-subtle);
  }

  .spinner {
    width: 11px;
    height: 11px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.75s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .tab-title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .pinned-title {
    font-size: 11px;
  }

  .tab-close {
    width: 18px;
    height: 18px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-subtle);
    font-size: 14px;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .tab-close:hover {
    background: var(--surface-muted);
    color: var(--text);
  }

  .tabbar-actions {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .tab-icon-btn {
    width: 26px;
    height: 26px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-muted);
    font-size: 15px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.14s ease, color 0.14s ease;
  }

  .tab-icon-btn:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .tab-icon-btn.private-btn:hover {
    color: var(--private);
    border-color: var(--private);
  }

  .tab-ctx {
    position: fixed;
    z-index: 90;
    min-width: 180px;
    padding: 5px;
    border-radius: 12px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .tab-ctx button {
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border: none;
    border-radius: 8px;
    background: transparent;
    color: var(--text);
    font-size: 12.5px;
  }

  .tab-ctx button:hover {
    background: var(--surface-hover);
  }

  .tab-ctx button.danger {
    color: var(--danger);
  }
</style>
