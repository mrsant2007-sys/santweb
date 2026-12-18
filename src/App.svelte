<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { check, type Update } from "@tauri-apps/plugin-updater";
  import { relaunch } from "@tauri-apps/plugin-process";
  import StartPage from "./StartPage.svelte";
  import MobileShell from "./components/MobileShell.svelte";
  import TabBar from "./components/TabBar.svelte";
  import Omnibox from "./components/Omnibox.svelte";
  import CommandPalette from "./components/CommandPalette.svelte";
  import SidebarPanel from "./components/SidebarPanel.svelte";
  import {
    AI_PROVIDERS,
    SEARCH_ENGINES,
    START_PAGE_URL,
    THEMES,
    extractHost,
    type AiReply,
    type BrowserSnapshot,
    type ChatMessage,
    type OmniboxItem,
    type PanelKind,
    type PrivacySettings,
    type ThemeId,
  } from "./lib/types";

  let platform = $state("macos");
  let snapshot = $state<BrowserSnapshot>({
    tabs: [
      {
        id: "tab-1",
        url: START_PAGE_URL,
        title: "New Tab",
        is_loading: false,
        is_secure: true,
        is_private: false,
        is_pinned: false,
        workspace_id: "ws-default",
        last_active_at: Date.now(),
        blocked_count: 0,
      },
    ],
    active_tab_id: "tab-1",
    workspaces: [
      { id: "ws-default", name: "Umum", icon: "home" },
      { id: "ws-riset", name: "Riset", icon: "spark" },
    ],
    active_workspace_id: "ws-default",
    closed_tabs_count: 0,
    history: [],
    bookmarks: [],
    search_engine: "duckduckgo",
    theme: "azure",
    privacy: {
      ad_blocker_enabled: true,
      tracker_protection_enabled: true,
      block_third_party_cookies: true,
      https_only: false,
      data_saver_enabled: false,
      news_feed_enabled: false,
      disabled_hosts: [],
    },
    total_blocked: 0,
    ai: {
      provider: "gemini",
      model: "gemini-4-hydrogen",
      has_api_key: false,
    },
    pending_actions: [],
  });

  let activePanel = $state<PanelKind>("none");
  let paletteOpen = $state(false);
  let addressInput = $state("");
  let addressFocused = $state(false);
  let addressEl = $state<HTMLInputElement | null>(null);
  let omniboxIndex = $state(0);
  let recentSearches = $state<string[]>([]);

  let chatMessages = $state<ChatMessage[]>([]);
  let aiBusy = $state(false);
  let aiConfigOpen = $state(false);
  let aiProviderDraft = $state("gemini");
  let aiModelDraft = $state("gemini-4-hydrogen");
  let aiKeyDraft = $state("");

  let toastText = $state("");
  let toastTimer: ReturnType<typeof setTimeout> | null = null;
  let dismissedPhishingUrl = $state("");
  let pendingPermPrompt = $state<{
    host: string;
    permission: "camera" | "microphone" | "screen";
  } | null>(null);

  let updateStatus = $state<"idle" | "checking" | "available" | "downloading" | "uptodate" | "error">("idle");
  let updateVersion = $state("");
  let updateProgress = $state(0);
  let updateBannerDismissed = $state(false);
  let pendingUpdate: Update | null = null;

  let viewportWidth = $state(typeof window !== "undefined" ? window.innerWidth : 1280);
  const isMac = $derived(platform === "macos");
  const isWindows = $derived(platform === "windows");
  const isMobile = $derived(
    platform === "ios" || platform === "android" || viewportWidth <= 640,
  );
  const activeWorkspace = $derived(
    snapshot.workspaces.find((w) => w.id === snapshot.active_workspace_id) ??
      snapshot.workspaces[0],
  );
  const workspaceTabs = $derived(
    snapshot.tabs.filter((t) => t.workspace_id === snapshot.active_workspace_id),
  );
  const activeTab = $derived(
    snapshot.tabs.find((t) => t.id === snapshot.active_tab_id) ??
      workspaceTabs[0] ??
      snapshot.tabs[0],
  );
  const isStartPage = $derived(
    !activeTab || activeTab.url === START_PAGE_URL,
  );
  const isBookmarked = $derived(
    !!activeTab &&
      activeTab.url !== START_PAGE_URL &&
      snapshot.bookmarks.some((b) => b.url === activeTab.url),
  );
  const activeEngineMeta = $derived(
    SEARCH_ENGINES.find((e) => e.id === snapshot.search_engine) ?? SEARCH_ENGINES[0],
  );
  const activeHost = $derived(activeTab ? extractHost(activeTab.url) : "");
  const isSiteShieldPaused = $derived(
    !!activeHost &&
      snapshot.privacy.disabled_hosts.some(
        (h) => h.toLowerCase().replace(/^www\./, "") === activeHost,
      ),
  );
  const liveTabsCount = $derived(
    snapshot.tabs.filter((t) => t.url !== START_PAGE_URL).length,
  );

  const omniboxItems = $derived.by<OmniboxItem[]>(() => {
    if (!addressFocused) return [];
    const q = addressInput.trim();
    const qLower = q.toLowerCase();
    const out: OmniboxItem[] = [];

    if (q) {
      out.push({
        id: "search-direct",
        kind: "search",
        label: q,
        sublabel: `Cari dengan ${activeEngineMeta.name}`,
        value: q,
      });
    }

    for (const term of recentSearches) {
      if (!qLower || term.toLowerCase().includes(qLower)) {
        if (term.toLowerCase() !== qLower) {
          out.push({
            id: `recent-${term}`,
            kind: "recent",
            label: term,
            sublabel: "Pencarian terakhir",
            value: term,
          });
        }
      }
      if (out.length >= 4) break;
    }

    for (const bm of snapshot.bookmarks) {
      if (
        !qLower ||
        bm.title.toLowerCase().includes(qLower) ||
        bm.url.toLowerCase().includes(qLower)
      ) {
        out.push({
          id: `bm-${bm.id}`,
          kind: "bookmark",
          label: bm.title,
          sublabel: bm.url,
          value: bm.url,
        });
      }
      if (out.length >= 7) break;
    }

    for (const h of snapshot.history) {
      if (
        (!qLower ||
          h.title.toLowerCase().includes(qLower) ||
          h.url.toLowerCase().includes(qLower)) &&
        !out.some((x) => x.value === h.url)
      ) {
        out.push({
          id: `hist-${h.id}`,
          kind: "history",
          label: h.title,
          sublabel: h.url,
          value: h.url,
        });
      }
      if (out.length >= 9) break;
    }

    if (q) {
      out.push({
        id: "ask-ai",
        kind: "ai",
        label: q,
        sublabel: "Tanyakan pada SantWeb AI",
        value: q,
      });
    }

    return out;
  });

  function showToast(msg: string) {
    toastText = msg;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toastText = "";
    }, 3200);
  }

  function applySnapshot(next: BrowserSnapshot) {
    snapshot = next;
    aiProviderDraft = next.ai.provider;
    aiModelDraft = next.ai.model;
    if (!addressFocused) {
      const current = next.tabs.find((t) => t.id === next.active_tab_id);
      addressInput = !current || current.url === START_PAGE_URL ? "" : current.url;
    }
  }

  $effect(() => {
    document.documentElement.dataset.theme = snapshot.theme || "azure";
  });

  $effect(() => {
    if (isMobile) return;
    const height =
      addressFocused && omniboxItems.length > 0
        ? Math.min(omniboxItems.length * 44 + 24, 380)
        : 0;
    void invoke("set_omnibox_height", { height }).catch(() => {});
  });

  async function syncPanel(next: PanelKind) {
    activePanel = next;
    try {
      await invoke("set_panel_open", { open: next !== "none" });
    } catch {
      // ignore in browser preview
    }
  }

  function togglePanel(target: PanelKind) {
    void syncPanel(activePanel === target ? "none" : target);
  }

  function cycleTheme() {
    const idx = THEMES.findIndex((t) => t.id === snapshot.theme);
    const next = THEMES[(idx + 1) % THEMES.length];
    void setTheme(next.id);
    showToast(`Tema: ${next.name}`);
  }

  async function navigate(raw: string) {
    const trimmed = raw.trim();
    if (!trimmed) return;
    addressFocused = false;
    addressEl?.blur();
    if (!trimmed.includes("://") && trimmed.includes(" ")) {
      recentSearches = [
        trimmed,
        ...recentSearches.filter((x) => x.toLowerCase() !== trimmed.toLowerCase()),
      ].slice(0, 8);
    }
    try {
      const next = await invoke<BrowserSnapshot>("navigate_to", { rawInput: trimmed });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function goHome() {
    try {
      const next = await invoke<BrowserSnapshot>("go_home");
      applySnapshot(next);
    } catch {
      // Fallback if running against an older native binary
      await createTab(false);
    }
  }

  async function createTab(isPrivate = false) {
    try {
      const next = await invoke<BrowserSnapshot>("create_tab", {
        url: null,
        isPrivate,
      });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function switchTab(tabId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("switch_tab", { tabId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function closeTab(tabId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("close_tab", { tabId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function reorderTabs(fromId: string, toId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("reorder_tabs", { fromId, toId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function pinTab(tabId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("pin_tab", { tabId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function duplicateTab(tabId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("duplicate_tab", { tabId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }


  async function reopenClosedTab() {
    try {
      const next = await invoke<BrowserSnapshot>("reopen_closed_tab");
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function setTheme(theme: ThemeId) {
    snapshot = { ...snapshot, theme };
    try {
      const next = await invoke<BrowserSnapshot>("set_theme", { theme });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function setSearchEngine(engine: string) {
    try {
      const next = await invoke<BrowserSnapshot>("set_search_engine", { engine });
      applySnapshot(next);
      showToast("Mesin pencari diperbarui.");
    } catch (err) {
      showToast(String(err));
    }
  }

  async function updatePrivacy(privacy: PrivacySettings) {
    try {
      const next = await invoke<BrowserSnapshot>("update_privacy_settings", { privacy });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function toggleSiteShield(host: string) {
    try {
      const next = await invoke<BrowserSnapshot>("toggle_site_shield", { host });
      applySnapshot(next);
      showToast(`Status Shield untuk ${host} diperbarui.`);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function toggleSensitiveHost(host: string) {
    try {
      const next = await invoke<BrowserSnapshot>("toggle_sensitive_host", { host });
      applySnapshot(next);
      showToast(`Status sensitif AI untuk ${host} diperbarui.`);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function toggleAiAllowedHost(host: string) {
    try {
      const next = await invoke<BrowserSnapshot>("toggle_ai_allowed_host", { host });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  function openPermissionPrompt(host: string, permission: "camera" | "microphone" | "screen") {
    pendingPermPrompt = { host, permission };
  }

  async function submitPermissionDecision(decision: "deny" | "allow_once" | "allow_site") {
    if (!pendingPermPrompt) return;
    const req = pendingPermPrompt;
    pendingPermPrompt = null;
    try {
      const next = await invoke<BrowserSnapshot>("request_site_permission", {
        host: req.host,
        permission: req.permission,
        decision,
      });
      applySnapshot(next);
      showToast(
        decision === "deny"
          ? `Izin ${req.permission} ditolak untuk ${req.host}.`
          : `Izin ${req.permission} diproses untuk ${req.host}.`,
      );
    } catch (err) {
      showToast(String(err));
    }
  }

  async function importChromeBookmarks() {
    try {
      const [added, next] = await invoke<[number, BrowserSnapshot]>("import_chrome_bookmarks");
      applySnapshot(next);
      showToast(
        added > 0
          ? `${added} bookmark berhasil diimpor dari Chrome.`
          : "Semua bookmark Chrome sudah ada di SantWeb.",
      );
    } catch (err) {
      showToast(String(err));
    }
  }

  async function clearBrowsingData() {
    try {
      const msg = await invoke<string>("clear_browsing_data");
      showToast(msg);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function createWorkspace(name: string) {
    try {
      const next = await invoke<BrowserSnapshot>("create_workspace", { name, icon: null });
      applySnapshot(next);
      showToast(`Workspace "${name}" dibuat.`);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function switchWorkspace(workspaceId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("switch_workspace", { workspaceId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function deleteWorkspace(workspaceId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("delete_workspace", { workspaceId });
      applySnapshot(next);
      showToast("Workspace dihapus.");
    } catch (err) {
      showToast(String(err));
    }
  }

  async function toggleBookmark() {
    try {
      const next = await invoke<BrowserSnapshot>("toggle_bookmark");
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function removeBookmark(id: string) {
    try {
      const next = await invoke<BrowserSnapshot>("remove_bookmark", { id });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function clearHistory() {
    try {
      const next = await invoke<BrowserSnapshot>("clear_history");
      applySnapshot(next);
      showToast("Riwayat dibersihkan.");
    } catch (err) {
      showToast(String(err));
    }
  }

  function handleChangeAiDraft(field: "provider" | "model" | "key", value: string) {
    if (field === "provider") {
      aiProviderDraft = value;
      const found = AI_PROVIDERS.find((p) => p.id === value);
      if (found) aiModelDraft = found.defaultModel;
    } else if (field === "model") {
      aiModelDraft = value;
    } else {
      aiKeyDraft = value;
    }
  }

  async function saveAiConfig() {
    try {
      const next = await invoke<BrowserSnapshot>("save_ai_config", {
        provider: aiProviderDraft,
        model: aiModelDraft,
        apiKey: aiKeyDraft.trim() ? aiKeyDraft.trim() : null,
      });
      aiKeyDraft = "";
      aiConfigOpen = false;
      applySnapshot(next);
      showToast("Konfigurasi AI tersimpan aman.");
    } catch (err) {
      showToast(String(err));
    }
  }

  async function deleteAiKey(provider: string) {
    try {
      const next = await invoke<BrowserSnapshot>("delete_ai_key", { provider });
      applySnapshot(next);
      showToast("API key dihapus.");
    } catch (err) {
      showToast(String(err));
    }
  }

  async function askAi(prompt: string, includePageContext: boolean) {
    const idBase = Date.now();
    chatMessages = [...chatMessages, { id: `u-${idBase}`, role: "user", text: prompt }];
    aiBusy = true;
    try {
      const reply = await invoke<AiReply>("ask_ai_agent", {
        prompt,
        includePageContext,
      });
      chatMessages = [
        ...chatMessages,
        {
          id: `a-${Date.now()}`,
          role: "assistant",
          text: reply.answer,
          contextUrl: reply.used_context_url,
        },
      ];
    } catch (err) {
      chatMessages = [
        ...chatMessages,
        { id: `e-${Date.now()}`, role: "error", text: String(err) },
      ];
    } finally {
      aiBusy = false;
    }
  }

  async function askAiResearch(prompt: string, tabIds: string[]) {
    const idBase = Date.now();
    chatMessages = [
      ...chatMessages,
      { id: `u-${idBase}`, role: "user", text: `[Riset ${tabIds.length} tab] ${prompt}` },
    ];
    aiBusy = true;
    try {
      const reply = await invoke<AiReply>("ask_ai_research", { prompt, tabIds });
      chatMessages = [
        ...chatMessages,
        {
          id: `a-${Date.now()}`,
          role: "assistant",
          text: reply.answer,
          contextUrl: reply.used_context_url,
        },
      ];
    } catch (err) {
      chatMessages = [
        ...chatMessages,
        { id: `e-${Date.now()}`, role: "error", text: String(err) },
      ];
    } finally {
      aiBusy = false;
    }
  }

  async function approveAiAction(actionId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("approve_ai_action", { actionId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  async function rejectAiAction(actionId: string) {
    try {
      const next = await invoke<BrowserSnapshot>("reject_ai_action", { actionId });
      applySnapshot(next);
    } catch (err) {
      showToast(String(err));
    }
  }

  function handleOmniboxSelect(item: OmniboxItem) {
    if (item.kind === "ai") {
      addressFocused = false;
      void syncPanel("ai");
      void askAi(item.value, false);
    } else {
      void navigate(item.value);
    }
  }

  function handleAddressKeyDown(e: KeyboardEvent) {
    if (e.key === "ArrowDown" && omniboxItems.length > 0) {
      e.preventDefault();
      omniboxIndex = (omniboxIndex + 1) % omniboxItems.length;
    } else if (e.key === "ArrowUp" && omniboxItems.length > 0) {
      e.preventDefault();
      omniboxIndex = (omniboxIndex - 1 + omniboxItems.length) % omniboxItems.length;
    } else if (e.key === "Escape") {
      addressFocused = false;
      addressEl?.blur();
    } else if (e.key === "Enter") {
      e.preventDefault();
      const chosen = omniboxItems[omniboxIndex];
      if (chosen && addressInput.trim()) {
        handleOmniboxSelect(chosen);
      } else {
        void navigate(addressInput);
      }
    }
  }

  function handleGlobalKeyDown(e: KeyboardEvent) {
    if (isWindows) {
      if (e.key === "F5") {
        e.preventDefault();
        void invoke("reload_page").catch(() => {});
        return;
      }
      if (e.altKey && e.key === "ArrowLeft") {
        e.preventDefault();
        void invoke("go_back").catch(() => {});
        return;
      }
      if (e.altKey && e.key === "ArrowRight") {
        e.preventDefault();
        void invoke("go_forward").catch(() => {});
        return;
      }
    }
    const mod = isMac ? e.metaKey : e.ctrlKey;
    if (!mod) return;
    const key = e.key.toLowerCase();

    if (key === "k") {
      e.preventDefault();
      paletteOpen = !paletteOpen;
    } else if (key === "l") {
      e.preventDefault();
      addressEl?.focus();
      addressEl?.select();
    } else if (key === "t" && e.shiftKey) {
      e.preventDefault();
      void reopenClosedTab();
    } else if (key === "t") {
      e.preventDefault();
      void createTab(false);
    } else if (key === "n" && e.shiftKey) {
      e.preventDefault();
      void createTab(true);
    } else if (key === "w" && activeTab) {
      e.preventDefault();
      void closeTab(activeTab.id);
    } else if (key === "r") {
      e.preventDefault();
      void invoke("reload_page").catch(() => {});
    } else if (key === "[") {
      e.preventDefault();
      void invoke("go_back").catch(() => {});
    } else if (key === "]") {
      e.preventDefault();
      void invoke("go_forward").catch(() => {});
    } else if (/^[1-9]$/.test(key)) {
      const idx = Number(key) - 1;
      const target = workspaceTabs[idx];
      if (target) {
        e.preventDefault();
        void switchTab(target.id);
      }
    }
  }

  async function checkForUpdates(silent = false) {
    if (isMobile) return;
    updateStatus = "checking";
    try {
      const found = await check();
      if (found) {
        pendingUpdate = found;
        updateVersion = found.version;
        updateStatus = "available";
        updateBannerDismissed = false;
        if (!silent) showToast(`SantWeb v${found.version} tersedia!`);
      } else {
        pendingUpdate = null;
        updateStatus = "uptodate";
        if (!silent) showToast("SantWeb sudah versi terbaru.");
      }
    } catch {
      updateStatus = silent ? "idle" : "error";
      if (!silent) showToast("Belum ada rilis pembaruan atau sedang offline.");
    }
  }

  async function installPendingUpdate() {
    if (!pendingUpdate || updateStatus === "downloading") return;
    updateStatus = "downloading";
    updateProgress = 0;
    let downloaded = 0;
    let total = 0;
    try {
      await pendingUpdate.downloadAndInstall((event) => {
        if (event.event === "Started") {
          total = event.data.contentLength ?? 0;
        } else if (event.event === "Progress") {
          downloaded += event.data.chunkLength;
          if (total > 0) {
            updateProgress = Math.min(99, Math.round((downloaded / total) * 100));
          }
        } else if (event.event === "Finished") {
          updateProgress = 100;
        }
      });
      await relaunch();
    } catch (err) {
      updateStatus = "available";
      showToast(`Gagal memasang update: ${String(err)}`);
    }
  }

  onMount(() => {
    let unlisten: (() => void) | null = null;

    void (async () => {
      try {
        platform = await invoke<string>("get_platform");
      } catch {
        platform = "macos";
      }
      try {
        const initial = await invoke<BrowserSnapshot>("get_browser_state");
        applySnapshot(initial);
      } catch {
        // fallback for dev preview without Tauri runtime
      }
      try {
        unlisten = await listen<BrowserSnapshot>("browser://state", (ev) => {
          applySnapshot(ev.payload);
        });
      } catch {
        // ignore outside Tauri
      }
    })();

    // Silently check for desktop updates 3.5s after startup
    const updateTimer = setTimeout(() => {
      void checkForUpdates(true);
    }, 3500);

    return () => {
      clearTimeout(updateTimer);
      if (unlisten) unlisten();
    };
  });
</script>

<svelte:window onkeydown={handleGlobalKeyDown} bind:innerWidth={viewportWidth} />

<div class="shell" class:mobile={isMobile}>
  {#if isMobile}
    <MobileShell
      {platform}
      {snapshot}
      tabs={workspaceTabs}
      {activeTab}
      {isStartPage}
      {isBookmarked}
      onNavigate={navigate}
      onCreateTab={createTab}
      onSwitchTab={switchTab}
      onCloseTab={closeTab}
      onGoHome={goHome}
      onBack={() => invoke("go_back").catch(() => {})}
      onForward={() => invoke("go_forward").catch(() => {})}
      onReload={() => invoke("reload_page").catch(() => {})}
      onToggleBookmark={toggleBookmark}
      onOpenPanel={(p) => syncPanel(p)}
      onSetTheme={setTheme}
      onOverlayChange={(open) => invoke("set_mobile_overlay_open", { open }).catch(() => {})}
    />
  {:else}
  <header
    class="chrome-top"
    class:web-mode={!isStartPage}
    class:win-mode={isWindows}
    class:mac-mode={isMac}
  >
    <TabBar
      tabs={workspaceTabs}
      activeTabId={snapshot.active_tab_id}
      {activeWorkspace}
      closedTabsCount={snapshot.closed_tabs_count}
      {isMac}
      {isWindows}
      onSwitchTab={switchTab}
      onCloseTab={closeTab}
      onCreateTab={createTab}
      onReorderTabs={reorderTabs}
      onPinTab={pinTab}
      onDuplicateTab={duplicateTab}
      onReopenClosed={reopenClosedTab}
      onOpenWorkspaces={() => togglePanel("workspaces")}
      onMinimize={() => invoke("window_minimize").catch(() => {})}
      onToggleMaximize={() => invoke("window_toggle_maximize").catch(() => {})}
      onCloseWindow={() => invoke("window_close").catch(() => {})}
      onStartDrag={() => invoke("window_start_dragging").catch(() => {})}
    />

    {#if isWindows || isMac || !isStartPage}
      <div class="toolbar" class:win-floating={isWindows} class:mac-glass={isMac && isStartPage}>
        <div class="nav-group">
          <button
            type="button"
            class="tool-btn"
            onclick={() => invoke("go_back").catch(() => {})}
            title={isWindows ? "Kembali (Alt+←)" : "Kembali (⌘[)"}
            aria-label="Kembali"
          >
            {#if isMac}
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
                <path d="M19 12H5" />
                <path d="m11 6-6 6 6 6" />
              </svg>
            {:else}
              ←
            {/if}
          </button>
          <button
            type="button"
            class="tool-btn"
            onclick={() => invoke("go_forward").catch(() => {})}
            title={isWindows ? "Maju (Alt+→)" : "Maju (⌘])"}
            aria-label="Maju"
          >
            {#if isMac}
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
                <path d="M5 12h14" />
                <path d="m13 6 6 6-6 6" />
              </svg>
            {:else}
              →
            {/if}
          </button>
          <button
            type="button"
            class="tool-btn"
            onclick={() =>
              invoke(activeTab?.is_loading ? "stop_loading" : "reload_page").catch(() => {})}
            title={activeTab?.is_loading ? "Hentikan" : isWindows ? "Muat Ulang (F5)" : "Muat Ulang (⌘R)"}
            aria-label="Muat Ulang"
          >
            {#if isMac && !activeTab?.is_loading}
              <svg viewBox="0 0 24 24" width="15" height="15" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
                <path d="M20 12a8 8 0 1 1-2.34-5.66" />
                <path d="M20 4v5h-5" />
              </svg>
            {:else}
              {activeTab?.is_loading ? "×" : "↻"}
            {/if}
          </button>
        </div>

        {#if isWindows}
          <span class="win-divider" aria-hidden="true"></span>
        {/if}

        <div
          class="address-pill"
          class:mac-pill={isMac && isStartPage}
          class:focused={addressFocused}
          class:private={activeTab?.is_private}
        >
          {#if isStartPage}
            <svg class="addr-search-ico" viewBox="0 0 24 24" width="14" height="14" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
              <circle cx="11" cy="11" r="7.2" />
              <path d="m20 20-3.8-3.8" />
            </svg>
          {:else}
            <span
              class="lock-dot"
              class:secure={activeTab?.is_secure}
              title={activeTab?.is_secure ? "Koneksi aman (HTTPS)" : "Koneksi tidak terenkripsi (HTTP)"}
            >
              {activeTab?.is_secure ? "🔒" : "⚠"}
            </span>
          {/if}

          <input
            bind:this={addressEl}
            bind:value={addressInput}
            type="text"
            placeholder={isMac ? "Search or enter address..." : "Search or type a URL..."}
            autocomplete="off"
            spellcheck="false"
            onfocus={() => {
              addressFocused = true;
              omniboxIndex = 0;
              addressEl?.select();
            }}
            onblur={() => {
              setTimeout(() => {
                addressFocused = false;
              }, 140);
            }}
            oninput={() => {
              omniboxIndex = 0;
            }}
            onkeydown={handleAddressKeyDown}
          />

          {#if !isStartPage}
            <button
              type="button"
              class="inner-btn"
              class:starred={isBookmarked}
              onclick={toggleBookmark}
              title={isBookmarked ? "Hapus dari Bookmark" : "Tambahkan ke Bookmark"}
              aria-label="Bookmark"
            >
              {isBookmarked ? "★" : "☆"}
            </button>
          {/if}
        </div>

        {#if isWindows}
          <span class="win-divider" aria-hidden="true"></span>
        {/if}

        <div class="action-group">
          {#if isMac}
            {#if !isStartPage}
              <button
                type="button"
                class="pill-btn"
                class:active={activePanel === "privacy"}
                class:paused={isSiteShieldPaused}
                onclick={() => togglePanel("privacy")}
                title={isSiteShieldPaused ? "Shield dijeda di situs ini" : "Privacy Shield"}
              >
                <span class="shield-dot"></span>
                <span>{snapshot.total_blocked}</span>
              </button>

              <button
                type="button"
                class="pill-btn ai-pill"
                class:active={activePanel === "ai"}
                onclick={() => togglePanel("ai")}
                title="SantWeb AI"
              >
                ✦ AI
              </button>
            {/if}

            <button
              type="button"
              class="tool-btn"
              class:active-ico={activePanel === "bookmarks"}
              onclick={() => (isStartPage ? togglePanel("bookmarks") : toggleBookmark())}
              title={isStartPage ? "Bookmark" : isBookmarked ? "Hapus Bookmark" : "Simpan ke Bookmark"}
              aria-label="Bagikan atau Bookmark"
            >
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
                <path d="M12 3v12" />
                <path d="m8 7 4-4 4 4" />
                <path d="M5 11v8a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2v-8" />
              </svg>
            </button>

            <button
              type="button"
              class="tool-btn"
              class:active-ico={activePanel === "workspaces"}
              onclick={() => togglePanel("workspaces")}
              title="Workspaces & Tab Overview"
              aria-label="Workspaces"
            >
              <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">
                <rect x="4" y="4" width="10" height="10" rx="2" />
                <path d="M10 14v4a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2v-6a2 2 0 0 0-2-2h-4" />
              </svg>
            </button>

            <button
              type="button"
              class="tool-btn profile-btn"
              class:active-ico={activePanel === "ai"}
              onclick={() => togglePanel("ai")}
              title="SantWeb AI & Profil"
              aria-label="Profil & AI"
            >
              <svg viewBox="0 0 24 24" width="15" height="15" fill="currentColor">
                <circle cx="12" cy="8.4" r="3.6" />
                <path d="M5.4 19.6a6.8 6.8 0 0 1 13.2 0Z" />
              </svg>
            </button>
          {:else}
            {#if !isStartPage}
              <button
                type="button"
                class="pill-btn"
                class:active={activePanel === "privacy"}
                class:paused={isSiteShieldPaused}
                onclick={() => togglePanel("privacy")}
                title={isSiteShieldPaused ? "Shield dijeda di situs ini" : "Privacy Shield"}
              >
                <span class="shield-dot"></span>
                <span>{snapshot.total_blocked}</span>
              </button>

              <button
                type="button"
                class="pill-btn ai-pill"
                class:active={activePanel === "ai"}
                onclick={() => togglePanel("ai")}
                title="SantWeb AI"
              >
                ✦ AI
              </button>
            {:else if isWindows}
              <button
                type="button"
                class="tool-btn"
                onclick={() => togglePanel("workspaces")}
                title="Workspaces & Profil"
                aria-label="Workspaces"
              >
                <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round">
                  <circle cx="12" cy="8.5" r="3.5" />
                  <path d="M5.5 19a6.5 6.5 0 0 1 13 0" />
                </svg>
              </button>
            {/if}

            <button
              type="button"
              class="tool-btn"
              onclick={() => togglePanel("settings")}
              title="Pengaturan & Tema"
              aria-label="Pengaturan"
            >
              •••
            </button>
          {/if}
        </div>
      </div>
    {/if}
  </header>

  {#if isWindows || isMac || !isStartPage}
    <Omnibox
      items={omniboxItems}
      selectedIndex={omniboxIndex}
      onSelect={handleOmniboxSelect}
      onHover={(idx) => (omniboxIndex = idx)}
    />
  {/if}

  <main
    class="viewport"
    class:start-mode={isStartPage && !isWindows && !isMac}
    class:win-mode={isWindows}
    class:panel-open={activePanel !== "none"}
  >
    {#if isStartPage}
      <StartPage
        {isMac}
        {isWindows}
        theme={snapshot.theme}
        searchEngineName={activeEngineMeta.name}
        history={snapshot.history}
        bookmarks={snapshot.bookmarks}
        totalBlocked={snapshot.total_blocked}
        {liveTabsCount}
        newsFeedEnabled={snapshot.privacy.news_feed_enabled}
        isPrivate={activeTab?.is_private ?? false}
        onNavigate={navigate}
        onOpenPalette={() => (paletteOpen = true)}
        onToggleTheme={cycleTheme}
        onOpenPanel={(p) => syncPanel(p)}
        onEnableNewsFeed={() =>
          updatePrivacy({ ...snapshot.privacy, news_feed_enabled: true })}
      />
    {/if}
  </main>
  {/if}

  <SidebarPanel
    panel={activePanel}
    compactTop={isStartPage && !isWindows && !isMac}
    {isMobile}
    {snapshot}
    {activeTab}
    {chatMessages}
    {aiBusy}
    {aiConfigOpen}
    {aiProviderDraft}
    {aiModelDraft}
    {aiKeyDraft}
    onClose={() => syncPanel("none")}
    onNavigate={navigate}
    onSetTheme={setTheme}
    onSetSearchEngine={setSearchEngine}
    onUpdatePrivacy={updatePrivacy}
    onToggleSiteShield={toggleSiteShield}
    onClearBrowsingData={clearBrowsingData}
    onCreateWorkspace={createWorkspace}
    onSwitchWorkspace={switchWorkspace}
    onDeleteWorkspace={deleteWorkspace}
    onRemoveBookmark={removeBookmark}
    onClearHistory={clearHistory}
    onSaveAiConfig={saveAiConfig}
    onDeleteAiKey={deleteAiKey}
    onAskAi={askAi}
    onAskAiResearch={askAiResearch}
    onApproveAction={approveAiAction}
    onRejectAction={rejectAiAction}
    onToggleAiConfig={() => (aiConfigOpen = !aiConfigOpen)}
    onChangeAiDraft={handleChangeAiDraft}
    onToggleSensitiveHost={toggleSensitiveHost}
    onToggleAiAllowedHost={toggleAiAllowedHost}
    onRequestPermission={openPermissionPrompt}
    onImportChromeBookmarks={importChromeBookmarks}
    {updateStatus}
    {updateVersion}
    {updateProgress}
    onCheckUpdate={() => checkForUpdates(false)}
    onInstallUpdate={installPendingUpdate}
  />

  {#if snapshot.phishing_warning?.is_suspicious && activeTab && dismissedPhishingUrl !== activeTab.url}
    <div class="phishing-banner" role="alert">
      <div class="phish-text">
        <strong>Peringatan Anti-Phishing:</strong>
        <span>{snapshot.phishing_warning.reason}</span>
      </div>
      <div class="phish-actions">
        {#if snapshot.phishing_warning.official_domain}
          <button
            type="button"
            class="phish-safe"
            onclick={() => navigate(`https://${snapshot.phishing_warning?.official_domain}`)}
          >
            Buka {snapshot.phishing_warning.official_domain}
          </button>
        {/if}
        <button
          type="button"
          class="phish-close"
          onclick={() => (dismissedPhishingUrl = activeTab?.url ?? "")}
        >
          Tutup
        </button>
      </div>
    </div>
  {/if}

  {#if pendingPermPrompt}
    <div class="perm-backdrop" role="dialog" aria-modal="true" aria-label="Izin Perangkat SantWeb">
      <div class="perm-dialog">
        <h3>Permintaan Izin Perangkat</h3>
        <p>
          Situs <strong>{pendingPermPrompt.host}</strong> meminta akses ke
          <strong>
            {pendingPermPrompt.permission === "camera"
              ? "Kamera"
              : pendingPermPrompt.permission === "microphone"
                ? "Mikrofon"
                : "Rekam Layar"}
          </strong>.
        </p>
        <p class="perm-sub">
          SantWeb tidak pernah mengaktifkan kamera/mikrofon otomatis. Setelah Anda memilih Izinkan, dialog izin resmi sistem operasi akan muncul.
        </p>
        <div class="perm-btns">
          <button type="button" class="perm-deny" onclick={() => submitPermissionDecision("deny")}>
            Tolak
          </button>
          <button type="button" class="perm-once" onclick={() => submitPermissionDecision("allow_once")}>
            Izinkan Sekali
          </button>
          <button type="button" class="perm-site" onclick={() => submitPermissionDecision("allow_site")}>
            Izinkan untuk Situs Ini
          </button>
        </div>
      </div>
    </div>
  {/if}

  <CommandPalette
    open={paletteOpen}
    tabs={snapshot.tabs}
    workspaces={snapshot.workspaces}
    currentTheme={snapshot.theme}
    closedTabsCount={snapshot.closed_tabs_count}
    onClose={() => (paletteOpen = false)}
    onSwitchTab={switchTab}
    onSwitchWorkspace={switchWorkspace}
    onSetTheme={setTheme}
    onCreateTab={createTab}
    onReopenClosed={reopenClosedTab}
    onOpenAi={() => syncPanel("ai")}
    onOpenPrivacy={() => syncPanel("privacy")}
  />

  {#if !isMobile && !updateBannerDismissed && (updateStatus === "available" || updateStatus === "downloading")}
    <div class="update-banner" role="status">
      <span class="update-label">
        {#if updateStatus === "downloading"}
          Mengunduh SantWeb v{updateVersion}{updateProgress > 0 ? ` (${updateProgress}%)` : "..."}
        {:else}
          SantWeb v{updateVersion} tersedia
        {/if}
      </span>
      {#if updateStatus === "available"}
        <button type="button" class="update-now" onclick={installPendingUpdate}>Update</button>
        <button type="button" class="update-later" onclick={() => (updateBannerDismissed = true)}>×</button>
      {/if}
    </div>
  {/if}

  {#if toastText}
    <div class="toast" role="status">{toastText}</div>
  {/if}
</div>

<style>
  .shell {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }

  .chrome-top {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    height: var(--tabbar-height);
    background: var(--chrome-bg);
    border-bottom: 1px solid var(--border);
    z-index: 40;
    display: flex;
    flex-direction: column;
  }

  .chrome-top.web-mode {
    height: var(--chrome-height);
    background: var(--chrome-web-bg);
  }

  .chrome-top.win-mode {
    height: 92px;
    border-bottom: none;
    background: transparent;
  }

  .chrome-top.win-mode.web-mode {
    background: var(--chrome-web-bg);
    border-bottom: 1px solid var(--border);
  }

  .chrome-top.mac-mode {
    height: var(--chrome-height);
    background: transparent;
    border-bottom: none;
  }

  .chrome-top.mac-mode.web-mode {
    background: var(--chrome-web-bg);
    border-bottom: 1px solid var(--border);
  }

  .toolbar {
    height: var(--toolbar-height);
    padding: 0 10px;
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .toolbar.mac-glass {
    height: var(--toolbar-height);
    padding: 0 16px;
    gap: 12px;
    background: rgba(255, 255, 255, 0.15);
    backdrop-filter: blur(20px) saturate(145%);
    -webkit-backdrop-filter: blur(20px) saturate(145%);
    border-top: 1px solid rgba(255, 255, 255, 0.24);
    border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  }

  .toolbar.win-floating {
    height: 42px;
    margin: 4px 10px 6px;
    padding: 0 10px;
    border-radius: 14px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    box-shadow: var(--shadow-sm), inset 0 1px 0 var(--glass-highlight);
  }

  .win-divider {
    width: 1px;
    height: 18px;
    background: var(--border);
    flex-shrink: 0;
  }

  .addr-search-ico {
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .toolbar.mac-glass .addr-search-ico {
    color: rgba(255, 255, 255, 0.88);
  }

  .nav-group,
  .action-group {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }

  .toolbar.mac-glass .nav-group,
  .toolbar.mac-glass .action-group {
    gap: 8px;
  }

  .tool-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-muted);
    font-size: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.14s ease, color 0.14s ease, border-color 0.14s ease;
  }

  .tool-btn:hover {
    background: var(--surface);
    color: var(--text);
    border-color: var(--border);
  }

  .toolbar.mac-glass .tool-btn {
    color: rgba(255, 255, 255, 0.88);
  }

  .toolbar.mac-glass .tool-btn:hover,
  .tool-btn.active-ico {
    background: rgba(255, 255, 255, 0.18);
    color: #ffffff;
    border-color: rgba(255, 255, 255, 0.25);
  }

  .tool-btn.profile-btn {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.72);
    color: #3690cc;
    border: 1px solid rgba(255, 255, 255, 0.8);
    box-shadow: 0 2px 8px rgba(8, 28, 60, 0.16);
  }

  .tool-btn.profile-btn:hover {
    background: rgba(255, 255, 255, 0.92);
    color: #1f74b4;
  }

  .address-pill {
    flex: 1;
    min-width: 140px;
    height: 30px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    display: flex;
    align-items: center;
    gap: 8px;
    transition: border-color 0.14s ease, background 0.14s ease;
  }

  .address-pill.mac-pill {
    height: 30px;
    padding: 0 13px;
    border-color: rgba(255, 255, 255, 0.34);
    background: rgba(255, 255, 255, 0.14);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.2);
  }

  .address-pill.mac-pill input {
    color: #ffffff;
    font-weight: 500;
  }

  .address-pill.mac-pill input::placeholder {
    color: rgba(255, 255, 255, 0.82);
  }

  .address-pill.mac-pill.focused {
    border-color: rgba(255, 255, 255, 0.75);
    background: rgba(255, 255, 255, 0.24);
  }

  .address-pill.focused {
    border-color: var(--accent);
    background: var(--surface-strong);
  }

  .address-pill.private {
    border-color: var(--private);
  }

  .lock-dot {
    font-size: 11px;
    opacity: 0.85;
  }

  .address-pill input {
    flex: 1;
    min-width: 0;
    border: none;
    outline: none;
    background: transparent;
    font-size: 12.5px;
    color: var(--text);
  }

  .address-pill input::placeholder {
    color: var(--text-subtle);
  }

  .inner-btn {
    border: none;
    background: transparent;
    color: var(--text-subtle);
    font-size: 14px;
    padding: 0 3px;
  }

  .inner-btn.starred {
    color: var(--warn);
  }

  .pill-btn {
    height: 28px;
    padding: 0 9px;
    border-radius: 999px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 11.5px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .pill-btn:hover,
  .pill-btn.active {
    background: var(--surface-hover);
    border-color: var(--accent);
  }

  .pill-btn.paused .shield-dot {
    background: var(--warn);
  }

  .shield-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--ok);
  }

  .ai-pill {
    background: var(--accent-soft);
    border-color: var(--accent);
    color: var(--text);
  }

  .viewport {
    position: fixed;
    top: var(--chrome-height);
    left: 0;
    right: 0;
    bottom: 0;
    overflow: hidden;
  }

  .viewport.start-mode {
    top: var(--tabbar-height);
  }

  .viewport.win-mode {
    top: 92px;
  }

  .viewport.panel-open {
    right: min(var(--sidebar-width), 42vw);
  }



  .update-banner {
    position: fixed;
    bottom: 18px;
    right: 18px;
    z-index: 145;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    padding: 8px 12px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    color: var(--text);
    font-size: 12px;
    font-weight: 600;
    box-shadow: var(--shadow-lg);
  }

  .update-now {
    padding: 4px 10px;
    border-radius: 999px;
    border: none;
    background: var(--accent);
    color: var(--accent-text);
    font-size: 11.5px;
    font-weight: 700;
    cursor: pointer;
  }

  .update-later {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-muted);
    font-size: 14px;
    cursor: pointer;
  }

  .toast {
    position: fixed;
    bottom: 18px;
    left: 50%;
    transform: translateX(-50%);
    z-index: 150;
    padding: 8px 16px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    color: var(--text);
    font-size: 12.5px;
    font-weight: 600;
    box-shadow: var(--shadow-lg);
  }

  .phishing-banner {
    position: fixed;
    top: calc(var(--chrome-height) + 8px);
    left: 50%;
    transform: translateX(-50%);
    z-index: 148;
    max-width: min(680px, 92vw);
    padding: 10px 14px;
    border-radius: 14px;
    border: 1px solid var(--danger);
    background: var(--sidebar-bg);
    color: var(--text);
    box-shadow: var(--shadow-lg);
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    font-size: 12.5px;
  }

  .phish-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .phish-actions {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .phish-safe {
    padding: 6px 10px;
    border-radius: 9px;
    border: none;
    background: var(--danger);
    color: #ffffff;
    font-size: 11.5px;
    font-weight: 700;
    cursor: pointer;
  }

  .phish-close {
    padding: 6px 10px;
    border-radius: 9px;
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
    font-size: 11.5px;
    cursor: pointer;
  }

  .perm-backdrop {
    position: fixed;
    inset: 0;
    z-index: 160;
    background: rgba(6, 12, 32, 0.55);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 16px;
  }

  .perm-dialog {
    width: min(420px, 94vw);
    padding: 18px;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--sidebar-bg);
    color: var(--text);
    box-shadow: var(--shadow-lg);
    display: flex;
    flex-direction: column;
    gap: 10px;
    font-size: 13px;
  }

  .perm-dialog h3 {
    font-size: 15px;
    font-weight: 700;
  }

  .perm-sub {
    font-size: 12px;
    color: var(--text-muted);
    line-height: 1.45;
  }

  .perm-btns {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 4px;
  }

  .perm-deny,
  .perm-once,
  .perm-site {
    padding: 8px 12px;
    border-radius: 10px;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .perm-deny {
    border: 1px solid var(--danger);
    background: var(--danger-soft);
    color: var(--danger);
  }

  .perm-once {
    border: 1px solid var(--border);
    background: var(--surface);
    color: var(--text);
  }

  .perm-site {
    border: none;
    background: var(--accent);
    color: var(--accent-text);
  }
</style>
