<script setup lang="ts">
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import type { NotificationRule } from "@/types";

const store = useAppStore();

function ruleLabel(r: NotificationRule): string {
  const isTr = store.settings.language === "tr";
  switch (r.event_type) {
    case "quota_below_pct":
      return isTr
        ? `Kalan kullanım %${r.threshold_value ?? 0} altına düştüğünde`
        : `When remaining quota drops below ${r.threshold_value ?? 0}%`;
    case "quota_exhausted":
      return isTr ? "Kullanım limiti tamamen tükendiğinde" : "When usage quota is exhausted";
    case "quota_reset":
      return isTr ? "Kullanım limiti yenilendiğinde" : "When usage quota resets";
    case "subscription_renewal_soon":
      return isTr
        ? `Abonelik yenileme tarihi ${r.threshold_value ?? 3} gün yaklaştığında`
        : `When subscription renewal is within ${r.threshold_value ?? 3} days`;
    case "api_balance_low":
      return isTr
        ? `API bakiyesi kritik seviyeye (${r.threshold_value ?? 5} USD) düştüğünde`
        : `When API balance drops below ${r.threshold_value ?? 5} USD`;
    case "account_disconnected":
      return isTr ? "Hesap bağlantısı kesildiğinde" : "When an account disconnects";
    default:
      return r.event_type;
  }
}

async function toggleRule(r: NotificationRule) {
  await ipc.updateNotificationRule(r.id, r.threshold_value, !r.is_enabled);
  await store.refreshAll();
}

async function updateThreshold(r: NotificationRule, val: string) {
  const num = Number(val);
  if (!Number.isFinite(num)) return;
  await ipc.updateNotificationRule(r.id, num, r.is_enabled);
  await store.refreshAll();
}
</script>

<template>
  <div class="space-y-4">
    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 space-y-2">
      <div class="text-xs font-medium text-[var(--text-primary)]">
        {{ store.settings.language === "tr" ? "Bildirim Eşikleri (Tekrar Engellemeli)" : "Notification Rules (Deduplicated)" }}
      </div>
      <div class="divide-y divide-[var(--border-subtle)]">
        <div
          v-for="r in store.notificationRules"
          :key="r.id"
          class="flex items-center justify-between gap-3 py-2 text-xs"
        >
          <span class="text-[var(--text-secondary)]">{{ ruleLabel(r) }}</span>
          <div class="flex items-center gap-2 shrink-0">
            <input
              v-if="r.threshold_value !== null"
              :value="r.threshold_value"
              type="number"
              step="1"
              class="w-16 rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-right font-mono text-xs tabular-nums"
              @change="updateThreshold(r, ($event.target as HTMLInputElement).value)"
            />
            <button
              class="rounded border border-[var(--border-subtle)] px-2 py-1 text-[11px]"
              :class="r.is_enabled ? 'text-emerald-400' : 'text-[var(--text-muted)]'"
              @click="toggleRule(r)"
            >
              {{ r.is_enabled ? (store.settings.language === "tr" ? "Açık" : "On") : (store.settings.language === "tr" ? "Kapalı" : "Off") }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
      <div class="mb-2 flex items-center justify-between">
        <span class="text-xs font-medium text-[var(--text-primary)]">
          {{ store.settings.language === "tr" ? "Bildirim Geçmişi" : "Notification History" }}
        </span>
        <button
          v-if="store.unreadNotificationsCount > 0"
          class="rounded border border-[var(--border-subtle)] px-2 py-0.5 text-[11px] text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
          @click="store.markAllRead()"
        >
          {{ store.settings.language === "tr" ? "Tümünü Okundu İşaretle" : "Mark All Read" }}
        </button>
      </div>
      <div v-if="store.notificationHistory.length === 0" class="py-6 text-center text-xs text-[var(--text-muted)]">
        {{ store.settings.language === "tr" ? "Henüz gönderilmiş bildirim yok." : "No notifications sent yet." }}
      </div>
      <div v-else class="divide-y divide-[var(--border-subtle)] text-xs">
        <div
          v-for="n in store.notificationHistory"
          :key="n.id"
          class="py-2"
          :class="{ 'opacity-65': n.is_read }"
        >
          <div class="flex items-center justify-between">
            <span class="font-medium text-[var(--text-primary)]">{{ n.title }}</span>
            <span class="font-mono text-[10px] text-[var(--text-muted)]">
              {{ new Date(n.sent_at * 1000).toLocaleString() }}
            </span>
          </div>
          <div class="text-[var(--text-secondary)]">{{ n.body }}</div>
        </div>
      </div>
    </div>
  </div>
</template>
