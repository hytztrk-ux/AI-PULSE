<script setup lang="ts">
import { computed, onMounted, onUnmounted } from "vue";
import {
  LayoutGrid,
  Users,
  Gauge,
  Activity,
  Coins,
  CreditCard,
  Bell,
  Settings,
  Plus,
  RefreshCw,
} from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import type { NavRoute } from "@/types";
import AddAccountModal from "@/components/modals/AddAccountModal.vue";
import OverviewView from "@/views/OverviewView.vue";
import AccountsView from "@/views/AccountsView.vue";
import QuotasView from "@/views/QuotasView.vue";
import HistoryView from "@/views/HistoryView.vue";
import ApiSpendView from "@/views/ApiSpendView.vue";
import SubscriptionsView from "@/views/SubscriptionsView.vue";
import NotificationsView from "@/views/NotificationsView.vue";
import SettingsView from "@/views/SettingsView.vue";

const store = useAppStore();

const navItems: { id: NavRoute; key: string; icon: unknown }[] = [
  { id: "overview", key: "nav.overview", icon: LayoutGrid },
  { id: "accounts", key: "nav.accounts", icon: Users },
  { id: "quotas", key: "nav.quotas", icon: Gauge },
  { id: "history", key: "nav.history", icon: Activity },
  { id: "api_spend", key: "nav.api_spend", icon: Coins },
  { id: "subscriptions", key: "nav.subscriptions", icon: CreditCard },
  { id: "notifications", key: "nav.notifications", icon: Bell },
  { id: "settings", key: "nav.settings", icon: Settings },
];

const currentComponent = computed(() => {
  switch (store.activeRoute) {
    case "accounts":
      return AccountsView;
    case "quotas":
      return QuotasView;
    case "history":
      return HistoryView;
    case "api_spend":
      return ApiSpendView;
    case "subscriptions":
      return SubscriptionsView;
    case "notifications":
      return NotificationsView;
    case "settings":
      return SettingsView;
    default:
      return OverviewView;
  }
});

let unlistenState: (() => void) | null = null;
let unlistenNav: (() => void) | null = null;
let unlistenSync: (() => void) | null = null;

function onKeyDown(e: KeyboardEvent) {
  if (!e.ctrlKey) return;
  if (e.key >= "1" && e.key <= "8") {
    e.preventDefault();
    const idx = Number(e.key) - 1;
    if (navItems[idx]) store.activeRoute = navItems[idx].id;
  } else if (e.key.toLowerCase() === "n") {
    e.preventDefault();
    store.showAddModal = true;
  } else if (e.key === ",") {
    e.preventDefault();
    store.activeRoute = "settings";
  }
}

onMounted(async () => {
  await store.refreshAll();
  window.addEventListener("keydown", onKeyDown);

  unlistenState = await ipc.onStateChanged(() => {
    store.refreshAll();
  });
  unlistenNav = await ipc.onNavigate((route) => {
    if (route === "add_account") {
      store.activeRoute = "accounts";
      store.showAddModal = true;
    } else if (navItems.some((n) => n.id === route)) {
      store.activeRoute = route as NavRoute;
    }
  });
  unlistenSync = await ipc.onSyncRequested(() => {
    store.triggerSyncAll();
  });
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeyDown);
  unlistenState?.();
  unlistenNav?.();
  unlistenSync?.();
});
</script>

<template>
  <div class="flex h-screen w-screen overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
    <!-- Minimal Monochrome Sidebar -->
    <aside class="flex w-52 shrink-0 flex-col border-r border-[var(--border-subtle)] bg-[var(--bg-surface)]">
      <div class="flex items-center justify-between border-b border-[var(--border-subtle)] px-3.5 py-3">
        <div class="flex items-center gap-2">
          <span class="inline-flex h-2.5 w-2.5 rounded-full border-2 border-[var(--text-primary)]" />
          <span class="text-xs font-semibold tracking-wide uppercase">AI Pulse</span>
        </div>
        <span class="rounded border border-[var(--border-subtle)] px-1.5 py-0.5 font-mono text-[9px] text-[var(--text-muted)]">
          v0.1
        </span>
      </div>

      <nav class="flex-1 space-y-0.5 p-2 overflow-y-auto">
        <button
          v-for="(item, idx) in navItems"
          :key="item.id"
          class="flex w-full items-center justify-between rounded px-2.5 py-1.5 text-left text-xs transition"
          :class="
            store.activeRoute === item.id
              ? 'bg-[var(--bg-elevated)] font-medium text-[var(--text-primary)] border border-[var(--border-subtle)]'
              : 'text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]/60 hover:text-[var(--text-primary)] border border-transparent'
          "
          @click="store.activeRoute = item.id"
        >
          <span class="flex items-center gap-2">
            <component :is="item.icon" class="h-3.5 w-3.5" />
            <span>{{ store.t(item.key) }}</span>
          </span>
          <span class="flex items-center gap-1.5">
            <span
              v-if="item.id === 'notifications' && store.unreadNotificationsCount > 0"
              class="rounded-full bg-red-500/80 px-1.5 py-0.2 font-mono text-[9px] text-white tabular-nums"
            >
              {{ store.unreadNotificationsCount }}
            </span>
            <span class="font-mono text-[10px] text-[var(--text-muted)]">^{{ idx + 1 }}</span>
          </span>
        </button>
      </nav>

      <div class="border-t border-[var(--border-subtle)] p-2.5 text-[10px] text-[var(--text-muted)]">
        <div>{{ store.t("app.phase_badge") }}</div>
        <div class="mt-0.5 truncate">{{ store.accounts.length }} {{ store.settings.language === "tr" ? "hesap" : "accounts" }}</div>
      </div>
    </aside>

    <!-- Main Workspace -->
    <div class="flex flex-1 flex-col min-w-0">
      <header class="flex h-12 shrink-0 items-center justify-between border-b border-[var(--border-subtle)] bg-[var(--bg-surface)] px-4">
        <div>
          <h1 class="text-xs font-semibold text-[var(--text-primary)]">
            {{ store.t(`nav.${store.activeRoute}`) }}
          </h1>
        </div>

        <div class="flex items-center gap-2">
          <button
            class="inline-flex items-center gap-1.5 rounded border border-[var(--border-subtle)] px-2.5 py-1 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
            :disabled="store.loading || store.syncing"
            @click="store.triggerSyncAll()"
          >
            <RefreshCw class="h-3 w-3" :class="{ 'animate-spin': store.loading || store.syncing }" />
            <span>{{ store.t("actions.sync_all") }}</span>
          </button>

          <button
            class="inline-flex items-center gap-1.5 rounded bg-[var(--text-primary)] px-2.5 py-1 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90"
            @click="store.showAddModal = true"
          >
            <Plus class="h-3.5 w-3.5" />
            <span>{{ store.t("actions.add_account") }}</span>
          </button>
        </div>
      </header>

      <main class="flex-1 overflow-y-auto p-4">
        <div
          v-if="store.errorBanner"
          class="mb-3 rounded border border-red-500/40 bg-red-500/10 px-3 py-2 text-xs text-red-400"
        >
          {{ store.errorBanner }}
        </div>
        <component :is="currentComponent" />
      </main>
    </div>

    <AddAccountModal v-if="store.showAddModal" @close="store.showAddModal = false" />
  </div>
</template>
