<script lang="ts">
  import {
    AI_PROVIDERS,
    SEARCH_ENGINES,
    START_PAGE_URL,
    THEMES,
    extractHost,
    formatTime,
    type BrowserSnapshot,
    type ChatMessage,
    type PanelKind,
    type PrivacySettings,
    type TabMeta,
    type ThemeId,
  } from "../lib/types";

  let {
    panel,
    compactTop = false,
    isMobile = false,
    snapshot,
    activeTab,
    chatMessages,
    aiBusy,
    aiConfigOpen,
    aiProviderDraft,
    aiModelDraft,
    aiKeyDraft,
    onClose,
    onNavigate,
    onSetTheme,
    onSetSearchEngine,
    onUpdatePrivacy,
    onToggleSiteShield,
    onClearBrowsingData,
    onSetHibernationMinutes,
    onHibernateIdleTabs,
    onCreateWorkspace,
    onSwitchWorkspace,
    onDeleteWorkspace,
    onRemoveBookmark,
    onClearHistory,
    onSaveAiConfig,
    onDeleteAiKey,
    onAskAi,
    onAskAiResearch,
    onApproveAction,
    onRejectAction,
    onToggleAiConfig,
    onChangeAiDraft,
    updateStatus = "idle",
    updateVersion = "",
    updateProgress = 0,
    onCheckUpdate,
    onInstallUpdate,
  }: {
    panel: PanelKind;
    compactTop?: boolean;
    isMobile?: boolean;
    snapshot: BrowserSnapshot;
    activeTab: TabMeta | undefined;
    chatMessages: ChatMessage[];
    aiBusy: boolean;
    aiConfigOpen: boolean;
    aiProviderDraft: string;
    aiModelDraft: string;
    aiKeyDraft: string;
    onClose: () => void;
    onNavigate: (url: string) => void;
    onSetTheme: (theme: ThemeId) => void;
    onSetSearchEngine: (engine: string) => void;
    onUpdatePrivacy: (next: PrivacySettings) => void;
    onToggleSiteShield: (host: string) => void;
    onClearBrowsingData: () => void;
    onSetHibernationMinutes: (minutes: number) => void;
    onHibernateIdleTabs: () => void;
    onCreateWorkspace: (name: string) => void;
    onSwitchWorkspace: (id: string) => void;
    onDeleteWorkspace: (id: string) => void;
    onRemoveBookmark: (id: string) => void;
    onClearHistory: () => void;
    onSaveAiConfig: () => void;
    onDeleteAiKey: (provider: string) => void;
    onAskAi: (prompt: string, includeContext: boolean) => void;
    onAskAiResearch: (prompt: string, tabIds: string[]) => void;
    onApproveAction: (actionId: string) => void;
    onRejectAction: (actionId: string) => void;
    onToggleAiConfig: () => void;
    onChangeAiDraft: (field: "provider" | "model" | "key", value: string) => void;
    updateStatus?: "idle" | "checking" | "available" | "downloading" | "uptodate" | "error";
    updateVersion?: string;
    updateProgress?: number;
    onCheckUpdate?: () => void;
    onInstallUpdate?: () => void;
  } = $props();

  let aiMode = $state<"chat" | "research">("chat");
  let promptInput = $state("");
  let includePageContext = $state(true);
  let selectedResearchTabs = $state<string[]>([]);
  let newWorkspaceName = $state("");

  const activeHost = $derived(activeTab ? extractHost(activeTab.url) : "");
  const isHostExempt = $derived(
    !!activeHost &&
      snapshot.privacy.disabled_hosts.some(
        (h) => h.toLowerCase().replace(/^www\./, "") === activeHost,
      ),
  );
  const researchEligibleTabs = $derived(
    snapshot.tabs.filter(
      (t) => !t.is_private && t.url !== START_PAGE_URL && /^https?:\/\//.test(t.url),
    ),
  );
  const hibernatedCount = $derived(
    snapshot.tabs.filter((t) => t.is_hibernated).length,
  );
  const liveWebviewCount = $derived(
    snapshot.tabs.filter((t) => t.url !== START_PAGE_URL && !t.is_hibernated).length,
  );

  function toggleResearchTab(id: string) {
    if (selectedResearchTabs.includes(id)) {
      selectedResearchTabs = selectedResearchTabs.filter((x) => x !== id);
    } else if (selectedResearchTabs.length < 5) {
      selectedResearchTabs = [...selectedResearchTabs, id];
    }
  }

  function submitAi(e: Event) {
    e.preventDefault();
    const text = promptInput.trim();
    if (!text || aiBusy) return;
    if (aiMode === "research") {
      const targets =
        selectedResearchTabs.length > 0
          ? selectedResearchTabs
          : researchEligibleTabs.slice(0, 3).map((t) => t.id);
      onAskAiResearch(text, targets);
    } else {
      onAskAi(text, includePageContext);
    }
    promptInput = "";
  }

  function submitWorkspace(e: Event) {
    e.preventDefault();
    const name = newWorkspaceName.trim();
    if (!name) return;
    onCreateWorkspace(name);
    newWorkspaceName = "";
  }
</script>

{#if panel !== "none"}
  <aside class="sidebar" class:compact-top={compactTop} class:mobile={isMobile} aria-label="Panel Samping SantWeb">
    <header class="side-head">
      <h2>
        {#if panel === "ai"}
          SantWeb AI
        {:else if panel === "privacy"}
          Privacy &amp; Memori
        {:else if panel === "workspaces"}
          Workspaces
        {:else if panel === "bookmarks"}
          Bookmark
        {:else if panel === "history"}
          Riwayat
        {:else}
          Pengaturan &amp; Tema
        {/if}
      </h2>
      <button type="button" class="close-btn" onclick={onClose} aria-label="Tutup panel">×</button>
    </header>

    <div class="side-body">
      {#if panel === "ai"}
        <div class="seg-row">
          <button
            type="button"
            class="seg-btn"
            class:active={aiMode === "chat"}
            onclick={() => (aiMode = "chat")}
          >
            Chat Halaman
          </button>
          <button
            type="button"
            class="seg-btn"
            class:active={aiMode === "research"}
            onclick={() => (aiMode = "research")}
          >
            Riset Multi-Tab
          </button>
          <button
            type="button"
            class="seg-btn icon-only"
            onclick={onToggleAiConfig}
            title="Atur Provider & API Key"
          >
            ⚙
          </button>
        </div>

        {#if aiConfigOpen || !snapshot.ai.has_api_key}
          <div class="card">
            <div class="card-title">Konfigurasi AI (BYOK — Keychain Aman)</div>
            <label class="field">
              <span>Provider</span>
              <select
                value={aiProviderDraft}
                onchange={(e) => onChangeAiDraft("provider", e.currentTarget.value)}
              >
                {#each AI_PROVIDERS as p (p.id)}
                  <option value={p.id}>{p.name}</option>
                {/each}
              </select>
            </label>
            <label class="field">
              <span>Model ID</span>
              <input
                type="text"
                value={aiModelDraft}
                oninput={(e) => onChangeAiDraft("model", e.currentTarget.value)}
                placeholder="gemini-4-hydrogen"
              />
            </label>
            <label class="field">
              <span>API Key ({snapshot.ai.has_api_key ? "Tersimpan" : "Belum diisi"})</span>
              <input
                type="password"
                value={aiKeyDraft}
                oninput={(e) => onChangeAiDraft("key", e.currentTarget.value)}
                placeholder="Tempel API key di sini..."
              />
            </label>
            <div class="btn-row">
              <button type="button" class="primary-btn" onclick={onSaveAiConfig}>Simpan</button>
              {#if snapshot.ai.has_api_key}
                <button
                  type="button"
                  class="ghost-btn danger"
                  onclick={() => onDeleteAiKey(aiProviderDraft)}
                >
                  Hapus Key
                </button>
              {/if}
            </div>
          </div>
        {/if}

        {#if aiMode === "research"}
          <div class="card">
            <div class="card-title">Pilih hingga 5 tab untuk disintesis</div>
            {#if researchEligibleTabs.length === 0}
              <p class="muted">Buka halaman web di tab non-privat terlebih dahulu.</p>
            {:else}
              <div class="check-list">
                {#each researchEligibleTabs as t (t.id)}
                  <label class="check-row">
                    <input
                      type="checkbox"
                      checked={selectedResearchTabs.includes(t.id)}
                      onchange={() => toggleResearchTab(t.id)}
                    />
                    <span class="truncate">{t.title}</span>
                  </label>
                {/each}
              </div>
            {/if}
          </div>
        {:else}
          <label class="check-row compact">
            <input type="checkbox" bind:checked={includePageContext} />
            <span>Sertakan konteks halaman aktif (opt-in)</span>
          </label>
        {/if}

        {#if snapshot.pending_actions.length > 0}
          <div class="card warn-card">
            <div class="card-title">Persetujuan Aksi AI</div>
            {#each snapshot.pending_actions as act (act.id)}
              <div class="action-item">
                <span>{act.description}</span>
                <div class="btn-row">
                  <button type="button" class="primary-btn sm" onclick={() => onApproveAction(act.id)}>
                    Izinkan
                  </button>
                  <button type="button" class="ghost-btn sm" onclick={() => onRejectAction(act.id)}>
                    Tolak
                  </button>
                </div>
              </div>
            {/each}
          </div>
        {/if}

        <div class="chat-feed">
          {#if chatMessages.length === 0}
            <div class="empty-hint">
              Ringkas halaman, bandingkan hingga 5 tab riset, atau minta AI membuka tautan dengan persetujuanmu.
            </div>
          {:else}
            {#each chatMessages as msg (msg.id)}
              <div class="bubble" class:user={msg.role === "user"} class:error={msg.role === "error"}>
                {#if msg.contextUrl}
                  <div class="bubble-ctx">Konteks: {msg.contextUrl}</div>
                {/if}
                <div class="bubble-text">{msg.text}</div>
              </div>
            {/each}
          {/if}
        </div>

        <form class="chat-form" onsubmit={submitAi}>
          <input
            type="text"
            bind:value={promptInput}
            placeholder={aiMode === "research" ? "Bandingkan atau sintesis tab terpilih..." : "Tanya SantWeb AI..."}
            disabled={aiBusy}
          />
          <button type="submit" class="primary-btn" disabled={aiBusy}>
            {aiBusy ? "..." : "Kirim"}
          </button>
        </form>

      {:else if panel === "privacy"}
        <div class="stat-grid">
          <div class="stat-card">
            <span class="stat-num">{liveWebviewCount} / 12</span>
            <span class="stat-lbl">WebView Aktif</span>
          </div>
          <div class="stat-card">
            <span class="stat-num">{hibernatedCount}</span>
            <span class="stat-lbl">Tab Hibernasi</span>
          </div>
        </div>
        <div class="stat-card">
          <span class="stat-num">{snapshot.total_blocked}</span>
          <span class="stat-lbl">Total Iklan &amp; Pelacak Diblokir</span>
        </div>

        {#if activeHost}
          <div class="card">
            <div class="card-title">Per-Site Shield: {activeHost}</div>
            <p class="muted">
              {isHostExempt
                ? "Shield sedang dijeda khusus untuk situs ini."
                : "Proteksi iklan & pelacak aktif penuh untuk situs ini."}
            </p>
            <button
              type="button"
              class="primary-btn"
              onclick={() => onToggleSiteShield(activeHost)}
            >
              {isHostExempt ? "Aktifkan Shield di Situs Ini" : "Jeda Shield di Situs Ini"}
            </button>
          </div>
        {/if}

        <div class="card">
          <div class="card-title">Proteksi Global</div>
          <label class="toggle-row">
            <span>Blokir Iklan (termasuk YouTube)</span>
            <input
              type="checkbox"
              checked={snapshot.privacy.ad_blocker_enabled}
              onchange={(e) =>
                onUpdatePrivacy({
                  ...snapshot.privacy,
                  ad_blocker_enabled: e.currentTarget.checked,
                })}
            />
          </label>
          <label class="toggle-row">
            <span>Proteksi Pelacak + GPC/DNT</span>
            <input
              type="checkbox"
              checked={snapshot.privacy.tracker_protection_enabled}
              onchange={(e) =>
                onUpdatePrivacy({
                  ...snapshot.privacy,
                  tracker_protection_enabled: e.currentTarget.checked,
                })}
            />
          </label>
          <label class="toggle-row">
            <span>Isolasi Cookie Pihak Ketiga</span>
            <input
              type="checkbox"
              checked={snapshot.privacy.block_third_party_cookies}
              onchange={(e) =>
                onUpdatePrivacy({
                  ...snapshot.privacy,
                  block_third_party_cookies: e.currentTarget.checked,
                })}
            />
          </label>
          <label class="toggle-row">
            <span>Mode HTTPS-Only</span>
            <input
              type="checkbox"
              checked={snapshot.privacy.https_only}
              onchange={(e) =>
                onUpdatePrivacy({
                  ...snapshot.privacy,
                  https_only: e.currentTarget.checked,
                })}
            />
          </label>
        </div>

        <div class="card">
          <div class="card-title">Penghemat Memori (Tab Hibernation)</div>
          <label class="field">
            <span>Hibernasi otomatis tab idle</span>
            <select
              value={String(snapshot.hibernation_minutes)}
              onchange={(e) => onSetHibernationMinutes(Number(e.currentTarget.value))}
            >
              <option value="1">Setelah 1 menit (Ultra-Ringan)</option>
              <option value="3">Setelah 3 menit (Rekomendasi)</option>
              <option value="5">Setelah 5 menit</option>
              <option value="15">Setelah 15 menit</option>
              <option value="30">Setelah 30 menit</option>
              <option value="0">Nonaktif</option>
            </select>
          </label>
          <button type="button" class="ghost-btn" onclick={onHibernateIdleTabs}>
            Hibernasi Tab Idle Sekarang
          </button>
        </div>

        <button type="button" class="ghost-btn danger" onclick={onClearBrowsingData}>
          Hapus Cookies, Cache &amp; Data Situs
        </button>

      {:else if panel === "workspaces"}
        <div class="card">
          <div class="card-title">Daftar Workspace</div>
          <div class="list-stack">
            {#each snapshot.workspaces as ws (ws.id)}
              {@const count = snapshot.tabs.filter((t) => t.workspace_id === ws.id).length}
              <div class="list-row" class:active={ws.id === snapshot.active_workspace_id}>
                <button
                  type="button"
                  class="row-main"
                  onclick={() => onSwitchWorkspace(ws.id)}
                >
                  <span class="row-title">{ws.name}</span>
                  <span class="row-sub">{count} tab</span>
                </button>
                {#if ws.id !== "ws-default"}
                  <button
                    type="button"
                    class="mini-del"
                    onclick={() => onDeleteWorkspace(ws.id)}
                    title="Hapus workspace"
                  >
                    ×
                  </button>
                {/if}
              </div>
            {/each}
          </div>
        </div>

        <form class="card" onsubmit={submitWorkspace}>
          <div class="card-title">Buat Workspace Baru</div>
          <input
            type="text"
            bind:value={newWorkspaceName}
            placeholder="Misal: Kerja, Belajar, Belanja..."
            maxlength="28"
          />
          <button type="submit" class="primary-btn">Tambah Workspace</button>
        </form>

      {:else if panel === "bookmarks"}
        {#if snapshot.bookmarks.length === 0}
          <div class="empty-hint">Belum ada bookmark. Klik ikon ★ di address bar untuk menyimpan halaman.</div>
        {:else}
          <div class="list-stack">
            {#each snapshot.bookmarks as bm (bm.id)}
              <div class="list-row">
                <button type="button" class="row-main" onclick={() => onNavigate(bm.url)}>
                  <span class="row-title">{bm.title}</span>
                  <span class="row-sub">{bm.url}</span>
                </button>
                <button
                  type="button"
                  class="mini-del"
                  onclick={() => onRemoveBookmark(bm.id)}
                  title="Hapus bookmark"
                >
                  ×
                </button>
              </div>
            {/each}
          </div>
        {/if}

      {:else if panel === "history"}
        {#if snapshot.history.length > 0}
          <button type="button" class="ghost-btn danger" onclick={onClearHistory}>
            Bersihkan Semua Riwayat
          </button>
        {/if}
        {#if snapshot.history.length === 0}
          <div class="empty-hint">Riwayat jelajah masih kosong.</div>
        {:else}
          <div class="list-stack">
            {#each snapshot.history as item (item.id)}
              <div class="list-row">
                <button type="button" class="row-main" onclick={() => onNavigate(item.url)}>
                  <span class="row-title">{item.title}</span>
                  <span class="row-sub">{formatTime(item.visited_at)} · {item.url}</span>
                </button>
              </div>
            {/each}
          </div>
        {/if}

      {:else if panel === "settings"}
        <div class="card">
          <div class="card-title">Tema Visual SantWeb (6 Tema)</div>
          <div class="theme-list">
            {#each THEMES as t (t.id)}
              <button
                type="button"
                class="theme-card"
                class:active={snapshot.theme === t.id}
                onclick={() => onSetTheme(t.id)}
              >
                <span class="theme-swatch" style={`background:${t.swatch};`}></span>
                <span class="theme-meta">
                  <strong>{t.name}</strong>
                  <small>{t.subtitle}</small>
                </span>
              </button>
            {/each}
          </div>
        </div>

        <div class="card">
          <div class="card-title">Pembaruan Aplikasi (Auto-Update)</div>
          <p class="muted">
            {#if updateStatus === "checking"}
              Mengecek pembaruan terbaru di GitHub Releases...
            {:else if updateStatus === "available"}
              SantWeb v{updateVersion} tersedia dan siap dipasang otomatis.
            {:else if updateStatus === "downloading"}
              Mengunduh &amp; memasang pembaruan{updateProgress > 0 ? ` (${updateProgress}%)` : "..."} — aplikasi akan restart otomatis.
            {:else if updateStatus === "uptodate"}
              SantWeb sudah menggunakan versi terbaru.
            {:else if updateStatus === "error"}
              Belum ada rilis pembaruan atau koneksi offline.
            {:else}
              Auto-Update aktif untuk macOS &amp; Windows (GitHub Releases).
            {/if}
          </p>
          {#if updateStatus === "available" && onInstallUpdate}
            <button type="button" class="primary-btn" onclick={onInstallUpdate}>
              Download &amp; Pasang v{updateVersion}
            </button>
          {:else if onCheckUpdate}
            <button
              type="button"
              class="ghost-btn"
              disabled={updateStatus === "checking" || updateStatus === "downloading"}
              onclick={onCheckUpdate}
            >
              {updateStatus === "checking" ? "Mengecek..." : "Cek Update Sekarang"}
            </button>
          {/if}
        </div>

        <div class="card">
          <div class="card-title">Mesin Pencari Default</div>
          <div class="list-stack">
            {#each SEARCH_ENGINES as eng (eng.id)}
              <button
                type="button"
                class="list-row engine-btn"
                class:active={snapshot.search_engine === eng.id}
                onclick={() => onSetSearchEngine(eng.id)}
              >
                <span class="row-main">
                  <span class="row-title">{eng.name}</span>
                  <span class="row-sub">{eng.desc}</span>
                </span>
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  </aside>
{/if}

<style>
  .sidebar {
    position: fixed;
    top: var(--chrome-height);
    right: 0;
    bottom: 0;
    width: min(var(--sidebar-width), 42vw);
    min-width: 280px;
    background: var(--sidebar-bg);
    border-left: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    z-index: 30;
  }

  .sidebar.compact-top {
    top: var(--tabbar-height);
  }

  .sidebar.mobile {
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    width: 100%;
    min-width: 0;
    border-left: none;
    z-index: 95;
    padding-top: max(env(safe-area-inset-top, 0px), 12px);
    padding-bottom: max(env(safe-area-inset-bottom, 0px), 12px);
  }

  .sidebar.mobile input,
  .sidebar.mobile select {
    font-size: 16px;
  }

  .side-head {
    height: 46px;
    padding: 0 14px;
    border-bottom: 1px solid var(--border);
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .side-head h2 {
    font-size: 14px;
    font-weight: 700;
  }

  .close-btn {
    width: 26px;
    height: 26px;
    border-radius: 8px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-muted);
    font-size: 16px;
  }

  .side-body {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .card {
    padding: 12px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    gap: 9px;
  }

  .warn-card {
    border-color: var(--warn);
    background: var(--warn-soft);
  }

  .card-title {
    font-size: 12px;
    font-weight: 700;
    color: var(--text);
  }

  .muted {
    font-size: 12px;
    color: var(--text-muted);
    line-height: 1.45;
  }

  .seg-row {
    display: flex;
    gap: 6px;
  }

  .seg-btn {
    flex: 1;
    padding: 7px 10px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text-muted);
    font-size: 12px;
    font-weight: 600;
  }

  .seg-btn.icon-only {
    flex: 0 0 34px;
    padding: 7px 0;
  }

  .seg-btn.active {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--text);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: 4px;
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .field input,
  .field select,
  .card > input,
  .chat-form input {
    width: 100%;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid var(--border-strong);
    background: var(--surface-strong);
    color: var(--text);
    font-size: 12.5px;
    outline: none;
  }

  .toggle-row,
  .check-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    font-size: 12.5px;
    cursor: pointer;
  }

  .check-row {
    justify-content: flex-start;
  }

  .check-row.compact {
    font-size: 12px;
    color: var(--text-muted);
  }

  .check-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .truncate {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .btn-row {
    display: flex;
    gap: 6px;
  }

  .primary-btn,
  .ghost-btn {
    padding: 8px 12px;
    border-radius: 10px;
    font-size: 12.5px;
    font-weight: 600;
    border: 1px solid transparent;
  }

  .primary-btn {
    background: var(--accent);
    color: var(--accent-text);
  }

  .ghost-btn {
    background: var(--surface-muted);
    border-color: var(--border);
    color: var(--text);
  }

  .ghost-btn.danger {
    color: var(--danger);
    border-color: var(--danger-soft);
  }

  .primary-btn.sm,
  .ghost-btn.sm {
    padding: 5px 9px;
    font-size: 11.5px;
  }

  .stat-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }

  .stat-card {
    padding: 12px;
    border-radius: 14px;
    border: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .stat-num {
    font-size: 22px;
    font-weight: 700;
    color: var(--accent);
  }

  .stat-lbl {
    font-size: 11.5px;
    color: var(--text-muted);
  }

  .chat-feed {
    flex: 1;
    min-height: 140px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .bubble {
    padding: 10px 12px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface);
    font-size: 12.5px;
    line-height: 1.5;
    white-space: pre-wrap;
    user-select: text;
  }

  .bubble.user {
    background: var(--accent-soft);
    border-color: var(--accent);
    align-self: flex-end;
    max-width: 92%;
  }

  .bubble.error {
    background: var(--danger-soft);
    border-color: var(--danger);
    color: var(--danger);
  }

  .bubble-ctx {
    font-size: 10.5px;
    color: var(--text-subtle);
    margin-bottom: 4px;
  }

  .chat-form {
    display: flex;
    gap: 6px;
    margin-top: auto;
  }

  .action-item {
    display: flex;
    flex-direction: column;
    gap: 6px;
    font-size: 12px;
  }

  .list-stack {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .list-row {
    width: 100%;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: var(--surface-muted);
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
  }

  .list-row.active {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .engine-btn {
    cursor: pointer;
  }

  .row-main {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
    text-align: left;
  }

  .row-title {
    font-size: 12.5px;
    font-weight: 600;
    color: var(--text);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .row-sub {
    font-size: 11px;
    color: var(--text-subtle);
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .mini-del {
    width: 22px;
    height: 22px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: var(--text-subtle);
    font-size: 15px;
  }

  .mini-del:hover {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .theme-list {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .theme-card {
    width: 100%;
    padding: 9px 10px;
    border-radius: 12px;
    border: 1px solid var(--border);
    background: var(--surface-muted);
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
  }

  .theme-card.active {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .theme-swatch {
    width: 28px;
    height: 28px;
    border-radius: 9px;
    border: 1px solid rgba(255, 255, 255, 0.45);
    flex-shrink: 0;
  }

  .theme-meta {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .theme-meta strong {
    font-size: 13px;
  }

  .theme-meta small {
    font-size: 11px;
    color: var(--text-muted);
  }

  .empty-hint {
    padding: 20px 12px;
    text-align: center;
    color: var(--text-subtle);
    font-size: 12.5px;
    line-height: 1.5;
  }
</style>
