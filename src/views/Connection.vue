<template>
  <MaterialConnection v-if="uiStyle === 'material'" />
  <DeveloperConnection v-else-if="uiStyle === 'developer'" />
  <div v-else ref="pageRef" class="page" :class="{ 'page--split': isSidebarMode }">
    <div class="conn-col">
    <div class="wordmark">
      <img :src="iconSrc" class="wm-logo" alt="Wawity" />
      <h1 class="wm-text">wawity</h1>
    </div>

    <div v-if="vpnStore.status.always_on_locked" class="lockdown-banner">
      <Lock :size="14" aria-hidden="true" />
      <span v-text="t('connection.lockdownBanner')"></span>
    </div>

    <div class="btn-wrap">
      <template v-if="vpnStore.status.connected">
        <span class="ring-ping" aria-hidden="true"></span>
        <span class="ring-static" aria-hidden="true"></span>
      </template>
      <span v-if="vpnStore.loading" class="busy-arc" aria-hidden="true"></span>
      <span v-if="burst" class="burst-ring" aria-hidden="true"></span>
      <button
        ref="powerBtnRef"
        type="button"
        class="power-btn"
        :class="{ 'power-btn--on': vpnStore.status.connected, 'connect-flash': flash }"
        :aria-pressed="vpnStore.status.connected"
        @mouseenter="onPowerEnter"
        @mouseleave="onPowerLeave"
        @mousedown="pressPower"
        @click="toggle"
      >
        <PowerArt :connected="vpnStore.status.connected" :loading="vpnStore.loading" />
        <PixelIcon
          v-if="isDevStyle"
          :icon="Power"
          :size="44"
          :stroke="2.2"
          :lit="vpnStore.status.connected || vpnStore.loading"
          class="power-px"
        />
        <Power v-else :size="40" :class="{ 'icon-pulse': vpnStore.loading }" aria-hidden="true" />
        <span class="power-label" v-text="powerLabel"></span>
      </button>
    </div>

    <div class="feature-pills">
      <button
        type="button"
        class="feature-pill"
        :class="{ 'feature-pill--on': vpnStore.settings.kill_switch }"
        @click="goToSetting('killswitch')"
      >
        <ShieldAlert :size="13" aria-hidden="true" />
        <span
          v-text="
            vpnStore.settings.kill_switch
              ? t('connection.killSwitchOn')
              : t('connection.killSwitchOff')
          "
        ></span>
      </button>
      <button
        type="button"
        class="feature-pill"
        :class="{ 'feature-pill--on': vpnStore.settings.always_on }"
        @click="goToSetting('alwayson')"
      >
        <Lock :size="13" aria-hidden="true" />
        <span
          v-text="
            vpnStore.settings.always_on ? t('connection.alwaysOnOn') : t('connection.alwaysOnOff')
          "
        ></span>
      </button>
      <button
        type="button"
        class="feature-pill"
        :class="{ 'feature-pill--on': vpnStore.settings.multihop_enabled }"
        @click="goToSetting('multihop')"
      >
        <Shuffle :size="13" aria-hidden="true" />
        <span
          v-text="
            vpnStore.settings.multihop_enabled
              ? t('connection.multihopOn')
              : t('connection.multihopOff')
          "
        ></span>
      </button>
    </div>

    <p v-if="vpnStore.status.multihop" data-sensitive class="hop-route mono" v-text="hopRoute"></p>

    <div class="server-card" data-sensitive>
      <button
        v-if="isInlineMode"
        type="button"
        class="server-main server-main--btn"
        @click="showServerList = !showServerList"
      >
        <div class="pill-left">
          <CountryFlag
            :code="vpnStore.selectedServer?.countryCode ?? 'UN'"
            :width="30"
            :height="20"
          />
          <div class="pill-info">
            <span class="pill-name" v-text="pillName"></span>
            <span class="pill-sub mono" v-text="pillSub"></span>
          </div>
        </div>
        <ChevronRight :size="15" class="chevron" :class="{ 'chevron--open': showServerList }" aria-hidden="true" />
      </button>
      <div v-else-if="isSidebarMode" class="server-main server-main--plain">
        <div class="pill-left">
          <CountryFlag
            :code="vpnStore.selectedServer?.countryCode ?? 'UN'"
            :width="30"
            :height="20"
          />
          <div class="pill-info">
            <span class="pill-name" v-text="pillName"></span>
            <span class="pill-sub mono" v-text="pillSub"></span>
          </div>
        </div>
      </div>
      <router-link v-else to="/servers" class="server-main">
        <div class="pill-left">
          <CountryFlag
            :code="vpnStore.selectedServer?.countryCode ?? 'UN'"
            :width="30"
            :height="20"
          />
          <div class="pill-info">
            <span class="pill-name" v-text="pillName"></span>
            <span class="pill-sub mono" v-text="pillSub"></span>
          </div>
        </div>
        <ChevronRight :size="15" class="chevron" aria-hidden="true" />
      </router-link>
      <button
        ref="copyBtnRef"
        type="button"
        class="server-copy-btn"
        :disabled="!vpnStore.selectedServer"
        :title="t('connection.copyIpTitle')"
        @click="copyServerAddress"
      >
        <Check v-if="serverCopied" :size="15" aria-hidden="true" />
        <Copy v-else :size="15" aria-hidden="true" />
      </button>
    </div>

    <Transition name="server-list-reveal">
      <div v-if="isInlineMode && showServerList" class="server-list-wrap" data-sensitive>
        <ServerPicker query="" compact />
      </div>
    </Transition>

    <div
      class="stats-grid"
      :class="`stats-grid--${vpnStore.settings.home_stats_style}`"
      data-sensitive
    >
      <div class="stat-card">
        <Radar :size="15" class="stat-icon" :class="pingColorClass" aria-hidden="true" />
        <span
          class="stat-value mono"
          :class="pingColorClass"
          v-text="vpnStore.currentPingDisplay"
        ></span>
        <span class="stat-label" v-text="t('connection.ping')"></span>
      </div>
      <div class="stat-card">
        <HardDriveDownload :size="15" class="stat-icon stat-icon--down" aria-hidden="true" />
        <span class="stat-value mono" v-text="vpnStore.speedRxFormatted"></span>
        <span class="stat-label" v-text="t('connection.down')"></span>
      </div>
      <div class="stat-card">
        <HardDriveUpload :size="15" class="stat-icon stat-icon--up" aria-hidden="true" />
        <span class="stat-value mono" v-text="vpnStore.speedTxFormatted"></span>
        <span class="stat-label" v-text="t('connection.up')"></span>
      </div>
      <div class="stat-card">
        <Orbit :size="15" class="stat-icon" aria-hidden="true" />
        <span class="stat-value mono" v-text="vpnStore.sessionDuration"></span>
        <span class="stat-label" v-text="t('connection.session')"></span>
      </div>
    </div>

    <div class="ip-pill" data-sensitive :class="vpnStore.status.connected ? 'ip-pill--secure' : 'ip-pill--exposed'">
      <span class="ip-orb">
        <Transition name="orb-swap" mode="out-in">
          <ThinkingOrb
            v-if="vpnStore.loading"
            key="orb-loading"
            :size="18"
            state="connecting"
          />
          <ThinkingOrb
            v-else-if="vpnStore.status.connected"
            key="orb-on"
            :size="18"
            state="breathing"
          />
          <EyeOff v-else key="ico-off" :size="14" />
        </Transition>
      </span>
      <Transition name="stage-swap" mode="out-in">
        <span ref="ipPillTextRef" :key="ipPillLabel" class="ip-pill-text" v-text="ipPillLabel"></span>
      </Transition>
    </div>

    <p v-if="vpnStore.connectError" class="error-msg" v-text="vpnStore.connectError"></p>

    <Transition name="fade-up">
      <div v-if="vpnStore.sessionSeconds >= 5 && vpnStore.status.connected && vpnStore.tunnelBlocked" class="calib-row calib-row--warn">
        <ShieldAlert :size="13" class="calib-row-icon" />
        <span class="calib-row-text" v-text="t('calib.blocked')" />
        <button type="button" class="calib-btn" @click="goServers">
          <span v-text="t('calib.blockedAction')" />
        </button>
      </div>
    </Transition>
    </div>

    <div v-if="isSidebarMode" class="conn-servers" data-sensitive>
      <ConnServerPanel />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, watch, onUnmounted, onMounted, nextTick } from 'vue';
import { useRouter } from 'vue-router';
import {
  Power,
  ChevronRight,
  HardDriveDownload,
  HardDriveUpload,
  Orbit,
  Radar,
  ShieldAlert,
  Shuffle,
  Lock,
  Copy,
  Check,
  EyeOff,
} from '../lib/appIcons';
import { useVpnStore } from '../stores/vpn';
import { useAppIcon } from '../composables/useAppIcon';
import { writeText } from '@tauri-apps/api/clipboard';
import { showCopyHint } from '../composables/useCopyHint';
import { t } from '../i18n';
import { gsap } from 'gsap';
import { pressPop, isFancy, staggerChildren } from '../lib/motion';
import CountryFlag from '../components/CountryFlag.vue';
import ThinkingOrb from '../components/ThinkingOrb.vue';
import ServerPicker from '../components/servers/ServerPicker.vue';
import ConnServerPanel from '../components/ConnServerPanel.vue';
import PowerArt from '../components/appearance/PowerArt.vue';
import PixelIcon from '../components/PixelIcon.vue';
import MaterialConnection from '../components/connection/MaterialConnection.vue';
import DeveloperConnection from '../components/connection/DeveloperConnection.vue';

const vpnStore = useVpnStore();
const uiStyle = computed(() => vpnStore.settings.ui_style || 'wawity');
const { iconSrc } = useAppIcon();
const router = useRouter();

const flash = ref(false);
const showServerList = ref(false);

const isInlineMode = computed(() => vpnStore.settings.connection_servers === 'inline');
const isDevStyle = computed(() => vpnStore.settings.ui_style === 'developer');
const isSidebarMode = computed(() => vpnStore.settings.connection_servers === 'sidebar');
const powerBtnRef = ref<HTMLElement | null>(null);
const pageRef = ref<HTMLElement | null>(null);
const burst = ref(false);
let flashTimer = 0;
let burstTimer = 0;

onMounted(() => {
  staggerChildren(pageRef.value, '.feature-pill, .stat-card', { per: 0.045 });
});

const serverCopied = ref(false);
const copyBtnRef = ref<HTMLElement | null>(null);
const ipPillTextRef = ref<HTMLElement | null>(null);
let serverCopyTimer = 0;

const ipPillLabel = computed(() => {
  if (vpnStore.loading) return vpnStore.operationLabel;
  if (vpnStore.status.connected) return t('connection.ipHidden');
  return t('connection.ipExposed');
});

watch(ipPillLabel, async () => {
  await nextTick();
  if (!isFancy()) return;
  const el = ipPillTextRef.value;
  if (!el) return;
  gsap.fromTo(
    el,
    { filter: 'blur(6px)', opacity: 0.2, y: 3 },
    { filter: 'blur(0px)', opacity: 1, y: 0, duration: 0.38, ease: 'expo.out', clearProps: 'filter' },
  );
});

async function copyServerAddress() {
  const server = vpnStore.selectedServer?.server;
  if (!server) return;
  try {
    await writeText(server);
    serverCopied.value = true;
    showCopyHint(t('connection.ipCopied'));
    pressPop(copyBtnRef.value);
    if (serverCopyTimer) window.clearTimeout(serverCopyTimer);
    serverCopyTimer = window.setTimeout(() => {
      serverCopied.value = false;
    }, 1600);
  } catch {}
}

async function goServers() {
  await router.push('/servers');
}

const powerLabel = computed(() => {
  if (vpnStore.loading) return t('connection.cancel');
  if (vpnStore.status.connected) return t('connection.disconnect');
  return t('connection.connect');
});

const hopRoute = computed(() => {
  const entry = vpnStore.status.entry_server_name;
  const exit = vpnStore.status.server_name;
  if (!entry || !exit) return '';
  return entry + ' \u2192 ' + exit;
});

const pillName = computed(() => vpnStore.selectedServer?.name ?? t('connection.noServerSelected'));

const pillSub = computed(() => {
  const picked = vpnStore.selectedServer;
  if (!picked) return t('connection.goToServers');
  return picked.protocol + ' \u00b7 ' + picked.server;
});

const pingColorClass = computed(() => {
  const ms = vpnStore.currentPingMs;
  if (ms === null || ms === undefined) return '';
  if (ms < 80) return 'ping-good';
  if (ms < 200) return 'ping-ok';
  if (ms < 500) return 'ping-slow';
  return 'ping-bad';
});

watch(
  () => vpnStore.status.connected,
  (now, before) => {
    if (now && !before) celebrate();
  },
);

function celebrate() {
  window.clearTimeout(flashTimer);
  window.clearTimeout(burstTimer);
  flash.value = true;
  burst.value = true;

  
  if (isFancy()) {
    const btn = powerBtnRef.value;
    if (btn) {
      gsap.killTweensOf(btn);
      gsap
        .timeline()
        .fromTo(
          btn,
          { scale: 1 },
          { scale: 1.07, duration: 0.16, ease: 'power2.out' },
        )
        .to(btn, { scale: 1, duration: 0.6, ease: 'elastic.out(1, 0.45)' });
    }
  }

  flashTimer = window.setTimeout(() => {
    flash.value = false;
  }, 900);
  burstTimer = window.setTimeout(() => {
    burst.value = false;
  }, 750);
}

function onPowerEnter() {
  if (!isFancy()) return;
  const btn = powerBtnRef.value;
  if (!btn) return;
  gsap.killTweensOf(btn);
  gsap.to(btn, { scale: 1.04, duration: 0.3, ease: 'power2.out' });
}

function onPowerLeave() {
  if (!isFancy()) return;
  const btn = powerBtnRef.value;
  if (!btn) return;
  gsap.killTweensOf(btn);
  gsap.to(btn, { scale: 1, duration: 0.4, ease: 'power2.out' });
}

function pressPower() {
  pressPop(powerBtnRef.value);
}

function goToSetting(key: string) {
  router.push({ path: '/settings', query: { highlight: key } });
}

async function toggle() {
  if (vpnStore.loading) {
    await vpnStore.cancelCurrentOperation(true);
    return;
  }
  if (vpnStore.status.connected) {
    await vpnStore.disconnect();
    return;
  }
  vpnStore.clearDisconnectIntent();
  if (!vpnStore.selectedServerId) {
    vpnStore.connectError = t('connection.selectServerFirst');
    return;
  }
  await vpnStore.connectWithChain();
}

onUnmounted(() => {
  window.clearTimeout(flashTimer);
  window.clearTimeout(burstTimer);
  window.clearTimeout(serverCopyTimer);
});
</script>

<style scoped>.page {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 24px 20px 40px;
  min-height: 100%;
}

.page--split {
  flex-direction: row;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: center;
  gap: 26px;
}

.conn-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  width: 100%;
}

.page--split .conn-col {
  flex: 1 1 380px;
  max-width: 460px;
}

.conn-servers {
  flex: 1 1 460px;
  width: 100%;
  max-width: 620px;
  position: sticky;
  top: 0;
  animation: servers-in 420ms cubic-bezier(0.22, 1, 0.36, 1) both;
}

@keyframes servers-in {
  from {
    opacity: 0;
    transform: translateX(24px) scale(0.98);
  }
  to {
    opacity: 1;
    transform: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .conn-servers {
    animation: none;
  }
}

.wordmark {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 4px;
}

.wm-logo {
  width: 28px;
  height: 28px;
}

.wm-text {
  font-family: var(--font-display);
  font-size: 21px;
  font-weight: 400;
  letter-spacing: -0.025em;
  letter-spacing: 0.02em;
  margin: 0;
}

.lockdown-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  max-width: 520px;
  padding: 13px 0;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  color: #ff8a8a;
  font-size: 12.5px;
  line-height: 1.4;
}

.btn-wrap {
  position: relative;
  width: 148px;
  height: 148px;
  margin-top: 12px;
}

.ring-static {
  position: absolute;
  inset: -12px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 50%;
  pointer-events: none;
}

.ring-ping {
  position: absolute;
  inset: -12px;
  border: 1px solid color-mix(in oklab, var(--success) 60%, transparent);
  border-radius: 50%;
  pointer-events: none;
  animation: ring-swell 3s ease-out infinite;
}

.busy-arc {
  position: absolute;
  inset: -12px;
  border: 2px solid transparent;
  border-top-color: var(--primary);
  border-radius: 50%;
  pointer-events: none;
  animation: arc-spin 1500ms linear infinite;
}

.burst-ring {
  position: absolute;
  inset: 0;
  border: 2px solid var(--success);
  border-radius: 50%;
  pointer-events: none;
  animation: burst-out 700ms ease-out forwards;
}

.power-btn {
  position: relative;
  width: 148px;
  height: 148px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  border-radius: 50%;
  border: 1px solid var(--input);
  background: color-mix(in oklch, var(--foreground) 4%, transparent);
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  color: var(--muted-foreground);
  cursor: pointer;
  overflow: hidden;
  transition:
    color 300ms ease,
    border-color 300ms ease,
    box-shadow 500ms ease,
    transform 180ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.power-btn::before {
  content: '';
  position: absolute;
  top: -35%;
  left: 12%;
  width: 76%;
  height: 58%;
  border-radius: 50%;
  background: radial-gradient(ellipse at center, rgba(255, 255, 255, 0.1), transparent 68%);
  pointer-events: none;
}

.power-btn > svg,
.power-label {
  position: relative;
  z-index: 1;
}

.power-btn:hover:not(:disabled) {
  color: var(--foreground);
  border-color: color-mix(in oklch, var(--foreground) 32%, transparent);
  background: color-mix(in oklch, var(--foreground) 7%, transparent);
}

.power-btn:disabled {
  cursor: default;
  opacity: 0.8;
}

.power-btn--on {
  color: var(--success);
  border-color: color-mix(in oklab, var(--success) 55%, transparent);
  background: color-mix(in oklab, var(--success) 7%, transparent);
  box-shadow: 0 0 44px color-mix(in oklab, var(--success) 20%, transparent);
}

.connect-flash {
  animation: flash-fade 900ms ease-out;
}

.icon-pulse {
  animation: icon-throb 1s ease-in-out infinite;
}

.power-label {
  font-family: var(--font-label);
  font-size: 9px;
  font-weight: 400;
  letter-spacing: 0.13em;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.feature-pills {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
}

.feature-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 15px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  font-size: 11.5px;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    border-color 250ms ease,
    color 250ms ease,
    box-shadow 250ms ease,
    transform 180ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.feature-pill:hover {
  transform: translateY(-1px);
  border-color: rgba(255, 255, 255, 0.2);
  color: var(--foreground);
}

.feature-pill:active {
  transform: translateY(0) scale(0.97);
}

.feature-pill--on {
  border-color: color-mix(in oklab, var(--success) 40%, transparent);
  color: var(--success);
  background: color-mix(in oklab, var(--success) 7%, transparent);
  box-shadow: none;
}

.feature-pill--on:hover {
  color: var(--success);
}

.hop-route {
  font-size: 12px;
  color: var(--muted-foreground);
  margin: 0;
}

.server-card {
  position: relative;
  border-radius: 12px;
  display: flex;
  align-items: stretch;
  width: 316px;
  height: 56px;
  box-sizing: border-box;
  border-radius: 0;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  overflow: hidden;
  transition:
    border-color 250ms ease,
    box-shadow 350ms ease,
    transform 180ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.server-card:hover {
  transform: none;
  background: color-mix(in oklch, var(--foreground) 5%, transparent);
}

.server-main {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex: 1;
  min-width: 0;
  gap: 10px;
  padding: 0 12px;
  color: var(--foreground);
  text-decoration: none;
  transition: opacity 200ms ease;
}

.server-main--btn {
  border: none;
  background: transparent;
  cursor: pointer;
  font-family: inherit;
  text-align: left;
}

.server-main--plain {
  cursor: default;
}

.server-main--plain:hover {
  transform: none;
}

.chevron--open {
  transform: rotate(90deg);
}

.server-list-wrap {
  width: 100%;
  max-width: 560px;
}

.server-list-reveal-enter-active {
  transition:
    opacity 260ms cubic-bezier(0.22, 1, 0.36, 1),
    transform 300ms cubic-bezier(0.34, 1.3, 0.64, 1);
}
.server-list-reveal-leave-active {
  transition:
    opacity 160ms ease,
    transform 180ms ease;
}
.server-list-reveal-enter-from,
.server-list-reveal-leave-to {
  opacity: 0;
  transform: translateY(-10px) scale(0.98);
}

.pill-left {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}

.pill-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.pill-name {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 400;
  letter-spacing: -0.02em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: color 200ms ease;
}

.pill-sub {
  font-size: 11px;
  color: var(--muted-foreground);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.chevron {
  color: var(--muted-foreground);
  flex-shrink: 0;
  transition: transform 200ms ease;
}

.server-main:hover .chevron {
  transform: translateX(4px);
}
.server-main:hover .pill-name {
  color: var(--foreground);
}

.server-copy-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  align-self: stretch;
  flex-shrink: 0;
  border: 0;
  border-left: 1px solid var(--border);
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    color 200ms ease,
    background 200ms ease;
}

.server-copy-btn:hover:not(:disabled) {
  color: var(--foreground);
  background: color-mix(in oklch, var(--foreground) 6%, transparent);
}

.server-copy-btn:disabled {
  opacity: 0.35;
  cursor: default;
}

.server-copy-btn > svg {
  transition: transform 200ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.server-copy-btn:hover:not(:disabled) > svg {
  transform: scale(1.12);
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 1px;
  width: 100%;
  max-width: 520px;
  background: var(--border);
  border: 1px solid var(--border);
  border-radius: 14px;
  overflow: hidden;
}

.stat-card {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 14px 8px;
  border-radius: 0;
  border: 0;
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  color: var(--muted-foreground);
  transition:
    border-color 250ms ease,
    transform 180ms ease;
}

.stat-card:hover {
  border-color: rgba(255, 255, 255, 0.16);
  transform: translateY(-1px);
}

.stat-icon {
  color: var(--muted-foreground);
}

.stat-icon--down {
  color: var(--success);
}

.stat-icon--up {
  color: var(--primary);
}

.stat-value {
  font-family: var(--font-display);
  font-size: 13px;
  color: var(--foreground);
}

.stat-label {
  font-family: var(--font-label);
  font-size: 10.5px;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}


.stats-grid--pill {
  gap: 0;
  max-width: 560px;
  padding: 4px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
}
.stats-grid--pill .stat-card {
  flex: 1;
  border: 0;
  border-radius: 0;
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  padding: 12px 6px;
}
.stats-grid--pill .stat-card:hover {
  transform: none;
  background: color-mix(in oklch, var(--foreground) 4%, transparent);
}
.stats-grid--pill .stat-card + .stat-card::before {
  content: "";
  position: absolute;
  top: 22%;
  bottom: 22%;
  left: 0;
  width: 1px;
  background: var(--border);
}
.stats-grid--pill .stat-value {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 600;
  letter-spacing: -0.01em;
}
.stats-grid--pill .stat-label {
  font-family: var(--font-label);
  font-size: 9.5px;
  opacity: 0.7;
}
.stats-grid--pill .stat-icon {
  width: 13px;
  height: 13px;
}

.stats-grid--oversized {
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 18px 12px;
  max-width: 560px;
}
.stats-grid--oversized .stat-card {
  gap: 2px;
  padding: 6px 4px;
  border: 0;
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
}
.stats-grid--oversized .stat-card:hover {
  transform: none;
  border-color: transparent;
}
.stats-grid--oversized .stat-icon {
  width: 12px;
  height: 12px;
  opacity: 0.65;
}
.stats-grid--oversized .stat-value {
  font-family: var(--font-display);
  font-size: 27px;
  font-weight: 300;
  line-height: 1.1;
  letter-spacing: -0.02em;
  color: var(--foreground);
}
.stats-grid--oversized .stat-label {
  font-family: var(--font-label);
  font-size: 9px;
  letter-spacing: 0.14em;
  opacity: 0.55;
}

.stats-grid--signal {
  grid-template-columns: minmax(1.35fr, 1.45fr) repeat(3, minmax(0, 1fr));
  gap: 0;
  max-width: 620px;
  padding: 4px;
  border: 1px solid color-mix(in oklch, var(--home-accent, var(--ember)) 28%, var(--border));
  border-radius: var(--r-lg, 14px);
  background: color-mix(in oklch, var(--home-accent, var(--ember)) 3%, transparent);
}

.stats-grid--signal .stat-card {
  align-items: flex-start;
  min-width: 0;
  padding: 14px 15px;
  text-align: left;
}

.stats-grid--signal .stat-card + .stat-card {
  border-left: 1px solid var(--border);
}

.stats-grid--signal .stat-card:first-child {
  border-radius: var(--r-md, 10px);
  background: color-mix(in oklch, var(--home-accent, var(--ember)) 9%, transparent);
}

.stats-grid--signal .stat-card:first-child .stat-icon {
  color: var(--home-accent, var(--ember));
  width: 25px;
  height: 25px;
  padding: 5px;
  border: 1px solid color-mix(in oklch, var(--home-accent, var(--ember)) 34%, transparent);
  border-radius: 8px;
  background: color-mix(in oklch, var(--home-accent, var(--ember)) 11%, transparent);
}

.stats-grid--signal .stat-card:first-child .stat-value {
  margin-top: 1px;
  font-size: 23px;
  font-weight: 500;
  letter-spacing: -0.04em;
}

.stats-grid--signal .stat-card:not(:first-child) {
  justify-content: center;
  padding-inline: 12px;
}

.stats-grid--signal .stat-card:not(:first-child) .stat-value {
  font-size: 14px;
}

.stats-grid--signal .stat-card:not(:first-child) .stat-icon {
  width: 14px;
  height: 14px;
  opacity: 0.72;
}

.stats-grid--signal .stat-label {
  font-size: 9px;
  letter-spacing: 0.1em;
  opacity: 0.62;
}

.stats-grid--spectrum {
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0;
  max-width: 620px;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  border-radius: 0;
  background: transparent;
  overflow: visible;
}

.stats-grid--spectrum .stat-card {
  align-items: flex-start;
  min-width: 0;
  padding: 13px 16px 14px;
  border-left: 1px solid var(--border);
  text-align: left;
}

.stats-grid--spectrum .stat-card:first-child {
  padding-left: 0;
  border-left: 0;
}

.stats-grid--spectrum .stat-card::before {
  content: '';
  position: absolute;
  top: -1px;
  left: 16px;
  width: 28px;
  height: 2px;
  border-radius: 0 0 2px 2px;
  background: var(--home-accent, var(--ember));
}

.stats-grid--spectrum .stat-card:first-child::before {
  left: 0;
}

.stats-grid--spectrum .stat-card:nth-child(2)::before {
  background: var(--success);
}

.stats-grid--spectrum .stat-card:nth-child(3)::before {
  background: var(--primary);
}

.stats-grid--spectrum .stat-card:nth-child(4)::before {
  background: var(--muted-foreground);
}

.stats-grid--spectrum .stat-icon {
  width: 13px;
  height: 13px;
  margin-bottom: 3px;
  padding: 2px;
  border: 1px solid var(--border);
  border-radius: 5px;
  background: color-mix(in oklch, var(--foreground) 4%, transparent);
  opacity: 0.78;
}

.stats-grid--spectrum .stat-value {
  font-size: 16px;
  font-weight: 500;
  letter-spacing: -0.025em;
}

.stats-grid--spectrum .stat-label {
  font-size: 9px;
  letter-spacing: 0.1em;
  opacity: 0.58;
}

.error-msg {  max-width: 380px;
  font-size: 12.5px;
  color: var(--destructive);
  text-align: center;
  margin: 0;
}

.calib-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 12px;
  border-radius: 999px;
  border: 1px solid rgba(240, 211, 106, 0.25);
  background: rgba(240, 211, 106, 0.06);
  color: #f0d36a;
  font-size: 12px;
}

.calib-row-icon {
  flex-shrink: 0;
}

.calib-row-text {
  flex: 1;
  text-align: left;
}

.calib-row--warn {
  max-width: 460px;
  border-radius: 14px;
}

.calib-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid rgba(240, 211, 106, 0.4);
  background: rgba(240, 211, 106, 0.13);
  color: #ffe9a8;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
  transition: background 160ms ease, transform 160ms ease;
}

.calib-btn:hover {
  background: rgba(240, 211, 106, 0.22);
}

.calib-btn:active {
  transform: scale(0.95);
}

.spin {
  animation: rotate 0.8s linear infinite;
}

@keyframes rotate {
  from { transform: rotate(0deg); }
  to { transform: rotate(360deg); }
}

.fade-up-enter-active { transition: opacity 300ms cubic-bezier(0.22, 1, 0.36, 1), transform 320ms cubic-bezier(0.34, 1.3, 0.64, 1); }
.fade-up-leave-active { transition: opacity 160ms ease; }
.fade-up-enter-from,
.fade-up-leave-to { opacity: 0; transform: translateY(-6px) scale(0.985); }

.ping-good {
  color: var(--success);
}

.ping-ok {
  color: oklch(0.85 0.16 95);
}

.ping-slow {
  color: oklch(0.75 0.16 55);
}

.ping-bad {
  color: var(--destructive);
}

@keyframes ring-swell {
  0% {
    transform: scale(1);
    opacity: 0.8;
  }
  70% {
    transform: scale(1.35);
    opacity: 0;
  }
  100% {
    transform: scale(1.35);
    opacity: 0;
  }
}

@keyframes arc-spin {
  to {
    transform: rotate(360deg);
  }
}

@keyframes burst-out {
  0% {
    transform: scale(1);
    opacity: 1;
  }
  100% {
    transform: scale(1.9);
    opacity: 0;
  }
}

@keyframes flash-fade {
  0% {
    box-shadow: 0 0 90px color-mix(in oklab, var(--success) 55%, transparent);
  }
  100% {
    box-shadow: 0 0 44px color-mix(in oklab, var(--success) 20%, transparent);
  }
}

@keyframes icon-throb {
  0%,
  100% {
    opacity: 1;
  }
  50% {
    opacity: 0.45;
  }
}

.ip-pill {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  margin-top: 2px;
  padding: 8px 18px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
  color: var(--muted-foreground);
  font-size: 12px;
  font-weight: 500;
  transition:
    border-color 400ms ease,
    color 400ms ease,
    box-shadow 500ms ease,
    background 400ms ease;
}

.ip-orb {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  border-radius: 50%;
}

.ip-pill-text {
  white-space: nowrap;
  filter: blur(0);
  transition: filter 300ms ease;
}

.ip-pill--exposed {
  color: rgba(235, 238, 250, 0.55);
}

.ip-pill--secure {
  color: var(--success);
  border-color: color-mix(in oklab, var(--success) 40%, transparent);
  background: color-mix(in oklab, var(--success) 8%, transparent);
  box-shadow: 0 0 24px color-mix(in oklab, var(--success) 12%, transparent),
    0 8px 24px rgba(0, 0, 0, 0.35);
}

.orb-swap-enter-active,
.orb-swap-leave-active {
  transition:
    opacity 180ms ease,
    filter 220ms ease,
    transform 200ms ease;
}
.orb-swap-enter-from {
  opacity: 0;
  transform: scale(0.5);
  filter: blur(4px);
}
.orb-swap-leave-to {
  opacity: 0;
  transform: scale(1.4);
  filter: blur(4px);
}

@media (max-width: 560px) {
  .stats-grid {
    grid-template-columns: repeat(2, 1fr);
  }

  .stats-grid--signal {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .stats-grid--signal .stat-card:first-child {
    grid-column: 1 / -1;
  }

  .stats-grid--signal .stat-card:nth-child(3) {
    border-left: 0;
  }

  .stats-grid--spectrum {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }

  .stats-grid--spectrum .stat-card:nth-child(3) {
    border-left: 0;
  }
}
.status-pill {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  margin-top: 6px;
  padding: 9px 20px 9px 12px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  -webkit-backdrop-filter: none;
  box-shadow: none;
}

.status-track {
  position: relative;
  display: inline-flex;
  min-width: 0;
}

.stage-word {
  font-size: 13.5px;
  font-weight: 500;
  letter-spacing: 0.01em;
  white-space: nowrap;
}

.t-shimmer {
  position: relative;
  display: inline-block;
  color: #6e6e6e;
}

.t-shimmer::before {
  content: attr(data-text);
  position: absolute;
  inset: 0;
  pointer-events: none;
  background-image: linear-gradient(
    90deg,
    transparent 0%,
    transparent 40%,
    #ededed 50%,
    transparent 60%,
    transparent 100%
  );
  background-size: 400% 100%;
  background-repeat: no-repeat;
  -webkit-background-clip: text;
  background-clip: text;
  color: transparent;
  -webkit-text-fill-color: transparent;
  animation: t-shimmer 2000ms linear infinite;
}

@keyframes t-shimmer {
  0% {
    background-position: 100% 0;
  }
  100% {
    background-position: 0% 0;
  }
}

.stage-swap-enter-active,
.stage-swap-leave-active {
  transition:
    transform 150ms ease-in-out,
    filter 150ms ease-in-out,
    opacity 150ms ease-in-out;
}

.stage-swap-enter-from {
  transform: translateY(4px);
  filter: blur(2px);
  opacity: 0;
}

.stage-swap-leave-to {
  transform: translateY(-4px);
  filter: blur(2px);
  opacity: 0;
}

.status-pill-enter-active {
  transition:
    opacity 260ms ease,
    transform 320ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.status-pill-leave-active {
  transition:
    opacity 200ms ease,
    transform 200ms ease;
}

.status-pill-enter-from {
  opacity: 0;
  transform: translateY(10px) scale(0.96);
}

.status-pill-leave-to {
  opacity: 0;
  transform: translateY(6px) scale(0.98);
}

@media (prefers-reduced-motion: reduce) {
  .t-shimmer::before {
    animation: none !important;
  }
  .status-pill-enter-active,
  .status-pill-leave-active,
  .stage-swap-enter-active,
  .stage-swap-leave-active {
    transition: none !important;
  }
}
</style>
