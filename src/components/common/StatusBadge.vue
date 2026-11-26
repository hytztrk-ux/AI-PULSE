<script setup lang="ts">
import { computed } from "vue";
import { useAppStore } from "@/stores/appStore";
import type { HealthLevel } from "@/types";

const props = defineProps<{
  level: HealthLevel;
  percent?: number | null;
}>();

const store = useAppStore();

const colorStyle = computed(() => {
  switch (props.level) {
    case "healthy":
      return { dot: "bg-emerald-500", text: "text-emerald-400", border: "border-emerald-500/25" };
    case "moderate":
      return { dot: "bg-yellow-500", text: "text-yellow-400", border: "border-yellow-500/25" };
    case "low":
      return { dot: "bg-orange-500", text: "text-orange-400", border: "border-orange-500/25" };
    case "critical":
      return { dot: "bg-red-500", text: "text-red-400", border: "border-red-500/25" };
    default:
      return { dot: "bg-zinc-500", text: "text-zinc-400", border: "border-zinc-500/25" };
  }
});

const label = computed(() => store.t(`health.${props.level}`));
</script>

<template>
  <span
    class="inline-flex items-center gap-1.5 rounded border px-1.5 py-0.5 text-[11px] font-medium bg-[var(--bg-elevated)]"
    :class="[colorStyle.border, colorStyle.text]"
  >
    <span class="h-1.5 w-1.5 rounded-full" :class="colorStyle.dot" />
    <span>{{ label }}</span>
    <span v-if="percent !== null && percent !== undefined" class="tabular-nums opacity-90">
      {{ Math.round(percent) }}%
    </span>
  </span>
</template>
