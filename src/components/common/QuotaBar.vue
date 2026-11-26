<script setup lang="ts">
import { computed } from "vue";
import StatusBadge from "./StatusBadge.vue";
import DataStatusPill from "./DataStatusPill.vue";
import CountdownText from "./CountdownText.vue";
import { useAppStore } from "@/stores/appStore";
import type { QuotaBucket } from "@/types";

const props = defineProps<{
  bucket: QuotaBucket;
}>();

const store = useAppStore();

const barColor = computed(() => {
  switch (props.bucket.health_level) {
    case "healthy":
      return "bg-emerald-500";
    case "moderate":
      return "bg-yellow-500";
    case "low":
      return "bg-orange-500";
    case "critical":
      return "bg-red-500";
    default:
      return "bg-zinc-600";
  }
});

const widthPct = computed(() => {
  if (props.bucket.remaining_percent === null || props.bucket.remaining_percent === undefined) {
    return 0;
  }
  return Math.max(0, Math.min(100, props.bucket.remaining_percent));
});

const unitSummary = computed(() => {
  const b = props.bucket;
  const unit = b.unit.toUpperCase();
  if (b.remaining_value !== null && b.limit_value !== null) {
    return `${b.remaining_value} / ${b.limit_value} ${unit}`;
  }
  if (b.used_value !== null && b.limit_value !== null) {
    return `${b.used_value} / ${b.limit_value} ${unit}`;
  }
  if (b.remaining_value !== null) {
    return `${b.remaining_value} ${unit}`;
  }
  return "—";
});
</script>

<template>
  <div class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2.5">
    <div class="flex items-center justify-between gap-2">
      <div class="flex items-center gap-2 min-w-0">
        <span class="truncate font-medium text-[var(--text-primary)]">{{ bucket.label }}</span>
        <span class="text-[11px] text-[var(--text-muted)]">
          {{ store.t(`windows.${bucket.window_type}`) }}
        </span>
        <span
          v-if="bucket.model_id"
          class="rounded border border-[var(--border-subtle)] px-1.5 py-0.5 text-[10px] font-mono text-[var(--text-secondary)]"
        >
          {{ bucket.model_id }}
        </span>
      </div>
      <div class="flex items-center gap-1.5 shrink-0">
        <DataStatusPill :status="bucket.data_status" />
        <StatusBadge :level="bucket.health_level" :percent="bucket.remaining_percent" />
      </div>
    </div>

    <div class="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
      <div
        class="h-full rounded-full transition-all duration-300"
        :class="barColor"
        :style="{ width: `${widthPct}%` }"
      />
    </div>

    <div class="mt-1.5 flex items-center justify-between text-[11px] text-[var(--text-muted)]">
      <span class="tabular-nums">{{ unitSummary }}</span>
      <div class="flex items-center gap-1">
        <span>{{ store.settings.language === "tr" ? "Yenilenme:" : "Resets in:" }}</span>
        <CountdownText :reset-at="bucket.reset_at" />
      </div>
    </div>
  </div>
</template>
