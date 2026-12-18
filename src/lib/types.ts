export const START_PAGE_URL = "santweb://start";

export type ThemeId = "azure" | "frost" | "monolith" | "glide" | "prism" | "arcane";

export interface ThemeOption {
  id: ThemeId;
  name: string;
  tagline: string;
  subtitle: string;
  swatch: string;
  isDark: boolean;
}

export const THEMES: ThemeOption[] = [
  {
    id: "azure",
    name: "Azure",
    tagline: "Fast. Minimal. Yours.",
    subtitle: "Fluted. Vibrant. Ultra-light.",
    swatch: "linear-gradient(135deg, #5be7f5 0%, #1c6ef2 52%, #091d8c 100%)",
    isDark: true,
  },
  {
    id: "frost",
    name: "Frost",
    tagline: "Browse freely.",
    subtitle: "Clean. Clear. Timeless.",
    swatch: "linear-gradient(135deg, #dce6f7 0%, #98b1dc 55%, #5b78b3 100%)",
    isDark: false,
  },
  {
    id: "monolith",
    name: "Monolith",
    tagline: "A calmer way to browse.",
    subtitle: "Bold. Focused. Modern.",
    swatch: "linear-gradient(135deg, #323640 0%, #1d2027 55%, #0e1015 100%)",
    isDark: true,
  },
  {
    id: "glide",
    name: "Glide",
    tagline: "Explore more.",
    subtitle: "Smooth. Light. Elegant.",
    swatch: "linear-gradient(135deg, #b8b6de 0%, #f5c6c0 55%, #9d96c2 100%)",
    isDark: false,
  },
  {
    id: "prism",
    name: "Prism",
    tagline: "Discover better.",
    subtitle: "Transparent. Adaptable. Fluid.",
    swatch: "linear-gradient(135deg, #5d7c4f 0%, #3d5b35 55%, #233820 100%)",
    isDark: true,
  },
  {
    id: "arcane",
    name: "Arcane",
    tagline: "Think smarter.",
    subtitle: "Subtle. Premium. Refined.",
    swatch: "linear-gradient(135deg, #5e39b8 0%, #2b1d52 55%, #120d26 100%)",
    isDark: true,
  },
];

export interface TabMeta {
  id: string;
  url: string;
  title: string;
  is_loading: boolean;
  is_secure: boolean;
  is_private: boolean;
  is_pinned: boolean;
  workspace_id: string;
  last_active_at: number;
  blocked_count: number;
}

export interface Workspace {
  id: string;
  name: string;
  icon: string;
}

export interface HistoryEntry {
  id: string;
  url: string;
  title: string;
  visited_at: number;
}

export interface Bookmark {
  id: string;
  url: string;
  title: string;
  created_at: number;
}

export interface PrivacySettings {
  ad_blocker_enabled: boolean;
  tracker_protection_enabled: boolean;
  block_third_party_cookies: boolean;
  https_only: boolean;
  data_saver_enabled: boolean;
  news_feed_enabled: boolean;
  disabled_hosts: string[];
}

export interface SitePermissionRecord {
  host: string;
  permission: "camera" | "microphone" | "screen" | string;
  decision: "deny" | "allow_once" | "allow_site" | string;
  updated_at: number;
}

export interface PhishingAssessment {
  is_suspicious: boolean;
  risk_level: string;
  suspected_brand: string | null;
  official_domain: string | null;
  reason: string;
}

export interface FilterListMetadata {
  version: string;
  updated_at: string;
  ad_domain_count: number;
  tracker_domain_count: number;
  cosmetic_rule_count: number;
}

export interface AiContextPreview {
  provider: string;
  model: string;
  url: string;
  domain: string;
  data_type: string;
  estimated_chars: number;
  leaves_device: boolean;
  blocked_reason: string | null;
}

export interface NetworkAuditEntry {
  id: string;
  endpoint: string;
  purpose: string;
  trigger: string;
  active_now: boolean;
  privacy_note: string;
}

export interface AiStatus {
  provider: string;
  model: string;
  has_api_key: boolean;
}

export interface ProposedAction {
  id: string;
  action_type: string;
  target: string;
  description: string;
  reason?: string;
  source?: string;
  risk?: string;
}

export interface BrowserSnapshot {
  tabs: TabMeta[];
  active_tab_id: string;
  workspaces: Workspace[];
  active_workspace_id: string;
  closed_tabs_count: number;
  history: HistoryEntry[];
  bookmarks: Bookmark[];
  search_engine: string;
  theme: ThemeId;
  privacy: PrivacySettings;
  total_blocked: number;
  ai: AiStatus;
  pending_actions: ProposedAction[];
  phishing_warning?: PhishingAssessment | null;
  site_permissions?: SitePermissionRecord[];
  ai_sensitive_hosts?: string[];
  ai_allowed_hosts?: string[];
  filter_list?: FilterListMetadata;
}

export interface AiReply {
  answer: string;
  used_context_url: string | null;
  proposed_actions: ProposedAction[];
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant" | "error";
  text: string;
  contextUrl?: string | null;
}

export type PanelKind =
  | "none"
  | "ai"
  | "privacy"
  | "workspaces"
  | "bookmarks"
  | "history"
  | "settings";

export interface OmniboxItem {
  id: string;
  kind: "search" | "recent" | "bookmark" | "history" | "ai";
  label: string;
  sublabel?: string;
  value: string;
}

export const SEARCH_ENGINES = [
  { id: "duckduckgo", name: "DuckDuckGo", short: "DDG", desc: "Privat, tanpa pelacakan" },
  { id: "brave", name: "Brave Search", short: "Brave", desc: "Indeks independen" },
  { id: "startpage", name: "Startpage", short: "Startpage", desc: "Hasil Google, privat" },
  { id: "google", name: "Google", short: "Google", desc: "Indeks web terbesar" },
  { id: "bing", name: "Bing", short: "Bing", desc: "Mesin pencari Microsoft" },
  { id: "yandex", name: "Yandex", short: "Yandex", desc: "Pencarian visual & global" },
  { id: "ecosia", name: "Ecosia", short: "Ecosia", desc: "Ramah lingkungan" },
  { id: "qwant", name: "Qwant", short: "Qwant", desc: "Privat berbasis Eropa" },
  { id: "kagi", name: "Kagi", short: "Kagi", desc: "Bebas iklan, cepat" },
  { id: "perplexity", name: "Perplexity", short: "Perplexity", desc: "Jawaban riset AI" },
] as const;

export const AI_PROVIDERS = [
  { id: "gemini", name: "Google Gemini", defaultModel: "gemini-4-hydrogen" },
  { id: "openai", name: "OpenAI", defaultModel: "gpt-6.2-sol" },
  { id: "anthropic", name: "Anthropic Claude", defaultModel: "claude-sonnet-5-5" },
  { id: "deepseek", name: "DeepSeek", defaultModel: "deepseek-flash" },
] as const;

export function extractHost(rawUrl: string): string {
  if (!rawUrl || rawUrl === START_PAGE_URL) return "";
  try {
    return new URL(rawUrl).hostname.toLowerCase().replace(/^www\./, "");
  } catch {
    return "";
  }
}

export function formatTime(ts: number): string {
  try {
    return new Date(ts).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
  } catch {
    return "";
  }
}
