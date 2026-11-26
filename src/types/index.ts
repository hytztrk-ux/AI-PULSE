export type ThemeMode = "dark" | "light" | "system";
export type Language = "tr" | "en";
export type WidgetViewMode = "pill" | "compact" | "expanded";
export type SnapCorner = "top_left" | "top_right" | "bottom_left" | "bottom_right";

export type AccountMode = "subscription" | "api" | "hybrid";
export type AuthMethod =
  | "api_key"
  | "admin_key"
  | "oauth"
  | "cli_local"
  | "session"
  | "manual";

export type QuotaCategory = "subscription_quota" | "api_balance" | "api_spend_limit";
export type WindowType =
  | "hourly"
  | "five_hour"
  | "daily"
  | "weekly"
  | "monthly"
  | "lifetime"
  | "custom";
export type QuotaUnit =
  | "tokens"
  | "requests"
  | "messages"
  | "credits"
  | "usd"
  | "cny"
  | "eur"
  | "try"
  | "percent";
export type DataStatus =
  | "verified"
  | "estimated"
  | "manual"
  | "unavailable"
  | "disconnected";
export type HealthLevel = "healthy" | "moderate" | "low" | "critical" | "unavailable";

export type NavRoute =
  | "overview"
  | "accounts"
  | "quotas"
  | "history"
  | "api_spend"
  | "subscriptions"
  | "notifications"
  | "settings";

export interface ProviderMetadata {
  id: string;
  display_name: string;
  short_name: string;
  category_label: string;
  supported_modes: AccountMode[];
  supported_auth: AuthMethod[];
  supported_windows: WindowType[];
  supported_categories: QuotaCategory[];
  supported_units: QuotaUnit[];
  integration_tier: "official_usage_api" | "official_oauth" | "official_cli_local" | "manual_only";
  regions: string[];
  live_sync_ready: boolean;
  official_docs_url: string;
  capability_note_tr: string;
  capability_note_en: string;
}

export interface AccountGroup {
  id: string;
  name: string;
  sort_order: number;
  created_at: number;
}

export interface Account {
  id: string;
  provider_id: string;
  display_name: string;
  account_identifier: string | null;
  account_mode: AccountMode;
  auth_method: AuthMethod;
  credential_ref: string | null;
  region: string | null;
  group_id: string | null;
  sort_order: number;
  is_enabled: boolean;
  show_in_widget: boolean;
  connection_status: "connected" | "degraded" | "disconnected" | "manual_only";
  last_sync_at: number | null;
  last_verified_at: number | null;
  last_error_code: string | null;
  config_json: string;
  created_at: number;
  updated_at: number;
}

export interface Subscription {
  id: string;
  account_id: string;
  plan_name: string;
  billing_cycle: "monthly" | "yearly" | "custom" | "free";
  price_amount: number;
  currency: string;
  renewal_date: number | null;
  auto_renew: boolean;
  notes: string | null;
  updated_at: number;
}

export interface QuotaBucket {
  id: string;
  account_id: string;
  bucket_key: string;
  label: string;
  category: QuotaCategory;
  window_type: WindowType;
  model_id: string | null;
  unit: QuotaUnit;
  limit_value: number | null;
  used_value: number | null;
  remaining_value: number | null;
  remaining_percent: number | null;
  health_level: HealthLevel;
  reset_at: number | null;
  data_status: DataStatus;
  updated_at: number;
}

export interface UsageSnapshot {
  id: number;
  account_id: string;
  bucket_key: string;
  category: string;
  model_id: string | null;
  unit: string;
  used_value: number | null;
  remaining_value: number | null;
  remaining_percent: number | null;
  data_status: string;
  recorded_at: number;
}

export interface ApiSpendRecord {
  id: number;
  account_id: string;
  period_start: number;
  period_end: number;
  model_id: string | null;
  input_tokens: number | null;
  output_tokens: number | null;
  cached_tokens: number | null;
  request_count: number | null;
  spend_amount: number | null;
  balance_remaining: number | null;
  currency: string;
  data_status: string;
  recorded_at: number;
}

export interface NotificationRule {
  id: string;
  account_id: string | null;
  event_type: string;
  threshold_value: number | null;
  is_enabled: boolean;
}

export interface NotificationHistoryItem {
  id: number;
  account_id: string;
  event_type: string;
  dedup_key: string;
  title: string;
  body: string;
  is_read: boolean;
  sent_at: number;
}

export interface WidgetSettings {
  visible: boolean;
  view_mode: WidgetViewMode;
  always_on_top: boolean;
  is_pinned: boolean;
  click_through: boolean;
  opacity: number;
  auto_fade_on_hover: boolean;
  skip_taskbar: boolean;
  snap_corner: SnapCorner;
  position_x: number | null;
  position_y: number | null;
  monitor_name: string | null;
}

export interface AppSettings {
  theme: ThemeMode;
  language: Language;
  sync_interval_minutes: number;
  minimize_to_tray: boolean;
  release_memory_on_close: boolean;
  autostart: boolean;
  cli_local_opt_in: boolean;
  telemetry_enabled: boolean;
  toggle_widget_shortcut: string;
  toggle_click_through_shortcut: string;
  widget: WidgetSettings;
}

export interface SyncStateRecord {
  account_id: string;
  consecutive_failures: number;
  next_retry_at: number | null;
  last_duration_ms: number | null;
  last_http_status: number | null;
  last_message: string | null;
}

export interface UpdateCheckResult {
  current_version: string;
  latest_version: string | null;
  update_available: boolean;
  download_url: string | null;
  notes: string | null;
  status: string;
}

export interface DiscoveredItem {
  id: string;
  provider_id: string;
  display_name: string;
  source_kind: "cli_installed" | "ide_installed" | "env_var";
  source_detail: string;
  recommended_mode: AccountMode;
  recommended_auth: AuthMethod;
  auth_options: AuthMethod[];
  env_var_name: string | null;
  already_added: boolean;
  can_auto_install_hook: boolean;
}

export interface QuickPreset {
  id: string;
  provider_id: string;
  title: string;
  subtitle_tr: string;
  subtitle_en: string;
  account_mode: AccountMode;
  auth_options: AuthMethod[];
  plan_name: string;
  price_amount: number;
  currency: string;
  billing_cycle: string;
  default_window: WindowType;
  default_unit: QuotaUnit;
  default_limit: number;
}

export interface BootstrapState {
  providers: ProviderMetadata[];
  groups: AccountGroup[];
  accounts: Account[];
  subscriptions: Subscription[];
  quota_buckets: QuotaBucket[];
  api_spend_records: ApiSpendRecord[];
  notification_rules: NotificationRule[];
  notification_history: NotificationHistoryItem[];
  sync_states: SyncStateRecord[];
  settings: AppSettings;
}

export interface ProcessMemoryStats {
  working_set_mb: number;
  private_mb: number;
}

export interface CreateAccountInput {
  provider_id: string;
  display_name: string;
  account_identifier: string | null;
  account_mode: AccountMode;
  auth_method: AuthMethod;
  secret: string | null;
  region: string | null;
  group_id: string | null;
  show_in_widget: boolean;
  config_json: string;
  subscription?: {
    plan_name: string;
    billing_cycle: "monthly" | "yearly" | "custom" | "free";
    price_amount: number;
    currency: string;
    renewal_date: number | null;
    auto_renew: boolean;
    notes: string | null;
  } | null;
  initial_quota?: {
    bucket_key: string;
    label: string;
    category: QuotaCategory;
    window_type: WindowType;
    model_id: string | null;
    unit: QuotaUnit;
    limit_value: number | null;
    used_value: number | null;
    remaining_value: number | null;
    remaining_percent: number | null;
    reset_at: number | null;
    data_status: DataStatus;
  } | null;
}
