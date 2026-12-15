<template>
  <div
    class="mc"
    :class="{ 'mc--split': h.isSidebarMode.value }"
    :style="shapes"
    data-no-press
  >
    <div class="mc-col">
      <div v-if="vpn.status.always_on_locked" class="mc-banner mc-banner--lock">
        <Lock :size="16" aria-hidden="true" />
        <span v-text="t('connection.lockdownBanner')" />
      </div>

      <section class="mc-hero" :class="heroClass">
        <span
          class="mc-hero-blob"
          :style="{ clipPath: heroShape }"
          aria-hidden="true"
        />

        <div class="mc-hero-copy">
          <p class="mc-state">
            <i class="mc-state-dot" aria-hidden="true" />
            <span v-text="h.ipStatusLabel.value" />
          </p>

          <Transition name="mc-swap" mode="out-in">
            <h1 :key="heroHeading" class="mc-hero-title" v-text="heroHeading" />
          </Transition>

          <p class="mc-hero-sub" v-text="heroSub" />

          <div class="mc-hero-meta" data-sensitive>
            <span class="mc-meta-pill">
              <Orbit :size="13" aria-hidden="true" />
              <b v-text="vpn.sessionDuration" />
            </span>
            <span v-if="vpn.status.multihop && h.hopRoute.value" class="mc-meta-pill mc-meta-pill--hop">
              <Shuffle :size="12" aria-hidden="true" />
              <span v-text="h.hopRoute.value" />
            </span>
          </div>
        </div>

        <div class="mc-fab-stage">
          <span v-if="h.loading.value" class="mc-fab-ring" aria-hidden="true" />
          <span v-else-if="h.connected.value" class="mc-fab-halo" aria-hidden="true" />
          <button
            v-ripple
            type="button"
            class="mc-fab"
            :class="{
              'is-on': h.connected.value,
              'is-busy': h.loading.value,
            }"
            :style="{ '--fab-shape': fabShape }"
            :aria-pressed="h.connected.value"
            :aria-label="h.powerLabel.value"
            @click="h.toggle()"
          >
            <Power :size="36" :class="{ 'mc-pulse': h.loading.value }" aria-hidden="true" />
            <span class="mc-fab-lbl" v-text="h.powerLabel.value" />
          </button>
        </div>
      </section>

      <div class="mc-bento" data-sensitive>
        <div class="mc-node">
          <button
            v-if="h.isInlineMode.value"
            v-ripple
            type="button"
            class="mc-node-main"
            @click="h.showServerList.value = !h.showServerList.value"
          >
            <span class="mc-flag-av" aria-hidden="true">
              <img v-if="flagUrl" :src="flagUrl" alt="" draggable="false" />
              <Globe v-else :size="22" />
            </span>
            <span class="mc-node-copy">
              <span class="mc-kicker" v-text="t('connection.cnRoute')" />
              <span class="mc-node-name" v-text="h.serverName.value" />
              <span class="mc-node-sub" v-text="h.serverSub.value" />
            </span>
            <ChevronRight
              :size="18"
              class="mc-node-chev"
              :class="{ 'is-open': h.showServerList.value }"
              aria-hidden="true"
            />
          </button>

          <div v-else-if="h.isSidebarMode.value" class="mc-node-main mc-node-main--plain">
            <span class="mc-flag-av" aria-hidden="true">
              <img v-if="flagUrl" :src="flagUrl" alt="" draggable="false" />
              <Globe v-else :size="22" />
            </span>
            <span class="mc-node-copy">
              <span class="mc-kicker" v-text="t('connection.cnRoute')" />
              <span class="mc-node-name" v-text="h.serverName.value" />
              <span class="mc-node-sub" v-text="h.serverSub.value" />
            </span>
          </div>

          <router-link v-else to="/servers" class="mc-node-main">
            <span class="mc-flag-av" aria-hidden="true">
              <img v-if="flagUrl" :src="flagUrl" alt="" draggable="false" />
              <Globe v-else :size="22" />
            </span>
            <span class="mc-node-copy">
              <span class="mc-kicker" v-text="t('connection.cnRoute')" />
              <span class="mc-node-name" v-text="h.serverName.value" />
              <span class="mc-node-sub" v-text="h.serverSub.value" />
            </span>
            <span class="mc-node-cta" v-text="t('connection.cnChangeServer')" />
            <ChevronRight :size="17" class="mc-node-chev" aria-hidden="true" />
          </router-link>

          <button
            v-ripple
            type="button"
            class="mc-copy-btn"
            :class="{ 'is-done': h.serverCopied.value }"
            :disabled="!h.selected.value"
            :title="t('connection.copyIpTitle')"
            @click="h.copyServerAddress()"
          >
            <Check v-if="h.serverCopied.value" :size="16" aria-hidden="true" />
            <Copy v-else :size="16" aria-hidden="true" />
          </button>
        </div>

        <div class="mc-ping-tile" :class="h.pingTierClass.value">
          <div class="mc-ring" aria-hidden="true">
            <svg viewBox="0 0 64 64">
              <circle class="mc-ring-bg" cx="32" cy="32" r="26" />
              <circle
                class="mc-ring-fg"
                cx="32"
                cy="32"
                r="26"
                :stroke-dasharray="CIRC"
                :stroke-dashoffset="ringOffset"
              />
            </svg>
            <Activity :size="17" class="mc-ring-ico" />
          </div>
          <div class="mc-ping-copy">
            <span class="mc-kicker" v-text="t('connection.ping')" />
            <strong class="mc-ping-val" v-text="pingBig" />
          </div>
        </div>
      </div>

      <Transition name="mc-list">
        <div v-if="h.isInlineMode.value && h.showServerList.value" class="mc-inline-list" data-sensitive>
          <ServerPicker query="" compact />
        </div>
      </Transition>

      <div class="mc-metrics" data-sensitive>
        <div class="mc-mcard mc-mcard--first">
          <span class="mc-mico mc-mico--down" aria-hidden="true">
            <HardDriveDownload :size="18" />
          </span>
          <div class="mc-mcopy">
            <span class="mc-kicker" v-text="t('connection.down')" />
            <strong class="mc-mval" v-text="vpn.speedRxFormatted" />
          </div>
        </div>

        <div class="mc-mcard mc-mcard--last">
          <span class="mc-mico mc-mico--up" aria-hidden="true">
            <HardDriveUpload :size="18" />
          </span>
          <div class="mc-mcopy">
            <span class="mc-kicker" v-text="t('connection.up')" />
            <strong class="mc-mval" v-text="vpn.speedTxFormatted" />
          </div>
        </div>
      </div>

      <div class="mc-guards" role="group" :aria-label="t('connection.cnShield')">
        <button
          v-ripple
          type="button"
          class="mc-qt"
          :class="{ 'is-on': vpn.settings.kill_switch, 'is-danger': vpn.settings.kill_switch }"
          @click="h.goToSetting('killswitch')"
        >
          <span class="mc-qt-ico" aria-hidden="true"><ShieldAlert :size="17" /></span>
          <span class="mc-qt-copy">
            <span class="mc-qt-name" v-text="t('connection.cnKsShort')" />
            <span class="mc-qt-state" v-text="vpn.settings.kill_switch ? t('analysis.active') : t('analysis.off')" />
          </span>
        </button>

        <button
          v-ripple
          type="button"
          class="mc-qt"
          :class="{ 'is-on': vpn.settings.always_on, 'is-danger': vpn.settings.always_on }"
          @click="h.goToSetting('alwayson')"
        >
          <span class="mc-qt-ico" aria-hidden="true"><Lock :size="17" /></span>
          <span class="mc-qt-copy">
            <span class="mc-qt-name" v-text="t('connection.cnAoShort')" />
            <span class="mc-qt-state" v-text="vpn.settings.always_on ? t('analysis.active') : t('analysis.off')" />
          </span>
        </button>

        <button
          v-ripple
          type="button"
          class="mc-qt"
          :class="{ 'is-on': vpn.settings.multihop_enabled }"
          @click="h.goToSetting('multihop')"
        >
          <span class="mc-qt-ico" aria-hidden="true"><Shuffle :size="17" /></span>
          <span class="mc-qt-copy">
            <span class="mc-qt-name" v-text="t('connection.cnMhShort')" />
            <span class="mc-qt-state" v-text="vpn.settings.multihop_enabled ? t('analysis.active') : t('analysis.off')" />
          </span>
        </button>
      </div>

      <p v-if="vpn.connectError" class="mc-banner mc-banner--err" v-text="vpn.connectError" />

      <div
        v-if="vpn.sessionSeconds >= 5 && h.connected.value && vpn.tunnelBlocked"
        class="mc-banner mc-banner--warn"
      >
        <ShieldAlert :size="16" aria-hidden="true" />
        <span class="mc-banner-text" v-text="t('calib.blocked')" />
        <button v-ripple type="button" class="mc-banner-btn" @click="h.goServers()" v-text="t('calib.blockedAction')" />
      </div>
    </div>

    <div v-if="h.isSidebarMode.value" class="mc-side" data-sensitive>
      <ConnServerPanel />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import {
  Activity,
  Check,
  ChevronRight,
  Copy,
  Globe,
  HardDriveDownload,
  HardDriveUpload,
  Lock,
  Orbit,
  Power,
  ShieldAlert,
  Shuffle,
} from '../../lib/appIcons';
import { t } from '../../i18n';
import { vRipple } from '../../lib/ripple';
import { shapeVars } from '../../lib/shapes';
import { flagSrc } from '../servers/useServerPicker';
import ServerPicker from '../servers/ServerPicker.vue';
import ConnServerPanel from '../ConnServerPanel.vue';
import { useConnectionHome } from './useConnectionHome';

const h = useConnectionHome();
const { vpn } = h;
const shapes = shapeVars();

const flagUrl = computed(() => flagSrc(h.selected.value?.countryCode));

const heroClass = computed(() => ({
  'is-on': h.connected.value,
  'is-busy': h.loading.value,
  'is-locked': !h.connected.value && vpn.status.always_on_locked,
}));

const heroHeading = computed(() => {
  if (h.loading.value) return t('connection.cnTunnelBusy');
  if (h.connected.value) return t('connection.cnTunnelUp');
  return t('connection.cnTunnelDown');
});

const heroSub = computed(() => {
  if (h.loading.value) return t('connection.cnTapCancel');
  if (h.connected.value) return t('connection.cnTapDisconnect');
  return t('connection.cnTapConnect');
});

const heroShape = computed(() => {
  if (h.loading.value) return 'var(--sh-flower)';
  if (h.connected.value) return 'var(--sh-cookie)';
  return 'var(--sh-clover)';
});

const fabShape = computed(() => {
  if (h.loading.value) return 'var(--sh-flower)';
  if (h.connected.value) return 'var(--sh-cookie)';
  return 'var(--sh-squircle)';
});

const pingBig = computed(() => {
  const ms = vpn.currentPingMs;
  if (ms !== null && ms !== undefined) return `${ms} ms`;
  if (h.connected.value && vpn.sessionSeconds < 6) return '…';
  return '—';
});

const CIRC = 2 * Math.PI * 26;
const ringOffset = computed(() => {
  const ms = vpn.currentPingMs;
  if (ms === null || ms === undefined) return CIRC * 0.85;
  const pct = Math.max(0.14, Math.min(1, 1 - ms / 320));
  return CIRC * (1 - pct);
});
</script>

<style scoped>.mc {
  --ms-ease: cubic-bezier(0.2, 0, 0, 1);
  --ms-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
  display: flex;
  justify-content: center;
  width: 100%;
  min-height: 100%;
  padding: 6px 0 24px;
}

.mc--split {
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 20px;
}

.mc-col {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  max-width: 720px;
}

.mc--split .mc-col {
  flex: 1 1 420px;
  max-width: 560px;
}

.mc-side {
  flex: 1 1 360px;
  max-width: 500px;
  width: 100%;
  position: sticky;
  top: 0;
}

.mc-hero {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 24px;
  min-height: 214px;
  padding: 26px 28px 26px 30px;
  border-radius: 32px;
  background: var(--surface-container-high);
  color: var(--foreground);
  transition:
    background 0.48s var(--ms-ease),
    color 0.48s var(--ms-ease);
}

.mc-hero.is-busy {
  background: #36285a;
  color: #eaddff;
}

.mc-hero.is-on {
  background: #173c2e;
  color: #c5f2dc;
}

.mc-hero.is-locked {
  background: #55232e;
  color: #ffdad9;
}

.mc-hero-blob {
  position: absolute;
  z-index: -1;
  top: -70px;
  right: -46px;
  width: 280px;
  aspect-ratio: 1;
  background: currentColor;
  opacity: 0.08;
  transition: clip-path 0.85s var(--ms-spring);
}

.mc-hero-copy {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}

.mc-state {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  margin: 0;
  font-size: 13px;
  font-weight: 500;
  opacity: 0.85;
}

.mc-state-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--outline);
}

.mc-hero.is-busy .mc-state-dot {
  background: #d0bcff;
  animation: mc-dot 1.2s ease-in-out infinite;
}

.mc-hero.is-on .mc-state-dot {
  background: #8bd5a2;
  box-shadow: 0 0 0 0 rgba(139, 213, 162, 0.55);
  animation: mc-live 2.2s ease-out infinite;
}

.mc-hero.is-locked .mc-state-dot {
  background: #ffb4ab;
}

@keyframes mc-live {
  70% { box-shadow: 0 0 0 9px rgba(139, 213, 162, 0); }
  100% { box-shadow: 0 0 0 0 rgba(139, 213, 162, 0); }
}

@keyframes mc-dot {
  50% { opacity: 0.3; transform: scale(0.8); }
}

.mc-hero-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 32px;
  font-weight: 500;
  line-height: 1.08;
  letter-spacing: -0.025em;
  color: inherit;
}

.mc-hero-sub {
  margin: 0;
  font-size: 13.5px;
  line-height: 1.4;
  opacity: 0.74;
}

.mc-hero-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 7px;
  margin-top: 8px;
}

.mc-meta-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 28px;
  padding: 0 12px;
  border-radius: 999px;
  background: color-mix(in srgb, currentColor 12%, transparent);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

.mc-meta-pill b { font-weight: 600; }

.mc-fab-stage {
  position: relative;
  display: grid;
  place-items: center;
  width: 146px;
  height: 146px;
  flex: none;
}

.mc-fab-halo {
  position: absolute;
  inset: -6px;
  border-radius: 50%;
  border: 2px solid rgba(139, 213, 162, 0.35);
  animation: mc-halo 2.6s ease-out infinite;
  pointer-events: none;
}

@keyframes mc-halo {
  0% { transform: scale(0.94); opacity: 0.7; }
  100% { transform: scale(1.16); opacity: 0; }
}

.mc-fab-ring {
  position: absolute;
  inset: -6px;
  border-radius: 50%;
  border: 2.5px solid transparent;
  border-top-color: #d0bcff;
  border-right-color: #d0bcff;
  animation: mc-rot 1s linear infinite;
  pointer-events: none;
}

@keyframes mc-rot { to { transform: rotate(360deg); } }

.mc-fab {
  position: relative;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 7px;
  width: 136px;
  height: 136px;
  border: 0;
  background: var(--primary-container);
  color: var(--on-primary-container);
  clip-path: var(--fab-shape);
  cursor: pointer;
  transition:
    clip-path 0.7s var(--ms-spring),
    background 0.38s var(--ms-ease),
    color 0.38s var(--ms-ease),
    transform 0.36s var(--ms-spring);
}

.mc-fab:hover {
  transform: scale(1.04);
  background: color-mix(in srgb, var(--primary-container) 84%, white);
}

.mc-fab:active {
  transform: scale(0.95);
}

.mc-fab.is-on {
  background: #8bd5a2;
  color: #003824;
}

.mc-fab.is-on:hover {
  background: #9ce0b1;
}

.mc-fab.is-busy {
  background: var(--primary);
  color: var(--primary-foreground);
}

.mc-fab-lbl {
  font-family: var(--font-sans);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.01em;
}

.mc-pulse {
  animation: mc-pulse 1s ease-in-out infinite;
}

@keyframes mc-pulse {
  50% { opacity: 0.45; transform: scale(0.92); }
}

.mc-bento {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 196px;
  gap: 10px;
}

.mc-node {
  display: flex;
  align-items: stretch;
  gap: 4px;
  padding: 6px;
  border-radius: 26px;
  background: var(--surface-container);
  min-width: 0;
}

.mc-node-main {
  position: relative;
  overflow: hidden;
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 12px 14px;
  border: 0;
  border-radius: 20px;
  background: transparent;
  color: var(--foreground);
  text-decoration: none;
  text-align: left;
  cursor: pointer;
  transition: background 0.18s var(--ms-ease);
}

.mc-node-main:hover:not(.mc-node-main--plain) {
  background: var(--surface-container-high);
}

.mc-node-main--plain { cursor: default; }

.mc-flag-av {
  flex: none;
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  background: var(--surface-container-highest);
  color: var(--primary);
  clip-path: var(--sh-squircle);
  overflow: hidden;
  transition: clip-path 0.5s var(--ms-spring), transform 0.5s var(--ms-spring);
}

.mc-node-main:hover:not(.mc-node-main--plain) .mc-flag-av {
  clip-path: var(--sh-cookie);
  transform: rotate(6deg);
}

.mc-flag-av img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.mc-node-copy {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.mc-kicker {
  font-size: 11px;
  font-weight: 500;
  color: var(--muted-foreground);
  letter-spacing: 0.01em;
}

.mc-node-name {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 500;
  color: var(--foreground);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mc-node-sub {
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--muted-foreground);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mc-node-cta {
  flex: none;
  padding: 5px 11px;
  border-radius: 999px;
  background: var(--secondary-container);
  color: var(--on-secondary-container);
  font-size: 11.5px;
  font-weight: 500;
}

.mc-node-chev {
  flex: none;
  color: var(--muted-foreground);
  transition: transform 0.35s var(--ms-spring);
}

.mc-node-chev.is-open { transform: rotate(90deg); }

.mc-copy-btn {
  position: relative;
  overflow: hidden;
  flex: none;
  display: grid;
  place-items: center;
  width: 48px;
  border: 0;
  border-radius: 20px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
  cursor: pointer;
  transition: background 0.18s ease, color 0.18s ease;
}

.mc-copy-btn:hover:not(:disabled) {
  background: var(--surface-container-highest);
  color: var(--foreground);
}

.mc-copy-btn.is-done {
  background: #173c2e;
  color: #8bd5a2;
}

.mc-copy-btn:disabled { opacity: 0.35; cursor: default; }

.mc-ping-tile {
  --pc: var(--primary);
  display: flex;
  align-items: center;
  gap: 13px;
  padding: 14px 16px;
  border-radius: 26px;
  background: var(--surface-container);
}

.mc-ping-tile.ping-good { --pc: #8bd5a2; }
.mc-ping-tile.ping-ok { --pc: #e8d17a; }
.mc-ping-tile.ping-slow { --pc: #ffb59b; }
.mc-ping-tile.ping-bad { --pc: #f2b8b5; }

.mc-ring {
  position: relative;
  flex: none;
  width: 52px;
  height: 52px;
  display: grid;
  place-items: center;
}

.mc-ring svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}

.mc-ring circle { fill: none; stroke-width: 4; }
.mc-ring-bg { stroke: color-mix(in srgb, var(--foreground) 12%, transparent); }
.mc-ring-fg {
  stroke: var(--pc);
  stroke-linecap: round;
  transition: stroke-dashoffset 0.7s var(--ms-ease), stroke 0.3s ease;
}

.mc-ring-ico { color: var(--pc); opacity: 0.9; }

.mc-ping-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.mc-ping-val {
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 500;
  color: var(--foreground);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.mc-inline-list {
  padding: 12px;
  border-radius: 26px;
  background: var(--surface-container-low);
}

.mc-metrics {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 3px;
}

.mc-mcard {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 15px 18px;
  border-radius: 10px;
  background: var(--surface-container);
}

.mc-mcard--first {
  border-top-left-radius: 24px;
  border-bottom-left-radius: 24px;
}

.mc-mcard--last {
  border-top-right-radius: 24px;
  border-bottom-right-radius: 24px;
}

.mc-mico {
  flex: none;
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  border-radius: 14px;
  background: var(--surface-container-high);
  color: var(--primary);
}

.mc-mico--down { background: rgba(139, 213, 162, 0.16); color: #8bd5a2; }
.mc-mico--up { background: rgba(208, 188, 255, 0.16); color: #d0bcff; }

.mc-mcopy { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.mc-mval {
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 500;
  color: var(--foreground);
  font-variant-numeric: tabular-nums;
}

.mc-guards {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
}

.mc-qt {
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 13px 14px;
  border: 0;
  border-radius: 22px;
  background: var(--surface-container);
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
  transition:
    background 0.24s var(--ms-ease),
    color 0.24s var(--ms-ease),
    border-radius 0.42s var(--ms-spring),
    transform 0.32s var(--ms-spring);
}

.mc-qt:hover { background: var(--surface-container-high); }
.mc-qt:active { transform: scale(0.975); }

.mc-qt.is-on {
  border-radius: 28px;
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.mc-qt.is-danger {
  background: #55232e;
  color: #ffdad9;
}

.mc-qt-ico {
  flex: none;
  display: grid;
  place-items: center;
  width: 36px;
  height: 36px;
  border-radius: 50%;
  background: var(--surface-container-highest);
  color: var(--muted-foreground);
  transition: background 0.24s ease, color 0.24s ease;
}

.mc-qt.is-on .mc-qt-ico {
  background: var(--primary);
  color: var(--primary-foreground);
}

.mc-qt.is-danger .mc-qt-ico {
  background: #ffb4ab;
  color: #54101b;
}

.mc-qt-copy { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
.mc-qt-name {
  font-size: 13px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.mc-qt-state {
  font-size: 11.5px;
  opacity: 0.72;
}

.mc-banner {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 0;
  padding: 13px 16px;
  border-radius: 20px;
  font-size: 13px;
  line-height: 1.4;
}

.mc-banner--lock,
.mc-banner--err {
  background: #55232e;
  color: #ffdad9;
}

.mc-banner--warn {
  background: #48381d;
  color: #ffe1ad;
}

.mc-banner-text { flex: 1; }

.mc-banner-btn {
  position: relative;
  overflow: hidden;
  flex: none;
  height: 34px;
  padding: 0 15px;
  border: 0;
  border-radius: 999px;
  background: #f2c374;
  color: #3a2600;
  font-family: var(--font-sans);
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}

.mc-swap-enter-active { transition: opacity 0.22s ease, transform 0.32s var(--ms-spring); }
.mc-swap-leave-active { transition: opacity 0.12s ease; }
.mc-swap-enter-from { opacity: 0; transform: translateY(6px); }
.mc-swap-leave-to { opacity: 0; }

@media (max-width: 680px) {
  .mc-hero { grid-template-columns: 1fr; justify-items: start; }
  .mc-bento { grid-template-columns: 1fr; }
  .mc-guards { grid-template-columns: 1fr; }
}

@media (prefers-reduced-motion: reduce) {
  .mc *, .mc *::before, .mc *::after {
    animation: none !important;
    transition-duration: 0.01ms !important;
  }
}
</style>
