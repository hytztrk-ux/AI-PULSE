<script setup lang="ts">
import { ref } from "vue";
import { Plus, Trash2 } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import QuotaBar from "@/components/common/QuotaBar.vue";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import type { QuotaUnit, WindowType } from "@/types";

const store = useAppStore();

const accountId = ref("");
const label = ref("5 Saatlik Kota");
const windowType = ref<WindowType>("five_hour");
const modelId = ref("");
const unit = ref<QuotaUnit>("messages");
const limitValue = ref<number>(100);
const usedValue = ref<number>(20);
const resetHours = ref<number>(5);

async function saveQuota() {
  const targetAcc = accountId.value || store.accounts[0]?.id;
  if (!targetAcc) return;
  const resetAt =
    resetHours.value > 0
      ? Math.floor(Date.now() / 1000) + resetHours.value * 3600
      : null;

  await ipc.upsertQuotaBucket(targetAcc, {
    bucket_key: `${windowType.value}_${modelId.value.trim() || "global"}`,
    label: label.value.trim() || windowType.value,
    category: "subscription_quota",
    window_type: windowType.value,
    model_id: modelId.value.trim() || null,
    unit: unit.value,
    limit_value: Number(limitValue.value),
    used_value: Number(usedValue.value),
    remaining_value: null,
    remaining_percent: null,
    reset_at: resetAt,
    data_status: "manual",
  });
  await store.refreshAll();
}

async function removeBucket(id: string) {
  await ipc.deleteQuotaBucket(id);
  await store.refreshAll();
}
</script>

<template>
  <div class="space-y-4">
    <!-- Dynamic manual / update form -->
    <div v-if="store.accounts.length > 0" class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 space-y-2.5">
      <div class="text-xs font-medium text-[var(--text-primary)]">
        {{ store.t("actions.add_quota") }}
      </div>
      <div class="grid grid-cols-2 gap-2 sm:grid-cols-4">
        <select
          v-model="accountId"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
        >
          <option v-for="acc in store.accounts" :key="acc.id" :value="acc.id">
            {{ acc.display_name }}
          </option>
        </select>
        <input
          v-model="label"
          type="text"
          placeholder="Kota adı"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
        />
        <select
          v-model="windowType"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
        >
          <option value="hourly">{{ store.t("windows.hourly") }}</option>
          <option value="five_hour">{{ store.t("windows.five_hour") }}</option>
          <option value="daily">{{ store.t("windows.daily") }}</option>
          <option value="weekly">{{ store.t("windows.weekly") }}</option>
          <option value="monthly">{{ store.t("windows.monthly") }}</option>
          <option value="custom">{{ store.t("windows.custom") }}</option>
        </select>
        <input
          v-model="modelId"
          type="text"
          placeholder="Model (opsiyonel)"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 font-mono text-xs"
        />
      </div>

      <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">
        <select
          v-model="unit"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
        >
          <option value="messages">MESSAGES</option>
          <option value="requests">REQUESTS</option>
          <option value="tokens">TOKENS</option>
          <option value="credits">CREDITS</option>
          <option value="percent">PERCENT</option>
        </select>
        <input
          v-model.number="limitValue"
          type="number"
          min="1"
          placeholder="Limit"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs tabular-nums"
        />
        <input
          v-model.number="usedValue"
          type="number"
          min="0"
          placeholder="Used"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs tabular-nums"
        />
        <input
          v-model.number="resetHours"
          type="number"
          min="0"
          placeholder="Reset (saat)"
          class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs tabular-nums"
        />
        <button
          class="inline-flex items-center justify-center gap-1 rounded bg-[var(--text-primary)] px-3 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90"
          @click="saveQuota"
        >
          <Plus class="h-3.5 w-3.5" />
          <span>{{ store.t("actions.save") }}</span>
        </button>
      </div>
    </div>

    <!-- Subscription Quotas List -->
    <div v-if="store.subscriptionQuotaBuckets.length === 0" class="rounded-md border border-dashed border-[var(--border-subtle)] p-8 text-center text-xs text-[var(--text-muted)]">
      {{
        store.settings.language === "tr"
          ? "Kayıtlı abonelik kotası bulunmuyor."
          : "No subscription quota buckets recorded yet."
      }}
    </div>

    <div v-else class="space-y-2">
      <div
        v-for="b in store.subscriptionQuotaBuckets"
        :key="b.id"
        class="flex items-center gap-2"
      >
        <div class="flex-1">
          <div class="mb-1 flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
            <ProviderIcon
              :provider-id="store.accounts.find((a) => a.id === b.account_id)?.provider_id ?? ''"
              :size="12"
            />
            <span>{{ store.accounts.find((a) => a.id === b.account_id)?.display_name }}</span>
          </div>
          <QuotaBar :bucket="b" />
        </div>
        <button
          class="mt-5 rounded border border-[var(--border-subtle)] p-2 text-[var(--text-muted)] hover:text-red-400"
          @click="removeBucket(b.id)"
        >
          <Trash2 class="h-3.5 w-3.5" />
        </button>
      </div>
    </div>
  </div>
</template>
