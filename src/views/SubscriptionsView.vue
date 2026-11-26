<script setup lang="ts">
import { computed } from "vue";
import { useAppStore } from "@/stores/appStore";
import ProviderIcon from "@/components/common/ProviderIcon.vue";

const store = useAppStore();

const monthlyTotals = computed(() => {
  const map = new Map<string, number>();
  for (const s of store.subscriptions) {
    if (s.billing_cycle === "free") continue;
    const val = s.billing_cycle === "yearly" ? s.price_amount / 12 : s.price_amount;
    map.set(s.currency, (map.get(s.currency) ?? 0) + val);
  }
  return Array.from(map.entries());
});
</script>

<template>
  <div class="space-y-4">
    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 flex items-center justify-between">
      <span class="text-xs text-[var(--text-secondary)]">
        {{ store.t("overview.monthly_subs") }}
      </span>
      <div class="flex gap-4 font-mono text-base font-semibold tabular-nums">
        <span v-if="monthlyTotals.length === 0" class="text-[var(--text-muted)]">—</span>
        <span v-for="[cur, val] in monthlyTotals" :key="cur">
          {{ val.toFixed(2) }} {{ cur }}
        </span>
      </div>
    </div>

    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)]">
      <div v-if="store.subscriptions.length === 0" class="p-8 text-center text-xs text-[var(--text-muted)]">
        {{
          store.settings.language === "tr"
            ? "Kayıtlı abonelik bulunmuyor."
            : "No subscriptions tracked yet."
        }}
      </div>
      <div v-else class="divide-y divide-[var(--border-subtle)]">
        <div
          v-for="sub in store.subscriptions"
          :key="sub.id"
          class="flex items-center justify-between px-3 py-2.5 text-xs"
        >
          <div class="flex items-center gap-2.5">
            <ProviderIcon
              :provider-id="store.accounts.find((a) => a.id === sub.account_id)?.provider_id ?? ''"
              :size="16"
            />
            <div>
              <div class="font-medium text-[var(--text-primary)]">
                {{ store.accounts.find((a) => a.id === sub.account_id)?.display_name }}
                <span class="ml-1 text-[var(--text-muted)]">· {{ sub.plan_name }}</span>
              </div>
              <div class="text-[11px] text-[var(--text-muted)]">
                {{ sub.billing_cycle }}
                <span v-if="sub.renewal_date">
                  · {{ store.settings.language === "tr" ? "Yenileme:" : "Renewal:" }}
                  {{ new Date(sub.renewal_date * 1000).toLocaleDateString() }}
                </span>
              </div>
            </div>
          </div>
          <div class="font-mono font-medium tabular-nums">
            {{ sub.price_amount.toFixed(2) }} {{ sub.currency }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
