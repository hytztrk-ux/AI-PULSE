<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref } from "vue";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { ipc } from "@/services/ipc";
import { createTranslator } from "@/i18n";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import type { Account, AppSettings, HealthLevel, QuotaBucket } from "@/types";

const appWin = getCurrentWindow();
const containerRef = ref<HTMLElement | null>(null);
const hovered = ref(false);

const accounts = ref<Account[]>([]);
const buckets = ref<QuotaBucket[]>([]);
const settings = ref<AppSettings | null>(null);

const t = createTranslator(() => settings.value?.language ?? "tr");

const widgetAccounts = computed(() =>
  accounts.value.filter((a) => a.is_enabled && a.show_in_widget)
);

function primaryBucket(accountId: string): QuotaBucket | null {
  const list = buckets.value.filter((b) => b.account_id === accountId);
  if (list.length === 0) return null;
  return [...list].sort(
    (a, b) => (a.remaining_percent ?? 999) - (b.remaining_percent ?? 999)
  )[0];
}

function accountBuckets(accountId: string): QuotaBucket[] {
  return buckets.value.filter((b) => b.account_id === accountId);
}

function healthColor(level: HealthLevel | undefined): string {
  switch (level) {
    case "healthy":
      return "#22c55e";
    case "moderate":
      return "#eab308";
    case "low":
      return "#f97316";
    case "critical":
      return "#ef4444";
    default:
      return "#71717a";
  }
}

function formatCompactCount(val: number): string {
  if (val >= 1_000_000) return `${(val / 1_000_000).toFixed(1)}M`;
  if (val >= 1_000) return `${(val / 1_000).toFixed(0)}K`;
  return `${Math.round(val)}`;
}

function formatPillValue(acc: Account): { text: string; color: string; pct: number } {
  const b = primaryBucket(acc.id);
  if (!b) {
    return { text: "—", color: "#71717a", pct: 0 };
  }
  if (b.category === "api_balance" && b.remaining_value !== null) {
    return {
      text: `${b.remaining_value.toFixed(1)}`,
      color: healthColor(b.health_level),
      pct: b.remaining_percent ?? 100,
    };
  }
  if (b.remaining_percent !== null) {
    return {
      text: `${Math.round(b.remaining_percent)}%`,
      color: healthColor(b.health_level),
      pct: b.remaining_percent,
    };
  }
  if (
    b.used_value !== null &&
    b.data_status !== "unavailable" &&
    b.data_status !== "disconnected"
  ) {
    return {
      text: formatCompactCount(b.used_value),
      color: "#a1a1aa",
      pct: 100,
    };
  }
  return { text: "—", color: "#71717a", pct: 0 };
}

function formatExpandedBucket(b: QuotaBucket): { text: string; color: string; pct: number } {
  if (b.category === "api_balance" && b.remaining_value !== null) {
    return {
      text: `${b.remaining_value.toFixed(1)}`,
      color: healthColor(b.health_level),
      pct: b.remaining_percent ?? 100,
    };
  }
  if (b.remaining_percent !== null) {
    return {
      text: `${Math.round(b.remaining_percent)}%`,
      color: healthColor(b.health_level),
      pct: b.remaining_percent,
    };
  }
  if (
    b.used_value !== null &&
    b.data_status !== "unavailable" &&
    b.data_status !== "disconnected"
  ) {
    return {
      text: formatCompactCount(b.used_value),
      color: "#a1a1aa",
      pct: 100,
    };
  }
  return { text: "—", color: "#71717a", pct: 0 };
}

async function syncWindowSize() {
  await nextTick();
  const el = containerRef.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const w = Math.max(160, Math.ceil(rect.width) + 2);
  const h = Math.max(30, Math.ceil(rect.height) + 2);
  try {
    await appWin.setSize(new LogicalSize(w, h));
  } catch {
    // Ignore resize failure outside Tauri runtime
  }
}

async function loadState() {
  const state = await ipc.getBootstrapState();
  accounts.value = state.accounts;
  buckets.value = state.quota_buckets;
  settings.value = state.settings;
  const root = document.documentElement;
  const prefersDark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  const useDark =
    state.settings.theme === "dark" ||
    (state.settings.theme === "system" && prefersDark);
  root.classList.toggle("dark", useDark);
  root.classList.toggle("light", !useDark);
  await syncWindowSize();
}

async function onPointerDown(e: MouseEvent) {
  if (e.button !== 0) return;
  if (settings.value?.widget.is_pinned) return;
  try {
    await appWin.startDragging();
    await ipc.widgetSavePosition();
  } catch {
    // Ignore
  }
}

async function onContextMenu(e: MouseEvent) {
  e.preventDefault();
  await ipc.widgetOpenContextMenu();
}

async function onDoubleClick() {
  await ipc.openDashboardRoute("overview");
}

const effectiveOpacity = computed(() => {
  const base = settings.value?.widget.opacity ?? 0.92;
  if (settings.value?.widget.auto_fade_on_hover && hovered.value) {
    return Math.max(0.18, base * 0.25);
  }
  return base;
});

const viewMode = computed(() => settings.value?.widget.view_mode ?? "pill");

let unlistenState: (() => void) | null = null;

onMounted(async () => {
  await loadState();
  unlistenState = await ipc.onStateChanged(() => {
    loadState();
  });
});

onUnmounted(() => {
  unlistenState?.();
});
</script>

<template>
  <div class="inline-block p-[1px]">
    <div
      ref="containerRef"
      class="transition-opacity duration-150 border border-[var(--border-strong)] bg-[var(--bg-surface)] text-[var(--text-primary)]"
      :class="[
        viewMode === 'pill'
          ? 'rounded-full px-3 py-1.5'
          : viewMode === 'compact'
          ? 'rounded-lg w-[236px] p-2.5'
          : 'rounded-lg w-[348px] p-3',
        settings?.widget.is_pinned ? 'cursor-default' : 'cursor-grab active:cursor-grabbing',
      ]"
      :style="{ opacity: effectiveOpacity }"
      @mouseenter="hovered = true"
      @mouseleave="hovered = false"
      @mousedown="onPointerDown"
      @contextmenu="onContextMenu"
      @dblclick="onDoubleClick"
    >
      <!-- PILL VIEW (Ultra-Minimal horizontal capsule) -->
      <div v-if="viewMode === 'pill'" class="flex items-center gap-3 whitespace-nowrap">
        <div v-if="widgetAccounts.length === 0" class="flex items-center gap-2 text-[11px] text-[var(--text-muted)]">
          <span class="h-2 w-2 rounded-full border border-[var(--text-secondary)]" />
          <span>AI Pulse · {{ t("widget.empty") }}</span>
        </div>

        <div
          v-for="(acc, idx) in widgetAccounts"
          :key="acc.id"
          class="flex items-center gap-2"
        >
          <span v-if="idx > 0" class="h-3.5 w-[1px] bg-[var(--border-subtle)]" />
          <div class="flex flex-col items-center">
            <div class="flex items-center gap-1.5">
              <ProviderIcon :provider-id="acc.provider_id" :size="12" />
              <span class="font-mono text-[11px] font-medium tabular-nums">
                {{ formatPillValue(acc).text }}
              </span>
            </div>
            <div class="mt-0.5 h-[2px] w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
              <div
                class="h-full rounded-full"
                :style="{
                  width: `${Math.max(8, formatPillValue(acc).pct)}%`,
                  backgroundColor: formatPillValue(acc).color,
                }"
              />
            </div>
          </div>
        </div>
      </div>

      <!-- COMPACT VIEW -->
      <div v-else-if="viewMode === 'compact'" class="space-y-1.5">
        <div class="flex items-center justify-between text-[10px] text-[var(--text-muted)]">
          <span class="font-semibold tracking-wide uppercase">AI Pulse</span>
          <span v-if="settings?.widget.is_pinned">{{ t("widget.pinned_badge") }}</span>
        </div>
        <div v-if="widgetAccounts.length === 0" class="py-1 text-[11px] text-[var(--text-muted)]">
          {{ t("widget.empty") }}
        </div>
        <div
          v-for="acc in widgetAccounts"
          :key="acc.id"
          class="flex items-center gap-2 text-[11px]"
        >
          <ProviderIcon :provider-id="acc.provider_id" :size="13" />
          <span class="w-16 truncate text-[var(--text-secondary)]">{{ acc.display_name }}</span>
          <div class="h-1 flex-1 overflow-hidden rounded-full bg-[var(--bg-elevated)]">
            <div
              class="h-full rounded-full"
              :style="{
                width: `${formatPillValue(acc).pct}%`,
                backgroundColor: formatPillValue(acc).color,
              }"
            />
          </div>
          <span class="w-9 text-right font-mono tabular-nums">
            {{ formatPillValue(acc).text }}
          </span>
        </div>
      </div>

      <!-- EXPANDED VIEW -->
      <div v-else class="space-y-2.5">
        <div class="flex items-center justify-between border-b border-[var(--border-subtle)] pb-1.5 text-[10px] text-[var(--text-muted)]">
          <span class="font-semibold tracking-wide uppercase text-[var(--text-primary)]">AI Pulse</span>
          <span>{{ settings?.widget.is_pinned ? t("widget.pinned_badge") : "Ready" }}</span>
        </div>

        <div v-if="widgetAccounts.length === 0" class="py-2 text-center text-[11px] text-[var(--text-muted)]">
          {{ t("widget.empty") }}
        </div>

        <div v-for="acc in widgetAccounts" :key="acc.id" class="space-y-1">
          <div class="flex items-center justify-between text-[11px]">
            <div class="flex items-center gap-1.5 font-medium">
              <ProviderIcon :provider-id="acc.provider_id" :size="13" />
              <span>{{ acc.display_name }}</span>
            </div>
            <span class="text-[10px] text-[var(--text-muted)]">{{ acc.auth_method }}</span>
          </div>

          <div v-if="accountBuckets(acc.id).length === 0" class="pl-5 text-[10px] text-[var(--text-muted)]">
            {{ t("data_status.unavailable") }}
          </div>

          <div
            v-for="b in accountBuckets(acc.id)"
            :key="b.id"
            class="flex items-center gap-2 pl-5 text-[10px]"
          >
            <span class="w-28 truncate text-[var(--text-secondary)]">{{ b.label }}</span>
            <div class="h-1 flex-1 overflow-hidden rounded-full bg-[var(--bg-elevated)]">
              <div
                class="h-full rounded-full"
                :style="{
                  width: `${formatExpandedBucket(b).pct}%`,
                  backgroundColor: formatExpandedBucket(b).color,
                }"
              />
            </div>
            <span class="w-12 text-right font-mono tabular-nums">
              {{ formatExpandedBucket(b).text }}
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
