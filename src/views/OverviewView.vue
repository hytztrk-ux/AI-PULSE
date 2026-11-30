<script setup lang="ts">
import { computed } from "vue";
import { RefreshCw, AlertTriangle, ShieldCheck, ExternalLink, Sparkles } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import QuotaBar from "@/components/common/QuotaBar.vue";
import DataStatusPill from "@/components/common/DataStatusPill.vue";

const store = useAppStore();

const mostCriticalBucket = computed(() => {
  const candidates = store.subscriptionQuotaBuckets.filter(
    (b) => b.remaining_percent !== null && b.data_status !== "unavailable"
  );
  if (candidates.length === 0) return null;
  return [...candidates].sort(
    (a, b) => (a.remaining_percent ?? 100) - (b.remaining_percent ?? 100)
  )[0];
});

const activeAlertsCount = computed(
  () =>
    store.quotaBuckets.filter(
      (b) => b.health_level === "critical" || b.health_level === "low"
    ).length
);

const monthlySubscriptionsByCurrency = computed(() => {
  const totals = new Map<string, number>();
  for (const s of store.subscriptions) {
    if (s.billing_cycle === "free") continue;
    const monthly =
      s.billing_cycle === "yearly" ? s.price_amount / 12 : s.price_amount;
    totals.set(s.currency, (totals.get(s.currency) ?? 0) + monthly);
  }
  return Array.from(totals.entries());
});

const apiBalancesByCurrency = computed(() => {
  const totals = new Map<string, number>();
  for (const b of store.apiBalanceBuckets) {
    if (b.remaining_value === null) continue;
    const cur = b.unit.toUpperCase();
    totals.set(cur, (totals.get(cur) ?? 0) + b.remaining_value);
  }
  return Array.from(totals.entries());
});

function bucketsForAccount(accountId: string) {
  return store.quotaBuckets.filter((b) => b.account_id === accountId);
}

function accountModeLabel(mode: string): string {
  const isTr = store.settings.language === "tr";
  if (mode === "subscription") return isTr ? "Abonelik" : "Subscription";
  if (mode === "hybrid") return isTr ? "Hibrit" : "Hybrid";
  return "API";
}

function accountEffectiveDataStatus(acc: (typeof store.accounts)[number]) {
  const list = bucketsForAccount(acc.id);
  if (list.some((b) => b.data_status === "verified")) return "verified" as const;
  if (list.some((b) => b.data_status === "estimated")) return "estimated" as const;
  if (list.some((b) => b.data_status === "manual")) return "manual" as const;
  if (acc.connection_status === "connected") return "verified" as const;
  if (acc.connection_status === "manual_only") return "manual" as const;
  if (acc.connection_status === "disconnected") return "disconnected" as const;
  return "unavailable" as const;
}

function formatLastSynced(ts: number | null): string {
  if (!ts) return "";
  const isTr = store.settings.language === "tr";
  const diff = Math.max(0, Math.floor(Date.now() / 1000) - ts);
  if (diff < 60) return isTr ? "az önce" : "just now";
  if (diff < 3600) {
    const mins = Math.floor(diff / 60);
    return isTr ? `${mins} dk önce` : `${mins}m ago`;
  }
  const hrs = Math.floor(diff / 3600);
  if (hrs < 24) return isTr ? `${hrs} sa önce` : `${hrs}h ago`;
  const days = Math.floor(hrs / 24);
  return isTr ? `${days} gün önce` : `${days}d ago`;
}
</script>

<template>
  <div class="space-y-4">
    <!-- 4 Honest Summary Cards (No misleading cross-unit sum) -->
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
        <div class="text-[11px] text-[var(--text-muted)]">
          {{ store.t("overview.critical_quota") }}
        </div>
        <div v-if="mostCriticalBucket" class="mt-1.5 flex items-baseline justify-between">
          <span class="font-mono text-lg font-semibold tabular-nums text-[var(--text-primary)]">
            {{ Math.round(mostCriticalBucket.remaining_percent ?? 0) }}%
          </span>
          <span class="truncate text-[11px] text-[var(--text-secondary)]">
            {{ mostCriticalBucket.label }}
          </span>
        </div>
        <div v-else class="mt-1.5 font-mono text-lg text-[var(--text-muted)]">—</div>
      </div>

      <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
        <div class="text-[11px] text-[var(--text-muted)]">
          {{ store.t("overview.active_alerts") }}
        </div>
        <div class="mt-1.5 flex items-center gap-2">
          <span class="font-mono text-lg font-semibold tabular-nums text-[var(--text-primary)]">
            {{ activeAlertsCount }}
          </span>
          <AlertTriangle v-if="activeAlertsCount > 0" class="h-4 w-4 text-orange-400" />
        </div>
      </div>

      <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
        <div class="text-[11px] text-[var(--text-muted)]">
          {{ store.t("overview.monthly_subs") }}
        </div>
        <div class="mt-1.5 flex flex-wrap gap-x-3 gap-y-0.5 font-mono text-lg font-semibold tabular-nums">
          <span v-if="monthlySubscriptionsByCurrency.length === 0" class="text-[var(--text-muted)]">
            —
          </span>
          <span v-for="[cur, val] in monthlySubscriptionsByCurrency" :key="cur">
            {{ val.toFixed(2) }} <span class="text-xs font-normal text-[var(--text-muted)]">{{ cur }}</span>
          </span>
        </div>
      </div>

      <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3">
        <div class="text-[11px] text-[var(--text-muted)]">
          {{ store.t("overview.api_balances") }}
        </div>
        <div class="mt-1.5 flex flex-wrap gap-x-3 gap-y-0.5 font-mono text-lg font-semibold tabular-nums">
          <span v-if="apiBalancesByCurrency.length === 0" class="text-[var(--text-muted)]">
            —
          </span>
          <span v-for="[cur, val] in apiBalancesByCurrency" :key="cur">
            {{ val.toFixed(2) }} <span class="text-xs font-normal text-[var(--text-muted)]">{{ cur }}</span>
          </span>
        </div>
      </div>
    </div>

    <!-- Empty State -->
    <div
      v-if="store.accounts.length === 0"
      class="flex flex-col items-center justify-center rounded-md border border-dashed border-[var(--border-strong)] bg-[var(--bg-surface)] px-6 py-12 text-center"
    >
      <ShieldCheck class="h-8 w-8 text-[var(--text-muted)]" />
      <h3 class="mt-3 text-sm font-medium text-[var(--text-primary)]">
        {{ store.t("overview.no_accounts_title") }}
      </h3>
      <p class="mt-1 max-w-md text-xs text-[var(--text-muted)]">
        {{ store.t("overview.no_accounts_desc") }}
      </p>
      <button
        class="mt-4 inline-flex items-center gap-1.5 rounded bg-[var(--text-primary)] px-3.5 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90"
        @click="store.showAddModal = true"
      >
        <Sparkles class="h-3.5 w-3.5" />
        <span>
          {{
            store.settings.language === "tr"
              ? "Tek Tıkla Otomatik Tara & Bağla"
              : "1-Click Auto-Scan & Connect"
          }}
        </span>
      </button>
    </div>

    <!-- Connected Accounts & Dynamic Quotas -->
    <div v-else class="space-y-3">
      <div
        v-for="acc in store.accounts"
        :key="acc.id"
        class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3"
      >
        <div class="flex items-center justify-between border-b border-[var(--border-subtle)] pb-2">
          <div class="flex items-center gap-2">
            <ProviderIcon :provider-id="acc.provider_id" :size="16" />
            <span class="text-xs font-semibold text-[var(--text-primary)]">{{ acc.display_name }}</span>
            <span v-if="acc.account_identifier" class="text-[11px] text-[var(--text-muted)]">
              {{ acc.account_identifier }}
            </span>
            <span class="rounded border border-[var(--border-subtle)] px-1.5 py-0.5 text-[10px] text-[var(--text-muted)]">
              {{ accountModeLabel(acc.account_mode) }}
            </span>
          </div>
          <div class="flex items-center gap-1.5">
            <span
              v-if="acc.last_sync_at"
              class="text-[10px] font-mono text-[var(--text-muted)]"
            >
              {{ formatLastSynced(acc.last_sync_at) }}
            </span>
            <button
              class="rounded border border-[var(--border-subtle)] p-1 text-[var(--text-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)] disabled:opacity-40"
              :disabled="store.syncing"
              :title="store.settings.language === 'tr' ? 'Hesabı Şimdi Senkronize Et' : 'Sync Account Now'"
              @click="store.triggerSyncAccount(acc.id)"
            >
              <RefreshCw class="h-3 w-3" :class="{ 'animate-spin': store.syncing }" />
            </button>
            <button
              class="rounded border border-[var(--border-subtle)] p-1 text-[var(--text-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              :title="store.settings.language === 'tr' ? 'Resmî Kullanım Sayfasını Aç' : 'Open Official Usage Portal'"
              @click="ipc.openProviderPortal(acc.provider_id)"
            >
              <ExternalLink class="h-3 w-3" />
            </button>
            <DataStatusPill :status="accountEffectiveDataStatus(acc)" />
          </div>
        </div>

        <div v-if="bucketsForAccount(acc.id).length > 0" class="mt-2.5 grid grid-cols-1 gap-2 md:grid-cols-2">
          <QuotaBar v-for="b in bucketsForAccount(acc.id)" :key="b.id" :bucket="b" />
        </div>
        <div v-else class="mt-2.5 text-[11px] text-[var(--text-muted)]">
          <div>
            {{
              store.settings.language === "tr"
                ? "Bu hesap için henüz otomatik kota verisi alınamadı. Kullanım Limitleri sekmesinden manuel kota ekleyebilir veya üstten Senkronize Et'e tıklayabilirsiniz."
                : "No quota data retrieved yet. Add a manual quota in Usage Limits or click Sync All above."
            }}
          </div>
          <div
            v-if="acc.last_error_code"
            class="mt-1 font-mono text-[10px] text-[var(--text-muted)]/80"
          >
            {{ acc.last_error_code }}
          </div>
        </div>
        <p
          v-if="acc.provider_id === 'claude_code' && !bucketsForAccount(acc.id).some((b) => b.remaining_percent !== null)"
          class="mt-2 text-[10px] text-[var(--text-muted)]"
        >
          {{
            store.settings.language === "tr"
              ? "Kalan 5 saatlik / haftalık % yalnızca terminal 'claude' CLI (/tui default) statusLine köprüsünden gelir; Claude Desktop yalnızca yerel harcanan token kaydeder."
              : "Remaining 5h / weekly % is only emitted by terminal 'claude' CLI (/tui default) statusLine; Claude Desktop logs local token counts only."
          }}
        </p>
      </div>

      <p class="text-[11px] text-[var(--text-muted)]">
        {{ store.t("overview.honest_note") }}
      </p>
    </div>
  </div>
</template>
