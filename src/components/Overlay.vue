<template>
  <div class="overlay-root" :class="{ 'overlay-root--expanded': expanded }" aria-label="Wawity overlay">
    <div class="overlay-shell">
      <button type="button" class="overlay-pill" @click="toggleExpanded">
        <span class="overlay-mark" aria-hidden="true">
          <Orbit :size="17" />
        </span>
        <span class="overlay-copy">
          <span class="overlay-brand">wawity</span>
          <span class="overlay-server" :class="{ 'overlay-server--live': vpnStore.status.connected }">
            {{ statusLabel }}
          </span>
        </span>
        <span class="overlay-state" :class="{ 'overlay-state--live': vpnStore.status.connected }" />
        <ChevronDown :size="15" class="overlay-chevron" :class="{ 'overlay-chevron--up': expanded }" />
      </button>

      <Transition name="overlay-panel">
        <section v-if="expanded" class="overlay-panel">
          <div class="overlay-panel-head">
            <span class="overlay-panel-title" v-text="t('tray.connect')" />
            <button type="button" class="overlay-close" :title="t('tray.exit')" @click="hideOverlay">
              <X :size="14" />
            </button>
          </div>

          <div v-if="subs.length > 1" class="overlay-subs" data-sensitive>
            <button
              v-for="sub in subs"
              :key="sub.id"
              type="button"
              class="overlay-sub"
              :class="{
                'overlay-sub--active': sub.id === vpnStore.selectedSubId,
                'overlay-sub--dead': isDead(sub),
              }"
              @click="pickSub(sub)"
            >
              <span v-text="sub.name" />
            </button>
          </div>

          <div class="overlay-list" data-sensitive>
            <div v-if="servers.length === 0" class="overlay-empty" v-text="t('tray.noServers')" />
            <button
              v-for="server in servers"
              :key="server.id"
              type="button"
              class="overlay-server-row"
              :class="{ 'overlay-server-row--active': server.id === vpnStore.selectedServerId }"
              :disabled="isDeadServer(server.id)"
              @click="pickServer(server.id)"
            >
              <CountryFlag :code="server.countryCode" :size="15" />
              <span class="overlay-server-name" v-text="server.name" />
              <span
                v-if="server.latencyMs != null"
                class="overlay-ping mono"
                v-text="server.latencyMs + 'ms'"
              />
              <Check v-if="server.id === vpnStore.selectedServerId" :size="13" class="overlay-check" />
            </button>
          </div>

          <div class="overlay-actions">
            <button
              type="button"
              class="overlay-connect"
              :disabled="actionPending || (!vpnStore.status.connected && !vpnStore.selectedServerId)"
              @click="toggleConnection"
            >
              <Loader2 v-if="actionPending" :size="14" class="spin" />
              <Power v-else :size="14" />
              <span v-text="primaryActionLabel" />
            </button>
            <button
              v-if="actionPending"
              type="button"
              class="overlay-action-btn overlay-action-btn--danger"
              :title="t('connection.cancel')"
              @click="cancel"
            >
              <X :size="14" />
            </button>
            <button
              v-else
              type="button"
              class="overlay-action-btn"
              :disabled="!vpnStore.status.connected"
              :title="t('tray.reconnect')"
              @click="reconnect"
            >
              <RotateCw :size="14" />
            </button>
            <button
              type="button"
              class="overlay-action-btn"
              :title="t('tray.repair')"
              @click="repair"
            >
              <Wrench :size="14" />
            </button>
            <button
              type="button"
              class="overlay-action-btn"
              :title="t('tray.openApp')"
              @click="openApp"
            >
              <Maximize2 :size="14" />
            </button>
          </div>
        </section>
      </Transition>
    </div>
  </div>
</template>

<script setup lang="ts">import { computed, onMounted, onUnmounted, ref } from 'vue';
import { invoke } from '@tauri-apps/api/tauri';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { useNetworkRemote } from '../composables/useNetworkRemote';
import { appWindow, LogicalSize } from '@tauri-apps/api/window';
import {
  Check,
  ChevronDown,
  Loader2,
  Maximize2,
  Orbit,
  Power,
  RotateCw,
  Wrench,
  X,
} from '../lib/appIcons';
import CountryFlag from './CountryFlag.vue';
import { useVpnStore } from '../stores/vpn';
import { setLanguage, t } from '../i18n';
import type { SubscriptionGroup, VpnStatus } from '../types/vpn.d';

const COLLAPSED_SIZE = new LogicalSize(370, 68);
const EXPANDED_SIZE = new LogicalSize(390, 540);
const vpnStore = useVpnStore();
const expanded = ref(false);
const { pending: actionPending, send, error } = useNetworkRemote(state => {
  vpnStore.status.connected = state.connected;
  if (!state.busy && state.serverId) vpnStore.loadSelectedServer();
  if (!state.busy && !document.hidden) void pullStatus();
});
const subs = computed(() => vpnStore.subscriptions);
const servers = computed(() => vpnStore.trayServers);

const statusLabel = computed(() => {
  if (actionPending.value) return t('connection.connectingBadge');
  if (error.value) return t('toast.connectionFailed');
  if (vpnStore.status.connected) return vpnStore.status.server_name || t('tray.connected');
  return t('tray.disconnected');
});

const primaryActionLabel = computed(() => {
  if (actionPending.value) return t('connection.connectingButton');
  return vpnStore.status.connected ? t('connection.disconnect') : t('connection.connect');
});

function isDead(sub: SubscriptionGroup): boolean {
  return sub.expiresAt !== null && sub.expiresAt <= Date.now();
}

function isDeadServer(id: string): boolean {
  return vpnStore.isServerExpired(id);
}

async function resize(expand: boolean) {
  expanded.value = expand;
  await appWindow.setSize(expand ? EXPANDED_SIZE : COLLAPSED_SIZE).catch(() => {});
}

function toggleExpanded() {
  void resize(!expanded.value);
}

async function hideOverlay() {
  expanded.value = false;
  await appWindow.setSize(COLLAPSED_SIZE).catch(() => {});
  await appWindow.setIgnoreCursorEvents(true).catch(() => {});
  await appWindow.hide().catch(() => {});
}

function pickSub(sub: SubscriptionGroup) {
  if (isDead(sub) || actionPending.value) return;
  vpnStore.selectedSubId = sub.id;
  if (!vpnStore.status.connected) vpnStore.selectedServerId = sub.servers[0]?.id ?? null;
}

function pickServer(id: string) {
  if (isDeadServer(id)) return;
  send('connect', id);
}

function toggleConnection() {
  if (vpnStore.status.connected) send('disconnect');
  else send('connect', vpnStore.selectedServerId ?? undefined);
}

function cancel() {
  send('cancel');
}

function reconnect() {
  send('reconnect');
}

function repair() {
  send('repair');
}

function openApp() {
  invoke('tray_open_main').catch(() => {});
}

async function pullStatus() {
  if (actionPending.value) return;
  try {
    const raw = await invoke<VpnStatus>('get_vpn_status');
    if (!actionPending.value) Object.assign(vpnStore.status, raw);
  } catch {}
}

function pullSettings() {
  try {
    const raw = localStorage.getItem('wawity_settings');
    if (raw) vpnStore.settings = { ...vpnStore.settings, ...JSON.parse(raw) };
  } catch {}
  setLanguage(vpnStore.settings.language);
}

async function reload() {
  pullSettings();
  vpnStore.loadSelectedServer();
  await vpnStore.loadSubscriptions();
  void pullStatus();
}

let timer: ReturnType<typeof setInterval> | null = null;
let unlistenBlur: UnlistenFn | null = null;

onMounted(async () => {
  await appWindow.setIgnoreCursorEvents(false).catch(() => {});
  await reload();
  unlistenBlur = await listen('tauri://blur', () => {
  });
  timer = setInterval(() => {
    if (!document.hidden) void pullStatus();
  }, 1500);
});

onUnmounted(() => {
  if (timer) clearInterval(timer);
  if (unlistenBlur) unlistenBlur();
});
</script>

<style scoped>
:global(html),
:global(body),
:global(#app) {
  width: 100%;
  height: 100%;
  margin: 0;
  padding: 0;
  overflow: hidden;
  background: transparent !important;
}

.overlay-root {
  width: 100%;
  min-height: 100%;
  padding: 0;
  pointer-events: none;
  user-select: none;
}

.overlay-shell {
  width: 100%;
  color: var(--foreground);
  font-family: var(--font-sans);
  pointer-events: auto;
}

.overlay-pill {
  position: relative;
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 58px;
  padding: 0 15px 0 11px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, .15);
  border-radius: 999px;
  background:
    linear-gradient(115deg, rgba(255, 255, 255, .11), rgba(255, 255, 255, .035) 48%, color-mix(in srgb, var(--ember) 10%, transparent)),
    rgba(8, 9, 14, .84);
  box-shadow:
    0 12px 34px rgba(0, 0, 0, .34),
    inset 0 1px rgba(255, 255, 255, .12),
    0 0 0 1px color-mix(in srgb, var(--ember) 6%, transparent);
  backdrop-filter: blur(18px) saturate(1.25);
  -webkit-backdrop-filter: blur(18px) saturate(1.25);
  color: var(--foreground);
  cursor: pointer;
  text-align: left;
  animation: overlay-enter 420ms cubic-bezier(.22, 1, .36, 1) both;
}

.overlay-pill::before {
  content: '';
  position: absolute;
  top: -80%;
  left: -30%;
  width: 46%;
  height: 260%;
  transform: rotate(24deg);
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, .18), transparent);
  animation: overlay-sheen 3.8s ease-in-out infinite;
  pointer-events: none;
}

.overlay-mark {
  position: relative;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  flex: 0 0 34px;
  border: 1px solid color-mix(in oklch, var(--ember) 58%, transparent);
  border-radius: 50%;
  background: color-mix(in oklch, var(--ember) 15%, transparent);
  color: var(--ember-soft);
  box-shadow: 0 0 18px color-mix(in oklch, var(--ember) 24%, transparent);
}

.overlay-mark::after {
  content: '';
  position: absolute;
  inset: -5px;
  border: 1px solid color-mix(in oklch, var(--ember) 24%, transparent);
  border-radius: inherit;
  animation: overlay-pulse 2.2s ease-out infinite;
}

.overlay-copy {
  position: relative;
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 1px;
}

.overlay-brand {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 600;
  letter-spacing: -.035em;
  background: linear-gradient(105deg, #fff 12%, var(--ember-soft) 38%, #fff 57%, #aeb8ff 82%, #fff 96%);
  background-size: 220% 100%;
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  animation: overlay-text 3.2s linear infinite;
}

.overlay-server {
  max-width: 235px;
  overflow: hidden;
  color: rgba(235, 238, 250, .52);
  font-family: var(--font-mono);
  font-size: 9px;
  letter-spacing: .06em;
  text-overflow: ellipsis;
  text-transform: uppercase;
  white-space: nowrap;
}

.overlay-server--live { color: var(--success); }

.overlay-state {
  position: relative;
  width: 7px;
  height: 7px;
  flex: 0 0 7px;
  border-radius: 50%;
  background: rgba(255, 255, 255, .28);
}

.overlay-state--live {
  background: var(--success);
  box-shadow: 0 0 12px color-mix(in oklch, var(--success) 60%, transparent);
}

.overlay-chevron {
  position: relative;
  flex: 0 0 15px;
  color: rgba(235, 238, 250, .55);
  transition: transform 180ms ease;
}

.overlay-chevron--up { transform: rotate(180deg); }

.overlay-panel {
  display: flex;
  width: 100%;
  max-height: 482px;
  flex-direction: column;
  margin-top: 7px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, .12);
  border-radius: 18px;
  background: rgba(8, 9, 14, .91);
  box-shadow: 0 20px 56px rgba(0, 0, 0, .48), inset 0 1px rgba(255, 255, 255, .08);
  backdrop-filter: blur(22px) saturate(1.25);
  -webkit-backdrop-filter: blur(22px) saturate(1.25);
}

.overlay-panel-head,
.overlay-actions {
  display: flex;
  align-items: center;
}

.overlay-panel-head {
  justify-content: space-between;
  padding: 13px 14px 9px;
}

.overlay-panel-title {
  color: rgba(235, 238, 250, .72);
  font-family: var(--font-display);
  font-size: 12px;
  letter-spacing: .03em;
  text-transform: uppercase;
}

.overlay-close,
.overlay-action-btn {
  display: grid;
  place-items: center;
  border: 0;
  border-radius: 9px;
  background: transparent;
  color: rgba(235, 238, 250, .52);
  cursor: pointer;
  transition: background 140ms ease, color 140ms ease;
}

.overlay-close { width: 27px; height: 27px; }

.overlay-close:hover,
.overlay-action-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, .08);
  color: #fff;
}

.overlay-subs {
  display: flex;
  gap: 5px;
  padding: 0 10px 8px;
  overflow-x: auto;
  scrollbar-width: none;
}

.overlay-subs::-webkit-scrollbar { display: none; }

.overlay-sub {
  max-width: 155px;
  padding: 6px 9px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, .1);
  border-radius: 999px;
  background: transparent;
  color: rgba(235, 238, 250, .55);
  cursor: pointer;
  font-size: 10px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.overlay-sub--active {
  border-color: color-mix(in oklch, var(--ember) 44%, transparent);
  background: color-mix(in oklch, var(--ember) 13%, transparent);
  color: var(--ember-soft);
}

.overlay-sub--dead { opacity: .38; cursor: default; }

.overlay-list {
  min-height: 90px;
  flex: 1;
  overflow-y: auto;
  padding: 1px 8px 8px;
}

.overlay-list::-webkit-scrollbar { width: 5px; }
.overlay-list::-webkit-scrollbar-thumb { background: rgba(255, 255, 255, .14); border-radius: 4px; }

.overlay-empty {
  padding: 30px 12px;
  color: rgba(235, 238, 250, .48);
  font-size: 12px;
  text-align: center;
}

.overlay-server-row {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  min-height: 36px;
  padding: 0 9px;
  border: 0;
  border-radius: 9px;
  background: transparent;
  color: var(--foreground);
  cursor: pointer;
  text-align: left;
}

.overlay-server-row:hover:not(:disabled) { background: rgba(255, 255, 255, .07); }
.overlay-server-row--active { background: color-mix(in oklch, var(--ember) 11%, transparent); }
.overlay-server-row:disabled { cursor: default; opacity: .38; }

.overlay-server-name {
  min-width: 0;
  flex: 1;
  overflow: hidden;
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.overlay-ping {
  color: rgba(235, 238, 250, .45);
  font-size: 10px;
}

.overlay-check { color: var(--ember); flex: 0 0 auto; }

.overlay-actions {
  gap: 6px;
  padding: 10px 11px 11px;
  border-top: 1px solid rgba(255, 255, 255, .09);
}

.overlay-connect {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  height: 34px;
  min-width: 0;
  flex: 1;
  padding: 0 12px;
  border: 0;
  border-radius: 9px;
  background: #fff;
  color: #08090e;
  cursor: pointer;
  font-family: var(--font-display);
  font-size: 12px;
  font-weight: 600;
}

.overlay-connect:hover:not(:disabled) { opacity: .88; }
.overlay-connect:disabled { cursor: default; opacity: .4; }

.overlay-action-btn { width: 34px; height: 34px; flex: 0 0 34px; }
.overlay-action-btn:disabled { cursor: default; opacity: .3; }
.overlay-action-btn--danger:hover { background: color-mix(in oklch, var(--destructive) 15%, transparent); color: var(--destructive); }

.mono { font-family: var(--font-mono); }
.spin { animation: overlay-spin .8s linear infinite; }

.overlay-panel-enter-active,
.overlay-panel-leave-active { transition: opacity 180ms ease, transform 180ms ease; transform-origin: top center; }
.overlay-panel-enter-from,
.overlay-panel-leave-to { opacity: 0; transform: translateY(-8px) scale(.98); }

@keyframes overlay-enter {
  from { opacity: 0; transform: translateY(-9px) scale(.96); filter: blur(5px); }
  to { opacity: 1; transform: none; filter: blur(0); }
}

@keyframes overlay-sheen {
  0%, 58% { transform: translateX(-170%) rotate(24deg); opacity: 0; }
  70% { opacity: 1; }
  90%, 100% { transform: translateX(430%) rotate(24deg); opacity: 0; }
}

@keyframes overlay-text { to { background-position: -220% 0; } }
@keyframes overlay-pulse { 0% { opacity: .7; transform: scale(.82); } 70%, 100% { opacity: 0; transform: scale(1.24); } }
@keyframes overlay-spin { to { transform: rotate(360deg); } }

@media (prefers-reduced-motion: reduce) {
  .overlay-pill,
  .overlay-pill::before,
  .overlay-mark::after,
  .overlay-brand,
  .spin { animation: none; }
}
</style>
