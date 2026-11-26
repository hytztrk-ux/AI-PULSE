import { defineStore } from "pinia";
import { computed, ref } from "vue";
import { ipc } from "@/services/ipc";
import { createTranslator } from "@/i18n";
import type {
  Account,
  AccountGroup,
  ApiSpendRecord,
  AppSettings,
  CreateAccountInput,
  NavRoute,
  NotificationHistoryItem,
  NotificationRule,
  ProcessMemoryStats,
  ProviderMetadata,
  QuotaBucket,
  Subscription,
  SyncStateRecord,
  ThemeMode,
  UsageSnapshot,
} from "@/types";

const DEFAULT_SETTINGS: AppSettings = {
  theme: "dark",
  language: "tr",
  sync_interval_minutes: 5,
  minimize_to_tray: true,
  release_memory_on_close: true,
  autostart: false,
  cli_local_opt_in: false,
  telemetry_enabled: false,
  toggle_widget_shortcut: "Ctrl+Shift+Space",
  toggle_click_through_shortcut: "Ctrl+Shift+P",
  widget: {
    visible: true,
    view_mode: "pill",
    always_on_top: true,
    is_pinned: false,
    click_through: false,
    opacity: 0.92,
    auto_fade_on_hover: false,
    skip_taskbar: true,
    snap_corner: "top_right",
    position_x: null,
    position_y: null,
    monitor_name: null,
  },
};

export function applyThemeToDocument(theme: ThemeMode) {
  const root = document.documentElement;
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const useDark = theme === "dark" || (theme === "system" && prefersDark);
  root.classList.toggle("dark", useDark);
  root.classList.toggle("light", !useDark);
}

export const useAppStore = defineStore("app", () => {
  const ready = ref(false);
  const activeRoute = ref<NavRoute>("overview");
  const showAddModal = ref(false);
  const loading = ref(false);
  const errorBanner = ref<string | null>(null);

  const providers = ref<ProviderMetadata[]>([]);
  const groups = ref<AccountGroup[]>([]);
  const accounts = ref<Account[]>([]);
  const subscriptions = ref<Subscription[]>([]);
  const quotaBuckets = ref<QuotaBucket[]>([]);
  const apiSpendRecords = ref<ApiSpendRecord[]>([]);
  const notificationRules = ref<NotificationRule[]>([]);
  const notificationHistory = ref<NotificationHistoryItem[]>([]);
  const syncStates = ref<SyncStateRecord[]>([]);
  const syncing = ref(false);
  const usageSnapshots = ref<UsageSnapshot[]>([]);
  const settings = ref<AppSettings>(DEFAULT_SETTINGS);
  const memoryStats = ref<ProcessMemoryStats | null>(null);

  const t = createTranslator(() => settings.value.language);

  const providerMap = computed(() => {
    const m = new Map<string, ProviderMetadata>();
    for (const p of providers.value) m.set(p.id, p);
    return m;
  });

  const subscriptionQuotaBuckets = computed(() =>
    quotaBuckets.value.filter((b) => b.category === "subscription_quota")
  );

  const apiBalanceBuckets = computed(() =>
    quotaBuckets.value.filter((b) => b.category !== "subscription_quota")
  );

  const unreadNotificationsCount = computed(
    () => notificationHistory.value.filter((n) => !n.is_read).length
  );

  async function refreshAll() {
    loading.value = true;
    errorBanner.value = null;
    try {
      const state = await ipc.getBootstrapState();
      providers.value = state.providers;
      groups.value = state.groups;
      accounts.value = state.accounts;
      subscriptions.value = state.subscriptions;
      quotaBuckets.value = state.quota_buckets;
      apiSpendRecords.value = state.api_spend_records;
      notificationRules.value = state.notification_rules;
      notificationHistory.value = state.notification_history;
      syncStates.value = state.sync_states;
      settings.value = state.settings;
      applyThemeToDocument(state.settings.theme);
      ready.value = true;
    } catch (err) {
      errorBanner.value = String(err);
    } finally {
      loading.value = false;
    }
  }

  async function triggerSyncAll() {
    syncing.value = true;
    try {
      await ipc.syncAllAccounts();
      await refreshAll();
    } finally {
      syncing.value = false;
    }
  }

  async function triggerSyncAccount(accountId: string) {
    syncing.value = true;
    try {
      await ipc.syncAccount(accountId);
      await refreshAll();
    } finally {
      syncing.value = false;
    }
  }

  async function markAllRead() {
    await ipc.markNotificationsRead();
    await refreshAll();
  }

  async function loadSnapshots(days: number) {
    const since = Math.floor(Date.now() / 1000) - days * 86400;
    usageSnapshots.value = await ipc.listUsageSnapshots(since);
  }

  async function refreshMemoryStats() {
    memoryStats.value = await ipc.getProcessMemoryMb();
  }

  async function createAccount(input: CreateAccountInput) {
    await ipc.createAccount(input);
    await refreshAll();
  }

  async function saveSettings(next: AppSettings) {
    const saved = await ipc.updateSettings(next);
    settings.value = saved;
    applyThemeToDocument(saved.theme);
  }

  return {
    ready,
    activeRoute,
    showAddModal,
    loading,
    errorBanner,
    providers,
    groups,
    accounts,
    subscriptions,
    quotaBuckets,
    subscriptionQuotaBuckets,
    apiBalanceBuckets,
    apiSpendRecords,
    notificationRules,
    notificationHistory,
    syncStates,
    syncing,
    unreadNotificationsCount,
    usageSnapshots,
    settings,
    memoryStats,
    providerMap,
    t,
    refreshAll,
    triggerSyncAll,
    triggerSyncAccount,
    markAllRead,
    loadSnapshots,
    refreshMemoryStats,
    createAccount,
    saveSettings,
  };
});
