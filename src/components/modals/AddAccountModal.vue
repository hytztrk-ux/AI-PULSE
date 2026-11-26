<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import {
  X,
  ShieldCheck,
  Info,
  Sparkles,
  ExternalLink,
  Terminal,
  KeyRound,
  Check,
  Zap,
} from "lucide-vue-next";
import { useAppStore } from "@/stores/appStore";
import { ipc } from "@/services/ipc";
import ProviderIcon from "@/components/common/ProviderIcon.vue";
import type {
  AccountMode,
  AuthMethod,
  DiscoveredItem,
  ProviderMetadata,
  QuickPreset,
  QuotaUnit,
  WindowType,
} from "@/types";

const store = useAppStore();
const emit = defineEmits<{ (e: "close"): void }>();

type ModalTab = "scan" | "presets" | "custom";
const activeTab = ref<ModalTab>("scan");

// Auto-discovery state
const scanning = ref(false);
const discovered = ref<DiscoveredItem[]>([]);
const selectedIds = ref<string[]>([]);
const hookInstalledPath = ref<string | null>(null);

// Presets state
const presets = ref<QuickPreset[]>([]);
const oauthProviderForFlow = ref<string | null>(null);
const oauthClientId = ref("");
const oauthTokenInput = ref("");

// Custom / Advanced tab state
const step = ref<1 | 2>(1);
const search = ref("");
const selectedProvider = ref<ProviderMetadata | null>(null);

const displayName = ref("");
const accountIdentifier = ref("");
const accountMode = ref<AccountMode>("subscription");
const authMethod = ref<AuthMethod>("manual");
const secret = ref("");
const region = ref("");
const groupId = ref<string>("");
const orgName = ref("");
const teamId = ref("");
const projectId = ref("");
const statuslineSnippet = ref("");
const showInWidget = ref(true);

const includeSub = ref(true);
const planName = ref("");
const billingCycle = ref<"monthly" | "yearly" | "free">("monthly");
const priceAmount = ref<number>(20);
const currency = ref("USD");

const includeManualQuota = ref(false);
const manualWindow = ref<WindowType>("five_hour");
const manualUnit = ref<QuotaUnit>("percent");
const manualLimit = ref<number>(100);
const manualUsed = ref<number>(0);

const submitting = ref(false);
const errorMsg = ref<string | null>(null);

const isTr = computed(() => store.settings.language === "tr");

async function runScan() {
  scanning.value = true;
  errorMsg.value = null;
  try {
    const items = await ipc.scanLocalEnvironment();
    discovered.value = items;
    selectedIds.value = items.filter((i) => !i.already_added).map((i) => i.id);
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    scanning.value = false;
  }
}

onMounted(async () => {
  await Promise.all([
    runScan(),
    ipc
      .listQuickPresets()
      .then((p) => {
        presets.value = p;
      })
      .catch(() => {}),
  ]);
});

async function connectSelectedDiscovered() {
  if (selectedIds.value.length === 0) return;
  submitting.value = true;
  errorMsg.value = null;
  try {
    await ipc.connectDiscoveredItems(selectedIds.value);
    await store.refreshAll();
    emit("close");
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    submitting.value = false;
  }
}

async function installHookNow() {
  errorMsg.value = null;
  try {
    hookInstalledPath.value = await ipc.installClaudeCodeHook();
    await store.refreshAll();
  } catch (err) {
    errorMsg.value = String(err);
  }
}

async function connectPreset(preset: QuickPreset, auth: AuthMethod) {
  errorMsg.value = null;
  if (auth === "oauth") {
    oauthProviderForFlow.value = preset.provider_id;
    selectedProvider.value = store.providerMap.get(preset.provider_id) ?? null;
    displayName.value = preset.title;
    return;
  }
  if (auth === "api_key" || auth === "admin_key") {
    const p = store.providerMap.get(preset.provider_id);
    if (p) {
      pickProvider(p);
      authMethod.value = auth;
      activeTab.value = "custom";
    }
    return;
  }
  submitting.value = true;
  try {
    await ipc.quickConnectPreset(preset.id, auth);
    await store.refreshAll();
    emit("close");
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    submitting.value = false;
  }
}

async function launchOauthBrowser() {
  if (!oauthProviderForFlow.value) return;
  errorMsg.value = null;
  try {
    await ipc.launchOauth2Authorize(oauthProviderForFlow.value, oauthClientId.value.trim());
  } catch (err) {
    errorMsg.value = String(err);
  }
}

async function saveOauthToken() {
  if (!oauthProviderForFlow.value) return;
  submitting.value = true;
  errorMsg.value = null;
  try {
    await store.createAccount({
      provider_id: oauthProviderForFlow.value,
      display_name: displayName.value || oauthProviderForFlow.value,
      account_identifier: "OAuth2",
      account_mode: "subscription",
      auth_method: "oauth",
      secret: oauthTokenInput.value.trim(),
      region: null,
      group_id: null,
      show_in_widget: true,
      config_json: "{}",
      subscription: null,
      initial_quota: null,
    });
    oauthProviderForFlow.value = null;
    emit("close");
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    submitting.value = false;
  }
}

const filteredProviders = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return store.providers;
  return store.providers.filter(
    (p) =>
      p.display_name.toLowerCase().includes(q) ||
      p.category_label.toLowerCase().includes(q) ||
      p.id.toLowerCase().includes(q)
  );
});

function pickProvider(p: ProviderMetadata) {
  selectedProvider.value = p;
  displayName.value = p.short_name;
  accountMode.value = p.supported_modes[0] ?? "subscription";
  authMethod.value = p.supported_auth[0] ?? "manual";
  region.value = p.regions[0] ?? "";
  manualWindow.value = p.supported_windows[0] ?? "monthly";
  manualUnit.value = p.supported_units[0] ?? "percent";
  includeManualQuota.value = authMethod.value === "manual";
  includeSub.value = accountMode.value !== "api";
  planName.value = accountMode.value === "api" ? "" : `${p.short_name} Plan`;
  secret.value = "";
  orgName.value = "";
  teamId.value = "";
  projectId.value = "";
  errorMsg.value = null;
  step.value = 2;
  if (p.id === "claude_code") {
    ipc
      .getClaudeCodeStatuslineHelper()
      .then((s) => {
        statuslineSnippet.value = s;
      })
      .catch(() => {});
  }
}

watch(authMethod, (m) => {
  if (m === "manual" || m === "cli_local") secret.value = "";
});

async function submitCustom() {
  if (!selectedProvider.value) return;
  errorMsg.value = null;
  submitting.value = true;
  try {
    const cfg: Record<string, string> = {};
    if (orgName.value.trim()) {
      if (selectedProvider.value.id === "zhipu_glm") {
        cfg.organization_id = orgName.value.trim();
      } else {
        cfg.org = orgName.value.trim();
      }
    }
    if (teamId.value.trim()) cfg.team_id = teamId.value.trim();
    if (projectId.value.trim()) cfg.project_id = projectId.value.trim();

    await store.createAccount({
      provider_id: selectedProvider.value.id,
      display_name: displayName.value.trim() || selectedProvider.value.short_name,
      account_identifier: accountIdentifier.value.trim() || null,
      account_mode: accountMode.value,
      auth_method: authMethod.value,
      secret: secret.value.trim() ? secret.value.trim() : null,
      region: region.value || null,
      group_id: groupId.value || null,
      show_in_widget: showInWidget.value,
      config_json: JSON.stringify(cfg),
      subscription:
        includeSub.value && planName.value.trim()
          ? {
              plan_name: planName.value.trim(),
              billing_cycle: billingCycle.value,
              price_amount: Number(priceAmount.value) || 0,
              currency: currency.value || "USD",
              renewal_date: Math.floor(Date.now() / 1000) + 30 * 86400,
              auto_renew: true,
              notes: null,
            }
          : null,
      initial_quota: includeManualQuota.value
        ? {
            bucket_key: `${manualWindow.value}_main`,
            label: `${store.t(`windows.${manualWindow.value}`)} Limit`,
            category: accountMode.value === "api" ? "api_balance" : "subscription_quota",
            window_type: manualWindow.value,
            model_id: null,
            unit: manualUnit.value,
            limit_value: Number(manualLimit.value) || 100,
            used_value: Number(manualUsed.value) || 0,
            remaining_value: null,
            remaining_percent: null,
            reset_at: null,
            data_status: "manual",
          }
        : null,
    });
    emit("close");
  } catch (err) {
    errorMsg.value = String(err);
  } finally {
    submitting.value = false;
  }
}

function authButtonLabel(auth: AuthMethod): string {
  switch (auth) {
    case "cli_local":
      return isTr.value ? "CLI ile Bağlan" : "Connect via CLI";
    case "oauth":
      return isTr.value ? "OAuth2 ile Bağlan" : "Connect via OAuth2";
    case "api_key":
    case "admin_key":
      return isTr.value ? "Anahtar ile Bağla" : "Connect Key";
    default:
      return isTr.value ? "Hızlı Ekle" : "Quick Add";
  }
}
</script>

<template>
  <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4 backdrop-blur-xs">
    <div class="w-full max-w-2xl rounded-lg border border-[var(--border-strong)] bg-[var(--bg-surface)] shadow-2xl">
      <!-- Header -->
      <div class="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
        <div>
          <h2 class="text-sm font-semibold text-[var(--text-primary)]">
            {{ store.t("actions.add_account") }}
          </h2>
          <p class="text-[11px] text-[var(--text-muted)]">
            {{
              isTr
                ? "Bilgisayarı otomatik tarayın, hazır planı seçin veya CLI / OAuth2 ile bağlayın"
                : "Auto-scan your PC, pick a preset, or connect via CLI / OAuth2"
            }}
          </p>
        </div>
        <button
          class="rounded p-1 text-[var(--text-muted)] hover:bg-[var(--bg-elevated)] hover:text-[var(--text-primary)]"
          @click="emit('close')"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <!-- 3-Tab Switcher -->
      <div class="flex border-b border-[var(--border-subtle)] px-4 text-xs">
        <button
          class="flex items-center gap-1.5 border-b-2 px-3 py-2 transition"
          :class="
            activeTab === 'scan'
              ? 'border-[var(--text-primary)] font-medium text-[var(--text-primary)]'
              : 'border-transparent text-[var(--text-muted)] hover:text-[var(--text-primary)]'
          "
          @click="activeTab = 'scan'"
        >
          <Sparkles class="h-3.5 w-3.5" />
          <span>{{ isTr ? "Otomatik Tara (1 Tık)" : "Auto-Scan (1-Click)" }}</span>
        </button>

        <button
          class="flex items-center gap-1.5 border-b-2 px-3 py-2 transition"
          :class="
            activeTab === 'presets'
              ? 'border-[var(--text-primary)] font-medium text-[var(--text-primary)]'
              : 'border-transparent text-[var(--text-muted)] hover:text-[var(--text-primary)]'
          "
          @click="activeTab = 'presets'"
        >
          <Zap class="h-3.5 w-3.5" />
          <span>{{ isTr ? "Hızlı Bağla (Planlar)" : "Quick Presets" }}</span>
        </button>

        <button
          class="flex items-center gap-1.5 border-b-2 px-3 py-2 transition"
          :class="
            activeTab === 'custom'
              ? 'border-[var(--text-primary)] font-medium text-[var(--text-primary)]'
              : 'border-transparent text-[var(--text-muted)] hover:text-[var(--text-primary)]'
          "
          @click="activeTab = 'custom'"
        >
          <KeyRound class="h-3.5 w-3.5" />
          <span>{{ isTr ? "Gelişmiş (17 Platform)" : "Advanced (17 Providers)" }}</span>
        </button>
      </div>

      <!-- OAuth2 Quick Flow Overlay inside modal -->
      <div v-if="oauthProviderForFlow" class="p-4 space-y-3">
        <div class="text-xs font-semibold text-[var(--text-primary)]">
          {{ isTr ? "OAuth2 ile Bağlan" : "Connect via OAuth2" }} — {{ displayName }}
        </div>
        <p class="text-[11px] text-[var(--text-secondary)]">
          {{
            isTr
              ? "OAuth2 Client ID girip tarayıcıda resmî yetkilendirmeyi açın, ardından dönen token'ı yapıştırın (Windows Credential Manager'da saklanır)."
              : "Enter your OAuth2 Client ID to open the official authorization page, then paste the access token (stored in Windows Credential Manager)."
          }}
        </p>
        <div class="flex gap-2">
          <input
            v-model="oauthClientId"
            type="text"
            placeholder="OAuth2 Client ID"
            class="flex-1 rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 font-mono text-xs"
          />
          <button
            class="rounded border border-[var(--border-strong)] px-3 py-1.5 text-xs hover:bg-[var(--bg-elevated)]"
            @click="launchOauthBrowser"
          >
            {{ isTr ? "Tarayıcıda Aç" : "Open Browser" }}
          </button>
        </div>
        <input
          v-model="oauthTokenInput"
          type="password"
          placeholder="Access / Bearer Token"
          class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 font-mono text-xs"
        />
        <div v-if="errorMsg" class="text-xs text-red-400">{{ errorMsg }}</div>
        <div class="flex justify-end gap-2">
          <button
            class="rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs"
            @click="oauthProviderForFlow = null"
          >
            {{ store.t("actions.cancel") }}
          </button>
          <button
            :disabled="submitting || !oauthTokenInput.trim()"
            class="rounded bg-[var(--text-primary)] px-3.5 py-1.5 text-xs font-medium text-[var(--bg-canvas)] disabled:opacity-50"
            @click="saveOauthToken"
          >
            {{ store.t("actions.save") }}
          </button>
        </div>
      </div>

      <!-- TAB 1: AUTO-SCAN PC (1-Click) -->
      <div v-else-if="activeTab === 'scan'" class="p-4 space-y-3">
        <div class="flex items-center justify-between text-xs">
          <span class="text-[var(--text-secondary)]">
            {{
              isTr
                ? "Kurulu CLI araçları, IDE'ler ve maskelenmiş ortam anahtarları (ham değerler okunup gösterilmez):"
                : "Detected CLIs, IDEs, and masked environment keys (raw secrets stay in Rust):"
            }}
          </span>
          <button
            class="rounded border border-[var(--border-subtle)] px-2 py-1 text-[11px] hover:bg-[var(--bg-elevated)]"
            @click="runScan"
          >
            {{ isTr ? "Yeniden Tara" : "Rescan" }}
          </button>
        </div>

        <div v-if="scanning" class="py-8 text-center text-xs text-[var(--text-muted)]">
          {{ isTr ? "Taranıyor..." : "Scanning..." }}
        </div>

        <div
          v-else-if="discovered.length === 0"
          class="rounded-md border border-dashed border-[var(--border-subtle)] p-6 text-center text-xs text-[var(--text-muted)]"
        >
          {{
            isTr
              ? "Bilgisayarda otomatik algılanan CLI (~/.claude, ~/.codex, ~/.gemini) veya API ortam değişkeni bulunamadı. 'Hızlı Bağla' sekmesinden tek tıkla plan ekleyebilirsiniz."
              : "No local CLIs (~/.claude, ~/.codex, ~/.gemini) or API environment keys detected. Use 'Quick Presets' to add a plan in 1 click."
          }}
        </div>

        <div v-else class="max-h-[320px] space-y-2 overflow-y-auto pr-1">
          <label
            v-for="item in discovered"
            :key="item.id"
            class="flex items-center justify-between gap-3 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-3 py-2 text-xs cursor-pointer"
          >
            <div class="flex items-center gap-2.5 min-w-0">
              <input
                v-model="selectedIds"
                type="checkbox"
                :value="item.id"
                :disabled="item.already_added"
                class="accent-zinc-200"
              />
              <ProviderIcon :provider-id="item.provider_id" :size="16" />
              <div class="min-w-0">
                <div class="flex items-center gap-2 font-medium text-[var(--text-primary)]">
                  <span>{{ item.display_name }}</span>
                  <span
                    v-if="item.already_added"
                    class="inline-flex items-center gap-1 rounded border border-emerald-500/30 px-1.5 py-0.5 text-[10px] text-emerald-400"
                  >
                    <Check class="h-2.5 w-2.5" /> {{ isTr ? "Bağlı" : "Added" }}
                  </span>
                </div>
                <div class="truncate font-mono text-[10px] text-[var(--text-muted)]">
                  {{ item.source_detail }} · {{ item.recommended_auth }}
                </div>
              </div>
            </div>

            <button
              v-if="item.can_auto_install_hook"
              type="button"
              class="shrink-0 inline-flex items-center gap-1 rounded border border-[var(--border-strong)] px-2 py-1 text-[10px] hover:bg-[var(--bg-hover)]"
              @click.prevent="installHookNow"
            >
              <Terminal class="h-3 w-3" />
              <span>{{ isTr ? "Hook Kur" : "Install Hook" }}</span>
            </button>
          </label>
        </div>

        <div v-if="hookInstalledPath" class="rounded border border-emerald-500/30 bg-emerald-500/10 px-2.5 py-1.5 text-[11px] text-emerald-400">
          {{ isTr ? "Claude Code statusLine hook kuruldu:" : "Claude Code statusLine hook installed:" }} {{ hookInstalledPath }}
        </div>
        <div v-if="errorMsg" class="text-xs text-red-400">{{ errorMsg }}</div>

        <div class="flex items-center justify-between border-t border-[var(--border-subtle)] pt-3">
          <button
            class="text-[11px] text-[var(--text-secondary)] underline hover:text-[var(--text-primary)]"
            @click="activeTab = 'presets'"
          >
            {{ isTr ? "Abonelik planı (Claude/ChatGPT/Gemini) eklemek istiyorum →" : "Add a subscription plan instead →" }}
          </button>
          <button
            :disabled="submitting || selectedIds.length === 0"
            class="rounded bg-[var(--text-primary)] px-3.5 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90 disabled:opacity-50"
            @click="connectSelectedDiscovered"
          >
            {{
              isTr
                ? `Seçilenleri Tek Tıkla Bağla (${selectedIds.length})`
                : `Connect Selected (${selectedIds.length})`
            }}
          </button>
        </div>
      </div>

      <!-- TAB 2: QUICK PRESETS (1-Click Plan + CLI / OAuth2 Choice + Official Portal) -->
      <div v-else-if="activeTab === 'presets'" class="p-4 space-y-3">
        <div class="grid max-h-[380px] grid-cols-1 gap-2 overflow-y-auto pr-1 sm:grid-cols-2">
          <div
            v-for="p in presets"
            :key="p.id"
            class="flex flex-col justify-between rounded-md border border-[var(--border-subtle)] bg-[var(--bg-elevated)] p-3 space-y-2.5"
          >
            <div class="flex items-start justify-between gap-2">
              <div class="flex items-center gap-2">
                <ProviderIcon :provider-id="p.provider_id" :size="16" />
                <div>
                  <div class="text-xs font-semibold text-[var(--text-primary)]">{{ p.title }}</div>
                  <div class="text-[10px] text-[var(--text-muted)]">
                    {{ isTr ? p.subtitle_tr : p.subtitle_en }}
                  </div>
                </div>
              </div>
              <button
                class="rounded border border-[var(--border-subtle)] p-1 text-[var(--text-muted)] hover:text-[var(--text-primary)]"
                :title="isTr ? 'Resmî Kullanım Sayfasını Aç' : 'Open Official Usage Portal'"
                @click="ipc.openProviderPortal(p.provider_id)"
              >
                <ExternalLink class="h-3 w-3" />
              </button>
            </div>

            <div class="flex flex-wrap items-center gap-1.5 pt-1">
              <button
                v-for="auth in p.auth_options"
                :key="auth"
                :disabled="submitting"
                class="rounded border px-2 py-1 text-[11px] transition"
                :class="
                  auth === p.auth_options[0]
                    ? 'border-transparent bg-[var(--text-primary)] font-medium text-[var(--bg-canvas)] hover:opacity-90'
                    : 'border-[var(--border-strong)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]'
                "
                @click="connectPreset(p, auth)"
              >
                {{ authButtonLabel(auth) }}
              </button>
            </div>
          </div>
        </div>
        <div v-if="errorMsg" class="text-xs text-red-400">{{ errorMsg }}</div>
      </div>

      <!-- TAB 3: ADVANCED / ALL 17 PROVIDERS -->
      <div v-else>
        <div v-if="step === 1" class="p-4">
          <input
            v-model="search"
            type="text"
            :placeholder="isTr ? 'Platform ara (ChatGPT, Claude, GLM, DeepSeek...)' : 'Search provider...'"
            class="mb-3 w-full rounded-md border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-1.5 text-xs text-[var(--text-primary)] outline-none focus:border-[var(--border-strong)]"
          />
          <div class="grid max-h-[360px] grid-cols-2 gap-2 overflow-y-auto pr-1 sm:grid-cols-3">
            <button
              v-for="p in filteredProviders"
              :key="p.id"
              class="flex items-center gap-2.5 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2.5 py-2 text-left transition hover:border-[var(--border-strong)] hover:bg-[var(--bg-hover)]"
              @click="pickProvider(p)"
            >
              <ProviderIcon :provider-id="p.id" :size="16" />
              <div class="min-w-0">
                <div class="truncate text-xs font-medium text-[var(--text-primary)]">
                  {{ p.short_name }}
                </div>
                <div class="truncate text-[10px] text-[var(--text-muted)]">
                  {{ p.category_label }}
                </div>
              </div>
            </button>
          </div>
        </div>

        <div v-else-if="selectedProvider" class="space-y-3 p-4 max-h-[70vh] overflow-y-auto">
          <div class="flex items-start justify-between gap-2 rounded-md border border-[var(--border-subtle)] bg-[var(--bg-elevated)] p-2.5 text-[11px] text-[var(--text-secondary)]">
            <div class="flex items-start gap-2">
              <Info class="mt-0.5 h-3.5 w-3.5 shrink-0 text-[var(--text-muted)]" />
              <span>{{ isTr ? selectedProvider.capability_note_tr : selectedProvider.capability_note_en }}</span>
            </div>
            <button
              class="shrink-0 inline-flex items-center gap-1 rounded border border-[var(--border-subtle)] px-2 py-0.5 text-[10px] hover:bg-[var(--bg-hover)]"
              @click="ipc.openProviderPortal(selectedProvider.id)"
            >
              <ExternalLink class="h-3 w-3" />
              <span>{{ isTr ? "Siteyi Aç" : "Portal" }}</span>
            </button>
          </div>

          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
                {{ isTr ? "Özel Hesap Adı" : "Custom Display Name" }}
              </label>
              <input
                v-model="displayName"
                type="text"
                class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
              />
            </div>
            <div>
              <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
                {{ isTr ? "Hesap Tanımlayıcı (İsteğe Bağlı)" : "Identifier (Optional)" }}
              </label>
              <input
                v-model="accountIdentifier"
                type="text"
                placeholder="work@company.com / org-1"
                class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
              />
            </div>
          </div>

          <div class="grid grid-cols-3 gap-3">
            <div>
              <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
                {{ isTr ? "Hesap Türü" : "Account Mode" }}
              </label>
              <select
                v-model="accountMode"
                class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
              >
                <option v-for="m in selectedProvider.supported_modes" :key="m" :value="m">
                  {{ m.toUpperCase() }}
                </option>
              </select>
            </div>
            <div>
              <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
                {{ isTr ? "Bağlantı Yöntemi" : "Auth Method" }}
              </label>
              <select
                v-model="authMethod"
                class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
              >
                <option v-for="a in selectedProvider.supported_auth" :key="a" :value="a">
                  {{ a }}
                </option>
              </select>
            </div>
            <div>
              <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
                {{ isTr ? "Grup" : "Group" }}
              </label>
              <select
                v-model="groupId"
                class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
              >
                <option value="">—</option>
                <option v-for="g in store.groups" :key="g.id" :value="g.id">{{ g.name }}</option>
              </select>
            </div>
          </div>

          <div v-if="selectedProvider.regions.length > 0">
            <label class="mb-1 block text-[11px] text-[var(--text-muted)]">
              {{ isTr ? "Bölge / Platform" : "Region" }}
            </label>
            <select
              v-model="region"
              class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1.5 text-xs"
            >
              <option v-for="r in selectedProvider.regions" :key="r" :value="r">{{ r }}</option>
            </select>
          </div>

          <div v-if="authMethod === 'api_key' || authMethod === 'admin_key' || authMethod === 'oauth'">
            <label class="mb-1 flex items-center gap-1.5 text-[11px] text-[var(--text-muted)]">
              <ShieldCheck class="h-3.5 w-3.5 text-emerald-500" />
              <span>
                {{
                  isTr
                    ? "API / Admin / OAuth Anahtarı (Windows Credential Manager'da şifreli saklanır)"
                    : "API / Admin / OAuth Key (Stored in Windows Credential Manager)"
                }}
              </span>
            </label>
            <input
              v-model="secret"
              type="password"
              autocomplete="off"
              placeholder="sk-..."
              class="w-full rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 font-mono text-xs"
            />
          </div>

          <div
            v-if="
              selectedProvider.id === 'github_copilot' ||
              selectedProvider.id === 'zhipu_glm' ||
              selectedProvider.id === 'xai_grok' ||
              selectedProvider.id === 'google_ai_studio'
            "
            class="grid grid-cols-2 gap-2"
          >
            <input
              v-if="selectedProvider.id === 'github_copilot' || selectedProvider.id === 'zhipu_glm'"
              v-model="orgName"
              type="text"
              :placeholder="selectedProvider.id === 'zhipu_glm' ? 'Organization ID (opsiyonel)' : 'GitHub Org Slug'"
              class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-xs"
            />
            <input
              v-if="selectedProvider.id === 'xai_grok'"
              v-model="teamId"
              type="text"
              placeholder="xAI Team ID"
              class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 font-mono text-xs"
            />
            <input
              v-if="selectedProvider.id === 'google_ai_studio' || selectedProvider.id === 'zhipu_glm'"
              v-model="projectId"
              type="text"
              placeholder="Project ID (GCP / BigModel)"
              class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 font-mono text-xs"
            />
          </div>

          <div
            v-if="selectedProvider.id === 'claude_code' && authMethod === 'cli_local'"
            class="flex items-center justify-between rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] p-2.5 text-[11px]"
          >
            <span class="text-[var(--text-secondary)]">
              {{ isTr ? "Claude Code statusLine hook'unu ~/.claude/settings.json dosyasına otomatik ekle" : "Auto-install Claude Code statusLine hook into ~/.claude/settings.json" }}
            </span>
            <button
              class="rounded border border-[var(--border-strong)] px-2.5 py-1 text-[11px] hover:bg-[var(--bg-elevated)]"
              @click="installHookNow"
            >
              {{ isTr ? "Tek Tıkla Kur" : "1-Click Install" }}
            </button>
          </div>

          <div class="rounded-md border border-[var(--border-subtle)] p-3 space-y-2">
            <label class="flex items-center gap-2 text-xs font-medium text-[var(--text-primary)]">
              <input v-model="includeSub" type="checkbox" class="accent-zinc-200" />
              <span>{{ isTr ? "Abonelik Maliyetini Takip Et" : "Track Subscription Cost" }}</span>
            </label>
            <div v-if="includeSub" class="grid grid-cols-4 gap-2 pt-1">
              <input
                v-model="planName"
                type="text"
                placeholder="Pro / Max"
                class="col-span-2 rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs"
              />
              <input
                v-model.number="priceAmount"
                type="number"
                min="0"
                step="0.01"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs tabular-nums"
              />
              <select
                v-model="currency"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs"
              >
                <option value="USD">USD</option>
                <option value="EUR">EUR</option>
                <option value="TRY">TRY</option>
                <option value="CNY">CNY</option>
              </select>
            </div>
          </div>

          <div class="rounded-md border border-[var(--border-subtle)] p-3 space-y-2">
            <label class="flex items-center gap-2 text-xs font-medium text-[var(--text-primary)]">
              <input v-model="includeManualQuota" type="checkbox" class="accent-zinc-200" />
              <span>{{ isTr ? "Başlangıç Manuel Kotası Ekle" : "Add Initial Manual Quota" }}</span>
            </label>
            <div v-if="includeManualQuota" class="grid grid-cols-4 gap-2 pt-1">
              <select
                v-model="manualWindow"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs"
              >
                <option v-for="w in selectedProvider.supported_windows" :key="w" :value="w">
                  {{ store.t(`windows.${w}`) }}
                </option>
              </select>
              <select
                v-model="manualUnit"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs"
              >
                <option v-for="u in selectedProvider.supported_units" :key="u" :value="u">
                  {{ u.toUpperCase() }}
                </option>
              </select>
              <input
                v-model.number="manualLimit"
                type="number"
                min="1"
                placeholder="Limit"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs tabular-nums"
              />
              <input
                v-model.number="manualUsed"
                type="number"
                min="0"
                placeholder="Used"
                class="rounded border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-1 text-xs tabular-nums"
              />
            </div>
          </div>

          <label class="flex items-center gap-2 text-xs text-[var(--text-secondary)]">
            <input v-model="showInWidget" type="checkbox" class="accent-zinc-200" />
            <span>{{ store.t("accounts.widget_visible") }}</span>
          </label>

          <div v-if="errorMsg" class="rounded border border-red-500/40 bg-red-500/10 px-2.5 py-1.5 text-xs text-red-400">
            {{ errorMsg }}
          </div>

          <div class="flex items-center justify-between border-t border-[var(--border-subtle)] pt-3">
            <button
              class="rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
              @click="step = 1"
            >
              {{ isTr ? "Geri" : "Back" }}
            </button>
            <div class="flex gap-2">
              <button
                class="rounded border border-[var(--border-subtle)] px-3 py-1.5 text-xs text-[var(--text-secondary)] hover:bg-[var(--bg-elevated)]"
                @click="emit('close')"
              >
                {{ store.t("actions.cancel") }}
              </button>
              <button
                :disabled="submitting"
                class="rounded bg-[var(--text-primary)] px-3.5 py-1.5 text-xs font-medium text-[var(--bg-canvas)] hover:opacity-90 disabled:opacity-50"
                @click="submitCustom"
              >
                {{ store.t("actions.save") }}
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
