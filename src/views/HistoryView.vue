<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { Download } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";

const store = useAppStore();
const rangeDays = ref<1 | 7 | 30>(7);

onMounted(() => store.loadSnapshots(rangeDays.value));
watch(rangeDays, (d) => store.loadSnapshots(d));

const chartBars = computed(() => {
  const list = store.usageSnapshots.slice(-30);
  return list.map((s) => ({
    id: s.id,
    label: new Date(s.recorded_at * 1000).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
    }),
    pct: s.remaining_percent ?? 0,
    bucket: s.bucket_key,
    accountName:
      store.accounts.find((a) => a.id === s.account_id)?.display_name ?? s.account_id,
  }));
});

function downloadBlob(filename: string, content: string, mime: string) {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}

function exportCsv() {
  const header = "id,account_id,bucket_key,category,unit,used_value,remaining_value,remaining_percent,data_status,recorded_at\n";
  const rows = store.usageSnapshots
    .map(
      (s) =>
        `${s.id},${s.account_id},${s.bucket_key},${s.category},${s.unit},${s.used_value ?? ""},${s.remaining_value ?? ""},${s.remaining_percent ?? ""},${s.data_status},${s.recorded_at}`
    )
    .join("\n");
  downloadBlob("ai-pulse-history.csv", header + rows, "text/csv;charset=utf-8");
}

function exportJson() {
  downloadBlob(
    "ai-pulse-history.json",
    JSON.stringify(store.usageSnapshots, null, 2),
    "application/json"
  );
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex items-center gap-1.5">
        <button
          v-for="d in [1, 7, 30] as const"
          :key="d"
          class="rounded border px-2.5 py-1 text-xs"
          :class="
            rangeDays === d
              ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
              : 'border-[var(--border-subtle)] text-[var(--text-muted)]'
          "
          @click="rangeDays = d"
        >
          {{
            d === 1
              ? store.settings.language === "tr" ? "Günlük (24s)" : "Daily (24h)"
              : d === 7
              ? store.settings.language === "tr" ? "Haftalık (7g)" : "Weekly (7d)"
              : store.settings.language === "tr" ? "Aylık (30g)" : "Monthly (30d)"
          }}
        </button>
      </div>

      <div class="flex items-center gap-2">
        <button
          class="inline-flex items-center gap-1.5 rounded border border-[var(--border-subtle)] px-2.5 py-1 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
          @click="exportCsv"
        >
          <Download class="h-3.5 w-3.5" />
          <span>CSV</span>
        </button>
        <button
          class="inline-flex items-center gap-1.5 rounded border border-[var(--border-subtle)] px-2.5 py-1 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
          @click="exportJson"
        >
          <Download class="h-3.5 w-3.5" />
          <span>JSON</span>
        </button>
      </div>
    </div>

    <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-4">
      <div v-if="chartBars.length === 0" class="py-10 text-center text-xs text-[var(--text-muted)]">
        {{
          store.settings.language === "tr"
            ? "Seçilen aralıkta henüz kaydedilmiş kullanım anlık görüntüsü bulunmuyor."
            : "No usage snapshots recorded in the selected time range yet."
        }}
      </div>
      <div v-else class="space-y-3">
        <div class="flex h-36 items-end gap-1.5 border-b border-[var(--border-subtle)] pb-2">
          <div
            v-for="bar in chartBars"
            :key="bar.id"
            class="group relative flex-1 flex flex-col items-center justify-end h-full"
            :title="`${bar.accountName} · ${bar.bucket}: ${Math.round(bar.pct)}%`"
          >
            <div
              class="w-full max-w-[18px] rounded-t bg-zinc-400/70 transition-all group-hover:bg-zinc-200"
              :style="{ height: `${Math.max(4, bar.pct)}%` }"
            />
          </div>
        </div>

        <div class="max-h-56 overflow-y-auto divide-y divide-[var(--border-subtle)] text-xs">
          <div
            v-for="s in [...store.usageSnapshots].reverse().slice(0, 40)"
            :key="s.id"
            class="flex items-center justify-between py-1.5"
          >
            <div class="flex items-center gap-2">
              <span class="font-medium text-[var(--text-primary)]">
                {{ store.accounts.find((a) => a.id === s.account_id)?.display_name ?? s.account_id }}
              </span>
              <span class="text-[var(--text-muted)]">{{ s.bucket_key }}</span>
            </div>
            <div class="flex items-center gap-3 font-mono tabular-nums text-[11px]">
              <span>{{ s.remaining_percent !== null ? `${Math.round(s.remaining_percent)}%` : "—" }}</span>
              <span class="text-[var(--text-muted)]">
                {{ new Date(s.recorded_at * 1000).toLocaleString() }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
