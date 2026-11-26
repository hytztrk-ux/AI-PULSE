<script setup lang="ts">
import { ref } from "vue";
import { Plus } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import QuotaBar from "@/components/common/QuotaBar.vue";

const store = useAppStore();

const accountId = ref("");
const modelId = ref("gpt-4.1");
const spendAmount = ref<number>(0);
const balanceRemaining = ref<number>(10);
const currency = ref("USD");

async function addSpendRecord() {
  const target = accountId.value || store.accounts[0]?.id;
  if (!target) return;
  const now = Math.floor(Date.now() / 1000);
  await ipc.recordApiSpend({
    account_id: target,
    period_start: now - 86400,
    period_end: now,
    model_id: modelId.value.trim() || null,
    input_tokens: null,
    output_tokens: null,
    cached_tokens: null,
    request_count: null,
    spend_amount: Number(spendAmount.value),
    balance_remaining: Number(balanceRemaining.value),
    currency: currency.value,
    data_status: "manual",
  });
  await store.refreshAll();
}
</script>

<template>
  <div class="space-y-4">
    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2 text-[11px] text-[var(--text-secondary)]">
      {{
        store.settings.language === "tr"
          ? "API kredi bakiyeleri ve harcamaları, sabit abonelik kotalarından kesinlikle ayrı tutulur."
          : "API credit balances and pay-as-you-go spend are strictly separated from subscription quotas."
      }}
    </div>

    <div v-if="store.accounts.length > 0" class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 space-y-2">
      <div class="text-xs font-medium text-[var(--text-primary)]">
        {{ store.t("actions.add_spend") }}
      </div>
      <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">
        <select
          v-model="accountId"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
        >
          <option v-for="acc in store.accounts" :key="acc.id" :value="acc.id">
            {{ acc.display_name }}
          </option>
        </select>
        <input
          v-model="modelId"
          type="text"
          placeholder="Model"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 font-mono text-xs"
        />
        <input
          v-model.number="spendAmount"
          type="number"
          step="0.01"
          placeholder="Spend"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs tabular-nums"
        />
        <input
          v-model.number="balanceRemaining"
          type="number"
          step="0.01"
          placeholder="Balance"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs tabular-nums"
        />
        <button
          class="inline-flex items-center justify-center gap-1 rounded bg-[var(--text-primary)] px-3 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90"
          @click="addSpendRecord"
        >
          <Plus class="h-3.5 w-3.5" />
          <span>{{ store.t("actions.save") }}</span>
        </button>
      </div>
    </div>

    <div v-if="store.apiBalanceBuckets.length > 0" class="grid grid-cols-1 gap-2 md:grid-cols-2">
      <QuotaBar v-for="b in store.apiBalanceBuckets" :key="b.id" :bucket="b" />
    </div>

    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)]">
      <div v-if="store.apiSpendRecords.length === 0" class="p-8 text-center text-xs text-[var(--text-muted)]">
        {{
          store.settings.language === "tr"
            ? "Henüz API harcama kaydı yok."
            : "No API spend records yet."
        }}
      </div>
      <div v-else class="divide-y divide-[var(--border-subtle)] text-xs">
        <div
          v-for="r in store.apiSpendRecords"
          :key="r.id"
          class="flex items-center justify-between px-3 py-2"
        >
          <div>
            <span class="font-medium text-[var(--text-primary)]">
              {{ store.accounts.find((a) => a.id === r.account_id)?.display_name ?? r.account_id }}
            </span>
            <span v-if="r.model_id" class="ml-2 font-mono text-[11px] text-[var(--text-muted)]">
              {{ r.model_id }}
            </span>
          </div>
          <div class="flex items-center gap-4 font-mono tabular-nums">
            <span class="text-[var(--text-secondary)]">
              {{ store.settings.language === "tr" ? "Harcama:" : "Spend:" }}
              {{ r.spend_amount !== null ? `${r.spend_amount.toFixed(2)} ${r.currency}` : "—" }}
            </span>
            <span class="text-emerald-400">
              {{ store.settings.language === "tr" ? "Bakiye:" : "Balance:" }}
              {{ r.balance_remaining !== null ? `${r.balance_remaining.toFixed(2)} ${r.currency}` : "—" }}
            </span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
