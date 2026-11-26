<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { useAppStore } from "@/stores/appStore";

const props = defineProps<{
  resetAt: number | null;
}>();

const store = useAppStore();
const nowSec = ref(Math.floor(Date.now() / 1000));
let timer: number | undefined;

onMounted(() => {
  timer = window.setInterval(() => {
    nowSec.value = Math.floor(Date.now() / 1000);
  }, 15000);
});

onUnmounted(() => {
  if (timer) window.clearInterval(timer);
});

const formatted = computed(() => {
  if (!props.resetAt) return "—";
  const diff = props.resetAt - nowSec.value;
  if (diff <= 0) {
    return store.settings.language === "tr" ? "Yenilendi" : "Reset";
  }
  const days = Math.floor(diff / 86400);
  const hours = Math.floor((diff % 86400) / 3600);
  const mins = Math.floor((diff % 3600) / 60);
  if (days > 0) {
    return store.settings.language === "tr" ? `${days}g ${hours}s` : `${days}d ${hours}h`;
  }
  if (hours > 0) {
    return store.settings.language === "tr" ? `${hours}s ${mins}dk` : `${hours}h ${mins}m`;
  }
  return store.settings.language === "tr" ? `${mins}dk` : `${mins}m`;
});
</script>

<template>
  <span class="tabular-nums text-[11px] text-[var(--text-muted)]">{{ formatted }}</span>
</template>
