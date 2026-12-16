<script lang="ts">
  let {
    onNavigate,
    onOpenPalette,
  }: {
    onNavigate: (input: string) => void;
    onOpenPalette: () => void;
  } = $props();

  let query = $state("");

  function getGreeting(hour: number): string {
    if (hour >= 4 && hour < 11) return "Selamat pagi.";
    if (hour >= 11 && hour < 15) return "Selamat siang.";
    if (hour >= 15 && hour < 18) return "Selamat sore.";
    return "Selamat malam.";
  }

  const greeting = getGreeting(new Date().getHours());

  function submitSearch(e: Event) {
    e.preventDefault();
    const trimmed = query.trim();
    if (!trimmed) return;
    onNavigate(trimmed);
    query = "";
  }
</script>

<section class="start-canvas" aria-label="Halaman Awal SantWeb">
  <div class="wave wave-a" aria-hidden="true"></div>
  <div class="wave wave-b" aria-hidden="true"></div>

  <div class="center-stack">
    <h1>{greeting}</h1>

    <form class="hero-search" onsubmit={submitSearch}>
      <svg
        class="search-ico"
        viewBox="0 0 24 24"
        width="18"
        height="18"
        fill="none"
        stroke="currentColor"
        stroke-width="2"
        stroke-linecap="round"
      >
        <circle cx="11" cy="11" r="7.5" />
        <path d="m20 20-3.8-3.8" />
      </svg>
      <input
        type="text"
        bind:value={query}
        placeholder="Cari di web atau ketik alamat..."
        autocomplete="off"
        spellcheck="false"
      />
      <button
        type="button"
        class="cmd-btn"
        onclick={onOpenPalette}
        title="Buka Command Palette (⌘K)"
        aria-label="Command Palette"
      >
        ⌘
      </button>
    </form>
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
    padding: 28px;
  }

  .wave {
    position: absolute;
    border-radius: 50%;
    pointer-events: none;
    filter: blur(42px);
  }

  .wave-a {
    width: 68vw;
    height: 46vh;
    top: -12vh;
    left: -8vw;
    background: var(--bg-wave-1);
    transform: rotate(-12deg);
  }

  .wave-b {
    width: 72vw;
    height: 52vh;
    bottom: -18vh;
    right: -12vw;
    background: var(--bg-wave-2);
    transform: rotate(-16deg);
  }

  .center-stack {
    position: relative;
    z-index: 2;
    width: min(560px, 92%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 24px;
    text-align: center;
  }

  h1 {
    font-size: 34px;
    font-weight: 700;
    letter-spacing: -0.03em;
    color: var(--text);
  }

  .hero-search {
    width: 100%;
    height: 52px;
    padding: 0 10px 0 18px;
    border-radius: 999px;
    border: 1px solid var(--border-strong);
    background: var(--surface);
    box-shadow: var(--shadow-lg), inset 0 1px 0 var(--glass-highlight);
    backdrop-filter: blur(22px);
    -webkit-backdrop-filter: blur(22px);
    display: flex;
    align-items: center;
    gap: 12px;
    transition: border-color 0.18s ease, background 0.18s ease;
  }

  .hero-search:focus-within {
    border-color: var(--accent);
    background: var(--surface-strong);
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
    font-size: 15px;
    color: var(--text);
  }

  .hero-search input::placeholder {
    color: var(--text-subtle);
  }

  .cmd-btn {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: 1px solid var(--border);
    background: var(--surface-muted);
    color: var(--text-muted);
    font-size: 14px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .cmd-btn:hover {
    background: var(--surface-hover);
    color: var(--text);
  }
</style>
