<template>
  <div class="dc" :class="{ split: h.isSidebarMode.value, live: vpn.status.connected, busy: vpn.loading }" data-no-press>
    <main class="desk">
      <div class="guards" role="group" :aria-label="t('connection.cnShield')">
        <button v-for="guard in guards" :key="guard.key" :class="{ armed: guard.on }"
          :aria-label="`${guard.label}: ${guard.on ? 'ON' : 'OFF'}`" @click="h.goToSetting(guard.key)">
          <i aria-hidden="true" />{{ guard.label }}
        </button>
      </div>
      <p v-if="vpn.status.always_on_locked" class="notice"><Lock :size="15" />{{ t('connection.lockdownBanner') }}</p>

      <section class="route">
        <div class="destination" :key="server?.id" data-sensitive>
          <button class="select" :disabled="vpn.loading" @click="choose"
            :title="server ? t('connection.cnChangeServer') : t('connection.goToServers')">
            <PixelFlag v-if="server" :code="server.countryCode" :w="24" :h="16" :scale="2" />
            <Globe v-else :size="32" />
            <span class="name" :class="{ compact: name.length > 17 }" :title="name">{{ name }}</span>
            <ChevronRight :size="26" :class="{ open: h.showServerList.value }" />
          </button>
          <div v-if="server" class="address">
            <span>{{ server.protocol }}</span>
            <button @click="h.copyServerAddress()" :title="t('connection.copyIpTitle')">
              <span>{{ server.server }}</span><Check v-if="h.serverCopied.value" :size="14" /><Copy v-else :size="14" />
            </button>
          </div>
          <p v-if="vpn.status.multihop && h.hopRoute.value" class="hop">{{ h.hopRoute.value }}</p>
        </div>
        <div class="controls">
          <button class="coupler" :disabled="vpn.cancelling || vpn.operation === 'disconnect' || vpn.operation === 'repair'"
            @click="!server && !vpn.status.connected && !vpn.loading ? choose() : h.toggle()">
            <svg viewBox="0 0 72 32" width="72" height="32" fill="currentColor" aria-hidden="true">
              <path d="M0 15H72v2H0z" opacity=".2" />
              <g class="plug"><path d="M-12 14H13V9H24V23H13V18H-12zM24 11H30V14H24zM24 18H30V21H24z"/></g>
              <g class="socket"><path d="M42 8H57V14H84V18H57V24H42V21H49V18H42V14H49V11H42z"/></g>
              <path v-if="vpn.loading" class="packet" d="M33 13h6v6h-6z" />
            </svg>
            {{ !server && !vpn.status.connected && !vpn.loading ? t('connection.chooseServer') : h.powerLabel.value }}
          </button>
          <div class="state" role="status">
            <span v-if="vpn.loading && !vpn.cancelling && vpn.operation !== 'disconnect' && vpn.operation !== 'repair'" :key="vpn.operationLabel">{{ vpn.operationLabel }}</span>
            <span v-else-if="!vpn.loading && vpn.status.connected">{{ vpn.sessionDuration }}</span>
          </div>
        </div>
      </section>

      <aside v-if="h.isSidebarMode.value" class="side" data-sensitive><ConnServerPanel /></aside>
      <div v-if="h.isInlineMode.value && h.showServerList.value" class="picker" data-sensitive>
        <ServerPicker query="" compact />
      </div>
      <p v-if="vpn.connectError" class="notice" role="alert">{{ vpn.connectError }}</p>
      <p v-if="vpn.sessionSeconds >= 5 && vpn.status.connected && vpn.tunnelBlocked" class="notice">
        <ShieldAlert :size="16" />{{ t('calib.blocked') }}
        <button @click="h.goServers()">{{ t('calib.blockedAction') }}</button>
      </p>

      <section class="traffic" data-sensitive>
        <svg class="scope" viewBox="0 0 720 72" preserveAspectRatio="none" aria-hidden="true">
          <path d="M0 36H720" stroke="#ffffff55" stroke-dasharray="1 5" />
          <g v-for="(sample, i) in samples" :key="sample.id" class="sample" :style="{ transform: `translateX(${i * 6}px)` }">
            <rect v-if="sample.rx" x="0" :y="34 - height(sample.rx)" width="4" :height="height(sample.rx)" fill="var(--primary)" />
            <rect v-if="sample.tx" x="0" y="38" width="4" :height="height(sample.tx)" fill="#87ddc3" />
          </g>
        </svg>
        <dl>
          <div><dt><span class="rx">↓</span>{{ t('connection.down') }}</dt><dd>{{ vpn.speedRxFormatted }}</dd></div>
          <div><dt><span class="tx">↑</span>{{ t('connection.up') }}</dt><dd>{{ vpn.speedTxFormatted }}</dd></div>
          <div><dt>{{ t('connection.ping') }}</dt><dd :class="h.pingTierClass.value">{{ vpn.currentPingDisplay }}</dd></div>
        </dl>
      </section>
    </main>
  </div>
</template>

<script setup lang="ts">import { computed, ref, watch } from 'vue';
import { Check, ChevronRight, Copy, Globe, Lock, ShieldAlert } from '../../lib/appIcons';
import { t } from '../../i18n';
import PixelFlag from '../PixelFlag.vue';
import ServerPicker from '../servers/ServerPicker.vue';
import ConnServerPanel from '../ConnServerPanel.vue';
import { useConnectionHome } from './useConnectionHome';

const h = useConnectionHome();
const { vpn, selected: server } = h;
const name = computed(() => {
  const raw = h.serverName.value;
  return raw.replace(/[\p{Regional_Indicator}\uFE0F]/gu, '').trim() || raw;
});
const guards = computed(() => [
  { key: 'killswitch', on: vpn.settings.kill_switch, label: t('connection.cnKsShort') },
  { key: 'alwayson', on: vpn.settings.always_on, label: t('connection.cnAoShort') },
  { key: 'multihop', on: vpn.settings.multihop_enabled, label: t('connection.cnMhShort') },
]);
function choose() {
  if (h.isInlineMode.value && vpn.allServers.length) h.showServerList.value = !h.showServerList.value;
  else h.goServers();
}

const samples = ref<{ id: number; rx: number; tx: number }[]>([]);
watch(() => [vpn._prevPollTs, vpn.status.connected, server.value?.id] as const, ([id, live, node], prev) => {
  if (!live || node !== prev?.[2]) samples.value = [];
  if (!live || !id || id === prev?.[0]) return;
  samples.value = [...samples.value.slice(-119), { id, rx: vpn.status.speed_rx, tx: vpn.status.speed_tx }];
}, { immediate: true });
const peak = computed(() => Math.max(1, ...samples.value.map(s => Math.max(s.rx, s.tx))));
const height = (n: number) => Math.max(2, Math.round(33 * Math.sqrt(n / peak.value)));
</script>

<style scoped>.dc { display:flex; min-height:calc(100vh - 112px); position:relative; }
.desk { flex:1; min-width:0; display:flex; flex-direction:column; gap:16px; container-type:inline-size; }
.route,.notice,.side,.picker { width:min(100%,clamp(310px,48cqi,550px)); }
.side { min-height:0; height:clamp(170px,calc(100vh - 506px),420px); }
.side :deep(.csp) { min-height:0; }
.side :deep(.csp-head) { padding:0 0 8px; }
.side :deep(.csp-count) { display:none; }
.side :deep(.csp-body) { overscroll-behavior:contain; }
.split .route { padding:8px 0 4px; }
.split .controls { margin-top:21px; }
.split .scope { height:42px; }
.split .traffic { margin-top:auto; }
button { border:0; background:none; color:inherit; padding:0; display:inline-flex; align-items:center; gap:9px; text-align:left; }
button:disabled { cursor:default; }
button:focus-visible { outline:2px solid var(--primary); outline-offset:5px; }
.guards, .address, .hop, .state, dt { font:12px var(--font-mono); color:#b6b4bf; }
.guards { display:flex; flex-wrap:wrap; gap:8px 23px; }
.guards button { min-height:30px; }
.guards i { width:8px; height:8px; border:1px solid #85818c; }
.guards .armed { color:var(--foreground); }
.armed i { background:var(--primary); border-color:var(--primary); }
.route { margin:auto 0; padding:36px 0 12px; }
.destination { animation:assemble .32s steps(7,end); }
@keyframes assemble {
  from { opacity:.2; clip-path:inset(0 100% 0 0); transform:translateX(-8px); }
  to { opacity:1; clip-path:inset(0); transform:none; }
}
.select { gap:16px; max-width:100%; color:#f7f6f8; }
.select :deep(canvas) { outline:1px solid #ffffff30; border-radius:3px; }
.select > svg { flex:none; }
.select > svg:last-child { color:var(--primary); transition:transform .18s steps(4); }
.select:hover > svg:last-child { transform:translateX(5px); }
.select > svg.open:last-child { transform:rotate(90deg); }
.name { font:800 clamp(38px,7.6cqi,78px)/1.04 var(--font-poster); letter-spacing:-.019em; overflow-wrap:anywhere; display:-webkit-box; -webkit-box-orient:vertical; -webkit-line-clamp:2; text-shadow:0 2px 22px #000b; }
.name.compact { font-size:clamp(28px,4.7cqi,46px); }
.address { display:flex; gap:13px; align-items:center; margin-top:12px; }
.address > span { text-transform:uppercase; color:var(--primary); }
.address button { min-width:0; border-left:1px solid #ffffff40; padding:3px 0 3px 13px; }
.address button span { white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
.address svg { flex:none; }
.guards button:hover,.address button:hover { color:var(--primary); }
.hop { margin-top:12px; overflow-wrap:anywhere; }
.controls { display:flex; align-items:center; flex-wrap:wrap; gap:10px 16px; margin-top:34px; }
.coupler { --wire:var(--primary); gap:16px; min-height:52px; padding-right:18px; font:600 15px var(--font-mono); color:#eee9f6; border:1px solid #caaaeb55; background:#19161e; border-radius:5px; transition:background .16s, border-color .16s; }
.coupler svg { color:var(--wire); overflow:hidden; flex:none; }
.live .coupler { --wire:#87ddc3; background:#111b19; border-color:#87ddc34d; }
.busy .coupler { --wire:var(--primary); }
.coupler:hover:not(:disabled) { border-color:var(--wire); background:#242229; }
.coupler:active:not(:disabled) { transform:translateY(1px); }
.plug,.socket { transition:transform .29s cubic-bezier(.25,.9,.3,1.3); }
.socket { --direction:-1; }.plug { --direction:1; }
.coupler:hover g { transform:translateX(calc(var(--direction) * 4px)); }
.live .coupler g { transform:translateX(calc(var(--direction) * 9px)); }
.live .coupler:hover g { transform:translateX(calc(var(--direction) * 6px)); }
.busy .coupler g { animation:link .8s steps(5) infinite alternate; }
.packet { animation:send .8s steps(6) infinite; }
@keyframes link { from { transform:translateX(calc(var(--direction) * -4px)); } to { transform:translateX(calc(var(--direction) * 3px)); } }
@keyframes send { from { transform:translateX(-7px); opacity:0; } 50% { opacity:1; } to { transform:translateX(7px); opacity:0; } }
.state { text-shadow:0 1px 6px black; color:#87ddc3; }
.busy .state { color:var(--primary); }
.state span { display:block; animation:assemble .22s steps(6) both; }
.traffic { width:min(100%,620px); }
.scope { display:block; width:100%; height:72px; }
.sample { transition:transform .28s steps(6); }
.sample rect { animation:rise .3s steps(5) both; transform-origin:0 36px; }
@keyframes rise { from { transform:scaleY(.1); } }
dl { display:grid; grid-template-columns:repeat(3,minmax(0,1fr)); gap:12px; }
dt { display:flex; gap:7px; margin-bottom:6px; }
dd { font:500 clamp(15px,3cqi,24px) var(--font-mono); letter-spacing:-.05em; overflow-wrap:anywhere; }
.rx { color:var(--primary); }.tx,.ping-good { color:#87ddc3; }.ping-slow,.ping-bad { color:#ffb092; }
.notice { display:flex; align-items:center; gap:10px; color:#ffc6a7; background:#251817ee; border-left:2px solid currentColor; padding:12px; font-size:13px; overflow-wrap:anywhere; white-space:pre-wrap; }
.notice button { margin-left:auto; text-decoration:underline; }
.notice svg { flex:none; }
.picker { background:#101013f5; padding:10px; border:1px solid #ffffff20; border-radius:8px; }
@container (max-width: 470px) {
  .guards { gap:12px; font-size:11px; }
  .select { gap:10px; }
  .controls { margin-top:24px; }
  .coupler { font-size:14px; gap:10px; }
}
@media (prefers-reduced-motion:reduce) { .dc * { animation:none!important; transition:none!important; } }
</style>
