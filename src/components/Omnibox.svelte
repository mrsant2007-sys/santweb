<script lang="ts">
  import type { OmniboxItem } from "../lib/types";

  let {
    items,
    selectedIndex,
    onSelect,
    onHover,
  }: {
    items: OmniboxItem[];
    selectedIndex: number;
    onSelect: (item: OmniboxItem) => void;
    onHover: (idx: number) => void;
  } = $props();
</script>

{#if items.length > 0}
  <div class="omnibox-panel" role="listbox" aria-label="Saran pencarian lokal">
    {#each items as item, idx (item.id)}
      <button
        type="button"
        class="omni-row"
        class:selected={idx === selectedIndex}
        class:ai-row={item.kind === "ai"}
        role="option"
        aria-selected={idx === selectedIndex}
        onmousedown={(e) => {
          e.preventDefault();
          onSelect(item);
        }}
        onmouseenter={() => onHover(idx)}
      >
        <span class="omni-badge">{item.kind === "ai" ? "✦" : item.kind === "bookmark" ? "★" : item.kind === "history" ? "↺" : "⌕"}</span>
        <span class="omni-main">
          <span class="omni-label">{item.label}</span>
          {#if item.sublabel}
            <span class="omni-sub">{item.sublabel}</span>
          {/if}
        </span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .omnibox-panel {
    position: fixed;
    top: calc(var(--chrome-height) + 4px);
    left: calc(var(--rail-width) + 20px);
    right: 20px;
    max-width: 720px;
    margin: 0 auto;
    padding: 6px;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    box-shadow: var(--shadow-lg);
    backdrop-filter: blur(24px);
    -webkit-backdrop-filter: blur(24px);
    z-index: 60;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .omni-row {
    width: 100%;
    padding: 9px 12px;
    border: none;
    border-radius: 11px;
    background: transparent;
    color: var(--text);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    transition: background 0.12s ease;
  }

  .omni-row:hover,
  .omni-row.selected {
    background: var(--accent-soft);
  }

  .omni-row.ai-row {
    border-top: 1px solid var(--border);
    margin-top: 2px;
    padding-top: 10px;
  }

  .omni-badge {
    width: 22px;
    height: 22px;
    border-radius: 7px;
    background: var(--surface-muted);
    color: var(--accent);
    font-size: 12px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }

  .omni-main {
    min-width: 0;
    flex: 1;
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .omni-label {
    font-size: 13px;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .omni-sub {
    font-size: 11.5px;
    color: var(--text-subtle);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
