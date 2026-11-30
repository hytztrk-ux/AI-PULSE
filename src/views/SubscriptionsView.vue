<script setup lang="ts">
import { computed, ref } from "vue";
import { Plus, Pencil } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import type { Subscription } from "@/types";

const store = useAppStore();

const showForm = ref(false);
const saving = ref(false);
const accountId = ref("");
const planName = ref("Claude Max 20x");
const billingCycle = ref<"monthly" | "yearly" | "custom" | "free">("monthly");
const priceAmount = ref<number>(200);
const currency = ref("USD");
const renewalDateStr = ref("");
const autoRenew = ref(true);

const monthlyTotals = computed(() => {
  const map = new Map<string, number>();
  for (const s of store.subscriptions) {
    if (s.billing_cycle === "free") continue;
    const val = s.billing_cycle === "yearly" ? s.price_amount / 12 : s.price_amount;
    map.set(s.currency, (map.get(s.currency) ?? 0) + val);
  }
  return Array.from(map.entries());
});

function openNewForm() {
  const subAccounts = new Set(store.subscriptions.map((s) => s.account_id));
  const candidate =
    store.accounts.find((a) => !subAccounts.has(a.id)) ?? store.accounts[0];
  accountId.value = candidate?.id ?? "";
  planName.value = "Claude Max 20x";
  billingCycle.value = "monthly";
  priceAmount.value = 200;
  currency.value = "USD";
  renewalDateStr.value = "";
  autoRenew.value = true;
  showForm.value = true;
}

function openEditForm(sub: Subscription) {
  accountId.value = sub.account_id;
  planName.value = sub.plan_name;
  billingCycle.value = sub.billing_cycle;
  priceAmount.value = sub.price_amount;
  currency.value = sub.currency;
  renewalDateStr.value = sub.renewal_date
    ? new Date(sub.renewal_date * 1000).toISOString().slice(0, 10)
    : "";
  autoRenew.value = sub.auto_renew;
  showForm.value = true;
}

async function saveSubscription() {
  if (!accountId.value || !planName.value.trim()) return;
  saving.value = true;
  try {
    let renewalEpoch: number | null = null;
    if (renewalDateStr.value.trim()) {
      const ms = Date.parse(`${renewalDateStr.value.trim()}T00:00:00Z`);
      if (!Number.isNaN(ms)) {
        renewalEpoch = Math.floor(ms / 1000);
      }
    }
    await ipc.upsertSubscription(accountId.value, {
      plan_name: planName.value.trim(),
      billing_cycle: billingCycle.value,
      price_amount: Number(priceAmount.value) || 0,
      currency: currency.value,
      renewal_date: renewalEpoch,
      auto_renew: autoRenew.value,
      notes: null,
    });
    await store.refreshAll();
    showForm.value = false;
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="space-y-4">
    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3 flex flex-wrap items-center justify-between gap-3">
      <div class="flex items-center gap-4">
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

      <button
        class="inline-flex items-center gap-1.5 rounded bg-[var(--text-primary)] px-2.5 py-1 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90 disabled:opacity-40"
        :disabled="store.accounts.length === 0"
        @click="openNewForm"
      >
        <Plus class="h-3.5 w-3.5" />
        <span>
          {{
            store.settings.language === "tr"
              ? "Abonelik Ekle / Güncelle"
              : "Add / Edit Subscription"
          }}
        </span>
      </button>
    </div>

    <!-- Inline Subscription Editor -->
    <div
      v-if="showForm"
      class="rounded-md border border-[var(--border-strong)] bg-[var(--bg-surface)] p-3 space-y-3"
    >
      <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-5">
        <div>
          <label class="block text-[10px] text-[var(--text-muted)] mb-1">
            {{ store.settings.language === "tr" ? "Hesap" : "Account" }}
          </label>
          <select
            v-model="accountId"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs text-[var(--text-primary)]"
          >
            <option v-for="acc in store.accounts" :key="acc.id" :value="acc.id">
              {{ acc.display_name }}
            </option>
          </select>
        </div>

        <div>
          <label class="block text-[10px] text-[var(--text-muted)] mb-1">
            {{ store.settings.language === "tr" ? "Plan Adı" : "Plan Name" }}
          </label>
          <input
            v-model="planName"
            type="text"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs text-[var(--text-primary)]"
          />
        </div>

        <div>
          <label class="block text-[10px] text-[var(--text-muted)] mb-1">
            {{ store.settings.language === "tr" ? "Döngü" : "Cycle" }}
          </label>
          <select
            v-model="billingCycle"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs text-[var(--text-primary)]"
          >
            <option value="monthly">{{ store.settings.language === "tr" ? "Aylık" : "Monthly" }}</option>
            <option value="yearly">{{ store.settings.language === "tr" ? "Yıllık" : "Yearly" }}</option>
            <option value="custom">{{ store.settings.language === "tr" ? "Özel" : "Custom" }}</option>
            <option value="free">{{ store.settings.language === "tr" ? "Ücretsiz" : "Free" }}</option>
          </select>
        </div>

        <div>
          <label class="block text-[10px] text-[var(--text-muted)] mb-1">
            {{ store.settings.language === "tr" ? "Tutar & Para Birimi" : "Price & Currency" }}
          </label>
          <div class="flex gap-1.5">
            <input
              v-model.number="priceAmount"
              type="number"
              min="0"
              step="0.01"
              class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs font-mono text-[var(--text-primary)]"
            />
            <select
              v-model="currency"
              class="rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs text-[var(--text-primary)]"
            >
              <option value="USD">USD</option>
              <option value="EUR">EUR</option>
              <option value="TRY">TRY</option>
              <option value="CNY">CNY</option>
            </select>
          </div>
        </div>

        <div>
          <label class="block text-[10px] text-[var(--text-muted)] mb-1">
            {{ store.settings.language === "tr" ? "Yenileme Tarihi" : "Renewal Date" }}
          </label>
          <input
            v-model="renewalDateStr"
            type="date"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2 py-1.5 text-xs text-[var(--text-primary)]"
          />
        </div>
      </div>

      <div class="flex items-center justify-end gap-2">
        <button
          class="rounded border border-[var(--border-subtle)] px-2.5 py-1 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
          @click="showForm = false"
        >
          {{ store.t("actions.cancel") }}
        </button>
        <button
          class="rounded bg-[var(--text-primary)] px-3 py-1 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90 disabled:opacity-40"
          :disabled="saving || !accountId || !planName.trim()"
          @click="saveSubscription"
        >
          {{ store.t("actions.save") }}
        </button>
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
          <div class="flex items-center gap-2">
            <div class="font-mono font-medium tabular-nums">
              {{ sub.price_amount.toFixed(2) }} {{ sub.currency }}
            </div>
            <button
              class="rounded border border-[var(--border-subtle)] p-1 text-[var(--text-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
              :title="store.t('actions.edit')"
              @click="openEditForm(sub)"
            >
              <Pencil class="h-3 w-3" />
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
