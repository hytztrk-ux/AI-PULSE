<script setup lang="ts">
import { computed } from "vue";
import { useAppStore } from "@/stores/appStore";
import type { DataStatus } from "@/types";

const props = defineProps<{
  status: DataStatus;
}>();

const store = useAppStore();

const pillClass = computed(() => {
  switch (props.status) {
    case "verified":
      return "text-emerald-400 border-emerald-500/25";
    case "estimated":
      return "text-amber-400 border-amber-500/25";
    case "manual":
      return "text-zinc-300 border-zinc-500/30";
    case "disconnected":
      return "text-red-400 border-red-500/25";
    default:
      return "text-zinc-400 border-zinc-500/25";
  }
});
</script>

<template>
  <span
    class="inline-flex items-center rounded border px-1.5 py-0.5 text-[10px] tracking-tight bg-[var(--bg-canvas)]"
    :class="pillClass"
  >
    {{ store.t(`data_status.${status}`) }}
  </span>
</template>
