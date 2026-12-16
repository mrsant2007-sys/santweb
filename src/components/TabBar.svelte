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
    class="brand-btn"
    onclick={onOpenWorkspaces}
    title={`Workspace: ${activeWorkspace?.name ?? "Umum"} (klik untuk ganti)`}
    aria-label="Workspace SantWeb"
  >
    <svg viewBox="0 0 24 24" width="18" height="18" fill="none">
      <circle cx="12" cy="12" r="5.6" fill="currentColor" />
      <ellipse cx="12" cy="12" rx="10.2" ry="3.5" transform="rotate(-24 12 12)" stroke="currentColor" stroke-width="1.65" />
    </svg>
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
        {#if tab.is_loading}
          <span class="spinner" aria-hidden="true"></span>
        {:else if tab.is_hibernated}
          <span class="sleep-tag" title="Tab dihibernasi (0 MB RAM)">zZ</span>
        {:else if tab.is_private}
          <span class="priv-dot" title="Tab Privat"></span>
        {/if}

        <span class="tab-title">
          {tab.is_pinned ? tab.title.slice(0, 10) : tab.title}
        </span>

        {#if !tab.is_pinned}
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
        {/if}
      </div>
    {/each}
  </div>

  <div class="tabbar-actions">
    <button
      type="button"
      class="add-tab-btn"
      onclick={() => onCreateTab(false)}
      title="Tab Baru (⌘T)"
      aria-label="Tab Baru"
    >
      +
    </button>
    {#if closedTabsCount > 0}
      <button
        type="button"
        class="add-tab-btn"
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
    <button
      type="button"
      role="menuitem"
      onclick={() => {
        onCreateTab(true);
        closeContextMenu();
      }}
    >
      Tab Privat Baru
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
    height: var(--tabbar-height, 42px);
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 12px;
  }

  .tabbar.mac {
    padding-left: 78px;
  }

  .brand-btn {
    flex-shrink: 0;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    border: none;
    background: transparent;
    color: var(--text);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.92;
    transition: background 0.14s ease, opacity 0.14s ease;
  }

  .brand-btn:hover {
    background: var(--surface);
    opacity: 1;
  }

  .tabs-scroll {
    flex: 0 1 auto;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 5px;
    overflow-x: auto;
    scrollbar-width: none;
  }

  .tabs-scroll::-webkit-scrollbar {
    display: none;
  }

  .drag-spacer {
    flex: 1;
    min-width: 24px;
    height: 100%;
  }

  .tab-pill {
    position: relative;
    height: 30px;
    min-width: 132px;
    max-width: 210px;
    padding: 0 9px 0 12px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 12.5px;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    transition: background 0.14s ease, color 0.14s ease, border-color 0.14s ease;
  }

  .tab-pill.pinned {
    min-width: 66px;
    max-width: 96px;
    padding: 0 10px;
  }

  .tab-pill:hover {
    background: var(--surface);
    color: var(--text);
  }

  .tab-pill.active {
    background: var(--surface);
    color: var(--text);
    border-color: var(--border);
    box-shadow: inset 0 1px 0 var(--glass-highlight);
    font-weight: 500;
  }

  .tab-pill.private.active {
    border-color: var(--private);
    background: var(--private-soft);
  }

  .tab-pill.hibernated {
    opacity: 0.62;
  }

  .tab-pill.dragging {
    opacity: 0.4;
  }

  .tab-pill.drag-over {
    border-left: 2px solid var(--accent);
  }

  .priv-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--private);
    flex-shrink: 0;
  }

  .sleep-tag {
    font-size: 9px;
    font-weight: 700;
    color: var(--text-subtle);
    flex-shrink: 0;
  }

  .spinner {
    width: 11px;
    height: 11px;
    border-radius: 50%;
    border: 2px solid var(--border-strong);
    border-top-color: var(--accent);
    animation: spin 0.75s linear infinite;
    flex-shrink: 0;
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

  .tab-close {
    width: 18px;
    height: 18px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-muted);
    font-size: 14px;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.78;
  }

  .tab-close:hover {
    background: var(--surface-hover);
    color: var(--text);
    opacity: 1;
  }

  .tabbar-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }

  .add-tab-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 18px;
    line-height: 1;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    opacity: 0.85;
    transition: background 0.14s ease, opacity 0.14s ease;
  }

  .add-tab-btn:hover {
    background: var(--surface);
    opacity: 1;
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
    background: var(--surface);
  }

  .tab-ctx button.danger {
    color: var(--danger);
  }
</style>
