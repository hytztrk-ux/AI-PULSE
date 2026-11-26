<script setup lang="ts">
import { computed, ref } from "vue";
import { GripVertical, Trash2, Plus, Eye, EyeOff, FolderPlus, RefreshCw } from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import DataStatusPill from "@/components/common/DataStatusPill.vue";

const store = useAppStore();
const selectedGroup = ref<string>("all");
const newGroupName = ref("");
const draggingId = ref<string | null>(null);

const filteredAccounts = computed(() => {
  if (selectedGroup.value === "all") return store.accounts;
  return store.accounts.filter((a) => a.group_id === selectedGroup.value);
});

async function addGroup() {
  const name = newGroupName.value.trim();
  if (!name) return;
  await ipc.createGroup(name);
  newGroupName.value = "";
  await store.refreshAll();
}

async function toggleEnabled(id: string, current: boolean) {
  await ipc.updateAccount({ id, is_enabled: !current });
  await store.refreshAll();
}

async function toggleWidget(id: string, current: boolean) {
  await ipc.updateAccount({ id, show_in_widget: !current });
  await store.refreshAll();
}

async function removeAccount(id: string) {
  await ipc.deleteAccount(id);
  await store.refreshAll();
}

function onDragStart(id: string) {
  draggingId.value = id;
}

async function onDrop(targetId: string) {
  if (!draggingId.value || draggingId.value === targetId) return;
  const ids = store.accounts.map((a) => a.id);
  const fromIdx = ids.indexOf(draggingId.value);
  const toIdx = ids.indexOf(targetId);
  if (fromIdx === -1 || toIdx === -1) return;
  ids.splice(toIdx, 0, ids.splice(fromIdx, 1)[0]);
  draggingId.value = null;
  await ipc.reorderAccounts(ids);
  await store.refreshAll();
}
</script>

<template>
  <div class="space-y-4">
    <!-- Toolbar -->
    <div class="flex flex-wrap items-center justify-between gap-2">
      <div class="flex flex-wrap items-center gap-1.5">
        <button
          class="rounded border px-2.5 py-1 text-xs transition"
          :class="
            selectedGroup === 'all'
              ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
              : 'border-[var(--border-subtle)] text-[var(--text-muted)]'
          "
          @click="selectedGroup = 'all'"
        >
          {{ store.t("accounts.all_groups") }} ({{ store.accounts.length }})
        </button>
        <button
          v-for="g in store.groups"
          :key="g.id"
          class="rounded border px-2.5 py-1 text-xs transition"
          :class="
            selectedGroup === g.id
              ? 'border-[var(--border-strong)] bg-[var(--bg-elevated)] text-[var(--text-primary)]'
              : 'border-[var(--border-subtle)] text-[var(--text-muted)]'
          "
          @click="selectedGroup = g.id"
        >
          {{ g.name }}
        </button>

        <div class="ml-2 flex items-center gap-1">
          <input
            v-model="newGroupName"
            type="text"
            :placeholder="store.t('accounts.new_group')"
            class="w-28 rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs outline-none focus:border-[var(--border-strong)]"
            @keyup.enter="addGroup"
          />
          <button
            class="rounded border border-[var(--border-subtle)] p-1 text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
            @click="addGroup"
          >
            <FolderPlus class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <button
        class="inline-flex items-center gap-1.5 rounded bg-[var(--text-primary)] px-3 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90"
        @click="store.showAddModal = true"
      >
        <Plus class="h-3.5 w-3.5" />
        <span>{{ store.t("actions.add_account") }}</span>
      </button>
    </div>

    <p class="text-[11px] text-[var(--text-muted)]">
      {{ store.t("accounts.drag_hint") }} · {{ store.t("accounts.delete_confirm") }}
    </p>

    <!-- List -->
    <div class="space-y-2">
      <div
        v-for="acc in filteredAccounts"
        :key="acc.id"
        draggable="true"
        class="flex items-center justify-between gap-3 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-surface)] px-3 py-2.5 transition hover:border-[var(--border-strong)]"
        :class="{ 'opacity-50': !acc.is_enabled }"
        @dragstart="onDragStart(acc.id)"
        @dragover.prevent
        @drop="onDrop(acc.id)"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <GripVertical class="h-4 w-4 shrink-0 cursor-grab text-[var(--text-muted)]" />
          <ProviderIcon :provider-id="acc.provider_id" :size="16" />
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span class="truncate text-xs font-medium text-[var(--text-primary)]">
                {{ acc.display_name }}
              </span>
              <span class="text-[10px] text-[var(--text-muted)]">
                {{ store.providerMap.get(acc.provider_id)?.display_name }}
              </span>
            </div>
            <div class="flex items-center gap-2 text-[11px] text-[var(--text-muted)]">
              <span>{{ acc.auth_method }}</span>
              <span v-if="acc.account_identifier">· {{ acc.account_identifier }}</span>
              <span v-if="acc.region">· {{ acc.region }}</span>
              <span v-if="acc.last_sync_at">
                · {{ new Date(acc.last_sync_at * 1000).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) }}
              </span>
            </div>
            <div v-if="acc.last_error_code" class="truncate text-[10px] text-amber-400/90 max-w-md">
              {{ acc.last_error_code }}
            </div>
          </div>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          <button
            class="rounded border border-[var(--border-subtle)] p-1.5 text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
            :title="store.t('actions.sync_all')"
            :disabled="store.syncing"
            @click="store.triggerSyncAccount(acc.id)"
          >
            <RefreshCw class="h-3.5 w-3.5" :class="{ 'animate-spin': store.syncing }" />
          </button>
          <DataStatusPill
            :status="
              acc.connection_status === 'connected'
                ? 'verified'
                : acc.connection_status === 'manual_only'
                ? 'manual'
                : 'unavailable'
            "
          />

          <button
            class="rounded border border-[var(--border-subtle)] p-1.5 text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
            :title="store.t('accounts.widget_visible')"
            @click="toggleWidget(acc.id, acc.show_in_widget)"
          >
            <Eye v-if="acc.show_in_widget" class="h-3.5 w-3.5" />
            <EyeOff v-else class="h-3.5 w-3.5 text-[var(--text-muted)]" />
          </button>

          <button
            class="rounded border border-[var(--border-subtle)] px-2 py-1 text-[11px]"
            :class="acc.is_enabled ? 'text-emerald-400' : 'text-[var(--text-muted)]'"
            @click="toggleEnabled(acc.id, acc.is_enabled)"
          >
            {{ acc.is_enabled ? store.t("accounts.enabled") : store.t("accounts.disabled") }}
          </button>

          <button
            class="rounded border border-[var(--border-subtle)] p-1.5 text-red-400 hover:bg-red-500/10"
            :title="store.t('actions.delete')"
            @click="removeAccount(acc.id)"
          >
            <Trash2 class="h-3.5 w-3.5" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
