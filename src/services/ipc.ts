import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Account,
  AccountGroup,
  ApiSpendRecord,
  AppSettings,
  AuthMethod,
  BootstrapState,
  CreateAccountInput,
  DataStatus,
  DiscoveredItem,
  ProcessMemoryStats,
  QuickPreset,
  QuotaBucket,
  QuotaCategory,
  QuotaUnit,
  SnapCorner,
  Subscription,
  SyncStateRecord,
  UpdateCheckResult,
  UsageSnapshot,
  WindowType,
} from "@/types";

export const ipc = {
  getBootstrapState: () => invoke<BootstrapState>("get_bootstrap_state"),

  createAccount: (input: CreateAccountInput) =>
    invoke<Account>("create_account", { input }),

  updateAccount: (input: {
    id: string;
    display_name?: string;
    account_identifier?: string;
    region?: string;
    group_id?: string;
    is_enabled?: boolean;
    show_in_widget?: boolean;
    secret?: string;
  }) => invoke<Account>("update_account", { input }),

  deleteAccount: (accountId: string) =>
    invoke<void>("delete_account", { accountId }),

  reorderAccounts: (orderedIds: string[]) =>
    invoke<void>("reorder_accounts", { orderedIds }),

  createGroup: (name: string) => invoke<AccountGroup>("create_group", { name }),
  deleteGroup: (groupId: string) => invoke<void>("delete_group", { groupId }),

  upsertSubscription: (
    accountId: string,
    input: {
      plan_name: string;
      billing_cycle: string;
      price_amount: number;
      currency: string;
      renewal_date: number | null;
      auto_renew: boolean;
      notes: string | null;
    }
  ) => invoke<Subscription>("upsert_subscription", { accountId, input }),

  upsertQuotaBucket: (
    accountId: string,
    input: {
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
    }
  ) => invoke<QuotaBucket>("upsert_quota_bucket", { accountId, input }),

  deleteQuotaBucket: (bucketId: string) =>
    invoke<void>("delete_quota_bucket", { bucketId }),

  listUsageSnapshots: (sinceEpoch: number) =>
    invoke<UsageSnapshot[]>("list_usage_snapshots", { sinceEpoch }),

  recordApiSpend: (input: {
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
    data_status: DataStatus;
  }) => invoke<ApiSpendRecord>("record_api_spend", { input }),

  updateNotificationRule: (
    ruleId: string,
    thresholdValue: number | null,
    isEnabled: boolean
  ) =>
    invoke<void>("update_notification_rule", {
      ruleId,
      thresholdValue,
      isEnabled,
    }),

  updateSettings: (settings: AppSettings) =>
    invoke<AppSettings>("update_settings", { settings }),

  exportSettingsJson: () => invoke<string>("export_settings_json"),
  importSettingsJson: (rawJson: string) =>
    invoke<AppSettings>("import_settings_json", { rawJson }),

  widgetSavePosition: () => invoke<AppSettings>("widget_save_position"),
  widgetSnap: (corner: SnapCorner) => invoke<AppSettings>("widget_snap", { corner }),
  widgetOpenContextMenu: () => invoke<void>("widget_open_context_menu"),

  openDashboardRoute: (route?: string) =>
    invoke<void>("open_dashboard_route", { route: route ?? null }),

  getProcessMemoryMb: () => invoke<ProcessMemoryStats>("get_process_memory_mb"),

  syncAllAccounts: () => invoke<void>("sync_all_accounts"),
  syncAccount: (accountId: string) => invoke<void>("sync_account", { accountId }),
  listSyncStates: () => invoke<SyncStateRecord[]>("list_sync_states"),
  markNotificationsRead: () => invoke<void>("mark_notifications_read"),
  getClaudeCodeStatuslineHelper: () => invoke<string>("get_claude_code_statusline_helper"),
  checkForUpdates: (manifestUrl?: string) =>
    invoke<UpdateCheckResult>("check_for_updates", { manifestUrl: manifestUrl ?? null }),

  scanLocalEnvironment: () => invoke<DiscoveredItem[]>("scan_local_environment"),
  listQuickPresets: () => invoke<QuickPreset[]>("list_quick_presets"),
  connectDiscoveredItems: (itemIds: string[]) =>
    invoke<Account[]>("connect_discovered_items", { itemIds }),
  quickConnectPreset: (presetId: string, preferredAuth?: AuthMethod) =>
    invoke<Account>("quick_connect_preset", {
      presetId,
      preferredAuth: preferredAuth ?? null,
    }),
  installClaudeCodeHook: () => invoke<string>("install_claude_code_hook_cmd"),
  openProviderPortal: (providerId: string) =>
    invoke<string>("open_provider_portal", { providerId }),
  launchOauth2Authorize: (providerId: string, clientId: string) =>
    invoke<string>("launch_oauth2_authorize", { providerId, clientId }),

  onStateChanged: (cb: (scope: string) => void): Promise<UnlistenFn> =>
    listen<string>("aipulse://state-changed", (e) => cb(e.payload)),

  onNavigate: (cb: (route: string) => void): Promise<UnlistenFn> =>
    listen<string>("aipulse://navigate", (e) => cb(e.payload)),

  onSyncRequested: (cb: () => void): Promise<UnlistenFn> =>
    listen("aipulse://sync-requested", () => cb()),
};
