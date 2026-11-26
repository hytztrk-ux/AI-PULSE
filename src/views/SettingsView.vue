<script setup lang="ts">
import { onMounted, ref } from "vue";
import { Download, Upload, Cpu, ShieldCheck, RefreshCw } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import type { AppSettings, SnapCorner, UpdateCheckResult } from "@/types";

const store = useAppStore();
const importStatus = ref<string | null>(null);
const manifestUrl = ref("");
const updateResult = ref<UpdateCheckResult | null>(null);

onMounted(() => {
  store.refreshMemoryStats();
});

function cloneSettings(): AppSettings {
  return JSON.parse(JSON.stringify(store.settings));
}

async function patch(mutator: (s: AppSettings) => void) {
  const next = cloneSettings();
  mutator(next);
  await store.saveSettings(next);
}

async function snap(corner: SnapCorner) {
  const updated = await ipc.widgetSnap(corner);
  store.settings = updated;
}

async function exportSettings() {
  const json = await ipc.exportSettingsJson();
  const blob = new Blob([json], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = "ai-pulse-settings.json";
  a.click();
  URL.revokeObjectURL(url);
}

async function onImportFile(e: Event) {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  const text = await file.text();
  try {
    const saved = await ipc.importSettingsJson(text);
    store.settings = saved;
    importStatus.value = store.settings.language === "tr" ? "Ayarlar içe aktarıldı." : "Settings imported.";
  } catch (err) {
    importStatus.value = String(err);
  }
}

async function checkUpdates() {
  updateResult.value = await ipc.checkForUpdates(manifestUrl.value.trim() || undefined);
}
</script>

<template>
  <div class="space-y-4">
    <!-- Appearance & Language -->
    <section class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3.5 space-y-3">
      <h3 class="text-xs font-semibold text-[var(--text-primary)]">
        {{ store.t("settings.appearance") }}
      </h3>
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <div>
          <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
            {{ store.t("settings.theme") }}
          </label>
          <select
            :value="store.settings.theme"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
            @change="patch((s) => (s.theme = ($event.target as HTMLSelectElement).value as AppSettings['theme']))"
          >
            <option value="dark">{{ store.t("settings.theme_dark") }}</option>
            <option value="light">{{ store.t("settings.theme_light") }}</option>
            <option value="system">{{ store.t("settings.theme_system") }}</option>
          </select>
        </div>
        <div>
          <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
            {{ store.t("settings.language") }}
          </label>
          <select
            :value="store.settings.language"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
            @change="patch((s) => (s.language = ($event.target as HTMLSelectElement).value as AppSettings['language']))"
          >
            <option value="tr">Türkçe</option>
            <option value="en">English</option>
          </select>
        </div>
      </div>
    </section>

    <!-- Desktop Widget -->
    <section class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3.5 space-y-3">
      <h3 class="text-xs font-semibold text-[var(--text-primary)]">
        {{ store.t("widget.title") }}
      </h3>

      <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 text-xs">
        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.visible") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.visible"
            @change="patch((s) => (s.widget.visible = !s.widget.visible))"
          />
        </label>

        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.always_on_top") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.always_on_top"
            @change="patch((s) => (s.widget.always_on_top = !s.widget.always_on_top))"
          />
        </label>

        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.is_pinned") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.is_pinned"
            @change="patch((s) => (s.widget.is_pinned = !s.widget.is_pinned))"
          />
        </label>

        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.click_through") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.click_through"
            @change="patch((s) => (s.widget.click_through = !s.widget.click_through))"
          />
        </label>

        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.auto_fade") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.auto_fade_on_hover"
            @change="patch((s) => (s.widget.auto_fade_on_hover = !s.widget.auto_fade_on_hover))"
          />
        </label>

        <label class="flex items-center justify-between rounded border border-[var(--border-subtle)] px-3 py-2">
          <span>{{ store.t("widget.skip_taskbar") }}</span>
          <input
            type="checkbox"
            :checked="store.settings.widget.skip_taskbar"
            @change="patch((s) => (s.widget.skip_taskbar = !s.widget.skip_taskbar))"
          />
        </label>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 pt-1">
        <div>
          <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
            {{ store.t("widget.view_mode") }}
          </label>
          <select
            :value="store.settings.widget.view_mode"
            class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
            @change="patch((s) => (s.widget.view_mode = ($event.target as HTMLSelectElement).value as AppSettings['widget']['view_mode']))"
          >
            <option value="pill">{{ store.t("widget.mode_pill") }}</option>
            <option value="compact">{{ store.t("widget.mode_compact") }}</option>
            <option value="expanded">{{ store.t("widget.mode_expanded") }}</option>
          </select>
        </div>

        <div>
          <label class="mb-1 flex justify-between text-[11px] text-[var(--text-muted)]">
            <span>{{ store.t("widget.opacity") }}</span>
            <span class="font-mono tabular-nums">{{ Math.round(store.settings.widget.opacity * 100) }}%</span>
          </label>
          <input
            type="range"
            min="0.35"
            max="1"
            step="0.05"
            :value="store.settings.widget.opacity"
            class="w-full accent-zinc-200"
            @change="patch((s) => (s.widget.opacity = Number(($event.target as HTMLInputElement).value)))"
          />
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-2 pt-1">
        <span class="text-[11px] text-[var(--text-muted)]">{{ store.t("widget.snap_corners") }}:</span>
        <button
          v-for="c in ['top_left', 'top_right', 'bottom_left', 'bottom_right'] as const"
          :key="c"
          class="rounded border border-[var(--border-subtle)] px-2 py-1 text-[11px] hover:bg-[var(--bg-elevated)]"
          @click="snap(c)"
        >
          {{ c }}
        </button>
      </div>
    </section>

    <!-- Sync & System Tray -->
    <section class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3.5 space-y-2.5">
      <h3 class="text-xs font-semibold text-[var(--text-primary)]">
        {{ store.t("settings.sync_tray") }}
      </h3>

      <div>
        <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
          {{ store.t("settings.sync_interval") }}
        </label>
        <select
          :value="store.settings.sync_interval_minutes"
          class="w-48 rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
          @change="patch((s) => (s.sync_interval_minutes = Number(($event.target as HTMLSelectElement).value)))"
        >
          <option :value="1">1 {{ store.t("settings.minutes") }}</option>
          <option :value="5">5 {{ store.t("settings.minutes") }}</option>
          <option :value="10">10 {{ store.t("settings.minutes") }}</option>
          <option :value="15">15 {{ store.t("settings.minutes") }}</option>
          <option :value="30">30 {{ store.t("settings.minutes") }}</option>
          <option :value="0">{{ store.t("settings.manual_only") }}</option>
        </select>
      </div>

      <label class="flex items-center justify-between text-xs py-1">
        <span>{{ store.t("settings.minimize_to_tray") }}</span>
        <input
          type="checkbox"
          :checked="store.settings.minimize_to_tray"
          @change="patch((s) => (s.minimize_to_tray = !s.minimize_to_tray))"
        />
      </label>

      <label class="flex items-center justify-between text-xs py-1">
        <span>{{ store.t("settings.release_memory") }}</span>
        <input
          type="checkbox"
          :checked="store.settings.release_memory_on_close"
          @change="patch((s) => (s.release_memory_on_close = !s.release_memory_on_close))"
        />
      </label>

      <label class="flex items-center justify-between text-xs py-1">
        <span>{{ store.t("settings.autostart") }}</span>
        <input
          type="checkbox"
          :checked="store.settings.autostart"
          @change="patch((s) => (s.autostart = !s.autostart))"
        />
      </label>

      <label class="flex items-center justify-between text-xs py-1">
        <span>{{ store.t("settings.cli_opt_in") }}</span>
        <input
          type="checkbox"
          :checked="store.settings.cli_local_opt_in"
          @change="patch((s) => (s.cli_local_opt_in = !s.cli_local_opt_in))"
        />
      </label>
    </section>

    <!-- Security, Memory & Data -->
    <section class="rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] p-3.5 space-y-3">
      <div class="flex items-center justify-between">
        <h3 class="text-xs font-semibold text-[var(--text-primary)]">
          {{ store.t("settings.security") }}
        </h3>
        <div class="flex items-center gap-1.5 text-[11px] font-mono tabular-nums text-[var(--text-secondary)]">
          <Cpu class="h-3.5 w-3.5" />
          <span v-if="store.memoryStats">
            WS: {{ store.memoryStats.working_set_mb }} MB · Private: {{ store.memoryStats.private_mb }} MB
          </span>
        </div>
      </div>

      <div class="flex items-center gap-2 text-[11px] text-[var(--text-muted)]">
        <ShieldCheck class="h-3.5 w-3.5 text-emerald-500" />
        <span>{{ store.t("settings.telemetry_off") }}</span>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          class="inline-flex items-center gap-1.5 rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs hover:bg-[var(--bg-elevated)]"
          @click="exportSettings"
        >
          <Download class="h-3.5 w-3.5" />
          <span>{{ store.t("actions.export_json") }}</span>
        </button>

        <label class="inline-flex cursor-pointer items-center gap-1.5 rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs hover:bg-[var(--bg-elevated)]">
          <Upload class="h-3.5 w-3.5" />
          <span>{{ store.t("actions.import_json") }}</span>
          <input type="file" accept="application/json" class="hidden" @change="onImportFile" />
        </label>

        <span v-if="importStatus" class="text-[11px] text-emerald-400">{{ importStatus }}</span>
      </div>

      <div class="border-t border-[var(--border-subtle)] pt-3 space-y-2">
        <div class="flex flex-wrap items-center gap-2">
          <input
            v-model="manifestUrl"
            type="url"
            placeholder="https://... (İsteğe bağlı güncelleme manifest URL)"
            class="flex-1 min-w-[220px] rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
          />
          <button
            class="inline-flex items-center gap-1.5 rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs hover:bg-[var(--bg-elevated)]"
            @click="checkUpdates"
          >
            <RefreshCw class="h-3.5 w-3.5" />
            <span>{{ store.settings.language === "tr" ? "Güncellemeleri Kontrol Et" : "Check for Updates" }}</span>
          </button>
        </div>
        <div v-if="updateResult" class="text-[11px] text-[var(--text-secondary)]">
          v{{ updateResult.current_version }} · {{ updateResult.status }}
          <span v-if="updateResult.latest_version"> ({{ updateResult.latest_version }})</span>
          <span v-if="updateResult.notes"> — {{ updateResult.notes }}</span>
        </div>
      </div>
    </section>
  </div>
</template>
