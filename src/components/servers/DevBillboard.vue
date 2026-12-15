<template>
  <section
    ref="rootRef"
    class="dv-bb"
    :class="{ 'dv-bb--live': live, 'dv-bb--empty': !node }"
    :aria-label="t('servers.dvRoute')"
    :style="rampStyle"
  >
    <header class="dv-bb-top">
      <p class="dv-bb-state" :class="`is-${state}`">
        <i class="dv-bb-led" aria-hidden="true"></i>
        <span v-text="stateLabel" />
      </p>
      <p v-if="node" class="dv-bb-addr">
        <span v-text="node.protocol" />
        <span class="dv-bb-sep" aria-hidden="true">/</span>
        <span class="dv-bb-host" v-text="hostPort" />
      </p>
      <span v-if="node && isUdp(node)" class="dv-bb-tag" :title="udpTip(node)" v-text="udpLabel(node)" />
    </header>

    <div ref="mainRef" class="dv-bb-main">
      <div
        :key="node ? node.id : 'none'"
        ref="nameRef"
        class="dv-bb-name"
        :class="{ 'dv-bb-name--hint': !node }"
        role="heading"
        aria-level="2"
      >
        <template v-if="node">
          <span v-for="(line, i) in lines" :key="i" class="dv-bb-w" :style="{ '--ln': i }">
            {{ line }}<i v-if="live && i === lines.length - 1" class="dv-bb-caret" aria-hidden="true"></i
            ><i v-if="i === lines.length - 1" class="dv-bb-base" aria-hidden="true"></i>
          </span>
        </template>
        <span v-else class="dv-bb-w" v-text="t('servers.pkPickNode')" />
      </div>

      <p
        v-if="node"
        ref="msRef"
        class="dv-bb-ms"
        :class="[tier, { 'is-none': ms === null }]"
        :aria-label="ms === null ? t('servers.pkUntested') : `${ms} ms`"
      >
        <b :key="`${node.id}:${ms}`">{{ ms === null ? '—' : ms }}<i class="dv-bb-base" aria-hidden="true"></i></b>
        <u v-if="ms !== null">ms</u>
      </p>
    </div>

    <footer class="dv-bb-foot">
      <ol class="dv-rt">
        <li class="dv-rn dv-rn--edge">
          <i class="dv-sq dv-sq--on" aria-hidden="true"></i>
          <span class="dv-rl" v-text="t('servers.dvYou')" />
        </li>
        <li class="dv-link" aria-hidden="true"></li>

        <template v-if="multihop">
          <li class="dv-rn" :class="{ 'is-dim': !entry }">
            <i class="dv-sq" :class="{ 'dv-sq--on': !!entry }" aria-hidden="true"></i>
            <span class="dv-rl" v-text="entry ? plain(entry.name) : t('servers.dvNoEntry')" />
            <span v-if="entry" class="dv-rm" v-text="msText(entry.latencyMs)" />
          </li>
          <li class="dv-link" aria-hidden="true"></li>
        </template>

        <li class="dv-rn" :class="{ 'is-dim': !node }">
          <i class="dv-sq" :class="{ 'dv-sq--on': !!node, 'dv-sq--live': live }" aria-hidden="true"></i>
          <span class="dv-rl" v-text="node ? plain(node.name) : '—'" />
          <span v-if="node" class="dv-rm" v-text="msText(ms)" />
        </li>
        <li class="dv-link" aria-hidden="true"></li>

        <li class="dv-rn dv-rn--edge">
          <i class="dv-sq" :class="{ 'dv-sq--on': live }" aria-hidden="true"></i>
          <span class="dv-rl" v-text="t('servers.dvNet')" />
        </li>
      </ol>

      <dl v-if="stats" class="dv-bb-kv" :class="tier">
        <div>
          <dt v-text="t('servers.pkJitter')" />
          <dd><template v-if="stats.jitter !== null">{{ stats.jitter }}<u>ms</u></template><template v-else>—</template></dd>
        </div>
        <div>
          <dt v-text="t('servers.pkSuccess')" />
          <dd><template v-if="stats.reliability !== null">{{ stats.reliability }}<u>%</u></template><template v-else>—</template></dd>
        </div>
        <div>
          <dt v-text="t('servers.pkSeen')" />
          <dd v-text="agoLabel(stats.lastOkAt)" />
        </div>
        <div class="dv-bb-q">
          <dt v-text="t('servers.pkQuality')" />
          <dd>
            {{ stats.score ?? '—' }}
            <span class="dv-bb-meter" aria-hidden="true"><i :style="{ '--w': qualityPx }"></i></span>
          </dd>
        </div>
      </dl>
    </footer>
  </section>
</template>

<script setup lang="ts">import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { t } from '../../i18n';
import { useVpnStore } from '../../stores/vpn';
import { pingTier } from '../../lib/geo';
import { rampUrl, RAMP_ROWS } from '../../lib/ditherRamp';
import { syncDitherRest } from '../../appearance/dither';
import { agoLabel, isUdp, portOf, statsOf, udpLabel, udpTip } from './useServerPicker';


const vpn = useVpnStore();

const node = computed(() => vpn.selectedServer);
const live = computed(() => vpn.status.connected && !!node.value);
const multihop = computed(() => vpn.settings.multihop_enabled);
const entry = computed(() => (multihop.value ? vpn.entryServer : null));
const ms = computed<number | null>(() => {
  const v = node.value?.latencyMs;
  return v === null || v === undefined ? null : v;
});
const tier = computed(() => pingTier(ms.value));
const stats = computed(() => (node.value ? statsOf(vpn, node.value) : null));
const qualityPx = computed(() => `${Math.round(((stats.value?.score ?? 0) / 100) * 19) * 5}px`);

const state = computed<'live' | 'idle' | 'none'>(() => (!node.value ? 'none' : live.value ? 'live' : 'idle'));
const stateLabel = computed(() =>
  state.value === 'live'
    ? t('servers.pkConnected')
    : state.value === 'idle'
      ? t('servers.dvIdle')
      : t('servers.dvNone'),
);

const hostPort = computed(() => {
  const s = node.value;
  if (!s) return '';
  const port = portOf(s);
  return port ? `${s.server}:${port}` : s.server;
});

const msText = (v: number | null | undefined) => (v === null || v === undefined ? '—' : `${v} ms`);

const NOISE = /[\p{Extended_Pictographic}\p{Regional_Indicator}\uFE0F\u200D]/gu;

function plain(name: string): string {
  const clean = name.replace(NOISE, '').replace(/\s+/g, ' ').trim();
  return clean || name.trim();
}

function splitName(text: string): string[] {
  const words = text.split(' ').filter(Boolean);
  if (words.length <= 2) return words;
  let best = 1;
  let bestMax = Infinity;
  for (let i = 1; i < words.length; i++) {
    const longest = Math.max(words.slice(0, i).join(' ').length, words.slice(i).join(' ').length);
    if (longest < bestMax) {
      bestMax = longest;
      best = i;
    }
  }
  return [words.slice(0, best).join(' '), words.slice(best).join(' ')];
}

const lines = computed<string[]>(() => (node.value ? splitName(plain(node.value.name)) : []));

const rampStyle = { '--ramp': rampUrl(), '--rows': RAMP_ROWS };

const rootRef = ref<HTMLElement | null>(null);
const mainRef = ref<HTMLElement | null>(null);
const nameRef = ref<HTMLElement | null>(null);
const msRef = ref<HTMLElement | null>(null);

const MIN_FIT = 0.4;
const CELL_PER_EM = 0.027;
const DROP_PER_EM = 0.12;

function belowBaseline(box: HTMLElement | null): number | null {
  const mark = box?.querySelector<HTMLElement>('.dv-bb-base:last-of-type');
  const marks = box ? box.querySelectorAll<HTMLElement>('.dv-bb-base') : [];
  const last = marks.length ? marks[marks.length - 1] : mark;
  if (!box || !last) return null;
  return box.getBoundingClientRect().bottom - last.getBoundingClientRect().bottom;
}

function align(): number | null {
  const name = nameRef.value;
  const num = msRef.value;
  if (!name) return null;
  name.style.setProperty('--lift', '0px');
  num?.style.setProperty('--lift', '0px');
  const bn = belowBaseline(name);
  const bm = belowBaseline(num);
  if (bn === null) return null;
  const floor = Math.max(bn, bm ?? bn);
  name.style.setProperty('--lift', `${(floor - bn).toFixed(2)}px`);
  if (num && bm !== null) num.style.setProperty('--lift', `${(floor - bm).toFixed(2)}px`);
  const marks = name.querySelectorAll<HTMLElement>('.dv-bb-base');
  const last = marks[marks.length - 1];
  const main = mainRef.value;
  return main && last ? main.getBoundingClientRect().bottom - last.getBoundingClientRect().bottom : null;
}

function fit() {
  const el = nameRef.value;
  const main = mainRef.value;
  if (!el || !main) return;
  el.style.setProperty('--fit', '1');
  el.style.setProperty('--wrap', 'nowrap');
  const avail = el.clientWidth;
  if (avail <= 0) return;
  let need = 0;
  el.querySelectorAll<HTMLElement>('.dv-bb-w').forEach((w) => {
    need = Math.max(need, w.scrollWidth);
  });
  const want = need > avail ? (avail / need) * 0.985 : 1;
  el.style.setProperty('--fit', Math.max(MIN_FIT, want).toFixed(4));
  el.style.setProperty('--wrap', want < MIN_FIT ? 'normal' : 'nowrap');
  const px = parseFloat(getComputedStyle(el).fontSize) || 80;
  main.style.setProperty('--cell', `${Math.min(4, Math.max(2, Math.round(px * CELL_PER_EM)))}px`);
  const gap = align();
  if (gap === null) return;
  const drop = Math.round(px * DROP_PER_EM);
  main.style.setProperty('--fo', `${Math.max(0, gap - drop).toFixed(1)}px`);
}

let raf = 0;
const queueFit = () => {
  if (raf) return;
  raf = requestAnimationFrame(() => {
    raf = 0;
    fit();
  });
};

let ro: ResizeObserver | null = null;
let lastWidth = 0;

onMounted(() => {
  fit();
  void document.fonts?.ready.then(queueFit);
  document.fonts?.addEventListener?.('loadingdone', queueFit);
  if (rootRef.value && 'ResizeObserver' in window) {
    ro = new ResizeObserver((entries) => {
      const w = Math.round(entries[0]?.contentRect.width ?? 0);
      if (Math.abs(w - lastWidth) < 1) return;
      lastWidth = w;
      queueFit();
    });
    ro.observe(rootRef.value);
  }
  nextTick(syncDitherRest);
});

onBeforeUnmount(() => {
  ro?.disconnect();
  document.fonts?.removeEventListener?.('loadingdone', queueFit);
  if (raf) cancelAnimationFrame(raf);
});

watch([lines, ms], () => nextTick(fit), { flush: 'post' });
watch(live, () => nextTick(syncDitherRest), { flush: 'post' });
</script>

<style scoped>.dv-bb {
  --step: steps(3, end);
  --cell: 4px;
  position: relative;
  container-type: inline-size;
  display: flex;
  flex-direction: column;
  border: 1px solid #ffffff1a;
  border-radius: var(--r-lg);
  background:
    radial-gradient(circle, #ffffff0d 0.8px, transparent 1px) 0 0 / 6px 6px,
    var(--surface-recessed);
  box-shadow: inset 0 1px 0 #ffffff0a, var(--dev-shadow-1);
  overflow: hidden;
  color: var(--foreground);
}

.tier-good { --tc: var(--success); }
.tier-ok { --tc: #e3c872; }
.tier-slow { --tc: #ec9b62; }
.tier-bad { --tc: #ff7c88; }

.dv-bb-top {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 34px;
  padding: 14px 20px 0 20px;
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--muted-foreground);
}

.dv-bb-state {
  display: inline-flex;
  align-items: center;
  gap: 9px;
  flex: none;
  font-weight: 600;
}

.dv-bb-led {
  width: 7px;
  height: 7px;
  background: #5c5c63;
}

.dv-bb-state.is-idle { color: var(--primary); }
.dv-bb-state.is-idle .dv-bb-led { background: var(--primary); box-shadow: 0 0 6px #caaaeb88; }

.dv-bb-state.is-live { color: var(--success); }
.dv-bb-state.is-live .dv-bb-led {
  background: var(--success);
  box-shadow: 0 0 8px #7fd6a2aa;
  animation: dv-bb-pulse 1.4s step-end infinite;
}

.dv-bb-addr {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  margin-left: auto;
}

.dv-bb-host {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.dv-bb-sep { color: #ffffff30; }

.dv-bb-tag {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 18px;
  padding: 0 6px;
  border: 1px solid #7fd6a24d;
  border-radius: 2px;
  background: #7fd6a214;
  color: #9be3b8;
  font-size: 10px;
  letter-spacing: 0.02em;
}

.dv-bb-main {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: end;
  column-gap: 22px;
  padding: 10px 22px 14px 20px;
  --ramp-h: calc(var(--rows) * var(--cell));
  --fo: 16px;
  -webkit-mask:
    var(--ramp) left bottom var(--fo) / calc(4 * var(--cell)) var(--ramp-h) repeat-x,
    linear-gradient(#000 0 0) left top / 100% calc(100% - var(--fo) - var(--ramp-h)) no-repeat;
  mask:
    var(--ramp) left bottom var(--fo) / calc(4 * var(--cell)) var(--ramp-h) repeat-x,
    linear-gradient(#000 0 0) left top / 100% calc(100% - var(--fo) - var(--ramp-h)) no-repeat;
}

.dv-bb-name {
  grid-column: 1;
  min-width: 0;
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  justify-items: start;
  font-family: var(--font-poster);
  font-weight: 880;
  font-size: calc(clamp(56px, 17.5cqi, 184px) * var(--fit, 1));
  line-height: 0.86;
  letter-spacing: -0.012em;
  color: var(--foreground);
}

.dv-bb-name--hint {
  font-size: clamp(40px, 9cqi, 84px);
  font-weight: 760;
  color: var(--muted-foreground);
}

.dv-bb-name {
  position: relative;
  top: calc(var(--lift, 0px) * -1);
}

.dv-bb-w {
  display: block;
  width: max-content;
  max-width: 100%;
  white-space: var(--wrap, nowrap);
  overflow-wrap: anywhere;
  animation: dv-bb-type 0.5s steps(10, end) backwards;
  animation-delay: calc(var(--ln, 0) * 110ms);
}

.dv-bb-base {
  display: inline-block;
  width: 0;
  height: 0;
  vertical-align: baseline;
}

.dv-bb-caret {
  display: inline-block;
  width: 0.1em;
  height: 0.62em;
  margin-left: 0.08em;
  background: var(--primary);
  vertical-align: baseline;
  animation: dv-bb-blink 1.1s step-end infinite;
}

.dv-bb-ms {
  grid-column: 2;
  position: relative;
  top: calc(var(--lift, 0px) * -1);
  display: flex;
  align-items: flex-start;
  gap: 5px;
  font-family: var(--font-poster);
  font-weight: 900;
  font-size: clamp(72px, 22.5cqi, 232px);
  line-height: 0.8;
  letter-spacing: -0.02em;
  color: var(--tc, var(--foreground));
}

.dv-bb-ms b {
  font-weight: inherit;
  animation: dv-bb-type 0.34s steps(4, end) backwards;
  animation-delay: 140ms;
}

.dv-bb-ms.is-none { --tc: #4a4a52; }

.dv-bb-ms u {
  margin-top: 0.1em;
  font-family: var(--font-mono);
  font-size: max(12px, 0.11em);
  font-weight: 400;
  letter-spacing: 0;
  text-decoration: none;
  color: var(--muted-foreground);
}

@keyframes dv-bb-type {
  from { clip-path: inset(-0.3em 100% -0.3em -0.1em); }
  to { clip-path: inset(-0.3em -0.1em -0.3em -0.1em); }
}

@keyframes dv-bb-blink {
  0%,
  49.9% { opacity: 1; }
  50%,
  100% { opacity: 0; }
}

@keyframes dv-bb-pulse {
  0%,
  49.9% { opacity: 1; }
  50%,
  100% { opacity: 0.4; }
}

.dv-bb-foot {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px 24px;
  padding: 12px 20px 13px;
  border-top: 1px dashed #ffffff1c;
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--muted-foreground);
}

.dv-rt {
  flex: 1 1 360px;
  min-width: 0;
  list-style: none;
  display: flex;
  align-items: center;
}

.dv-rn {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  max-width: 190px;
}

.dv-rl {
  min-width: 0;
  font-family: var(--font-sans);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--foreground);
}

.dv-rn.is-dim .dv-rl { color: var(--muted-foreground); }

.dv-rm {
  flex: none;
  font-variant-numeric: tabular-nums;
}

.dv-sq {
  flex: none;
  display: block;
  width: 9px;
  height: 9px;
  border: 2px solid #4a4a52;
  background: var(--surface-recessed);
  transition:
    background 0.12s var(--step),
    border-color 0.12s var(--step);
}

.dv-sq--on {
  border-color: var(--primary);
  background: var(--primary);
}

.dv-sq--live {
  border-color: var(--success);
  background: var(--success);
  box-shadow: 0 0 8px #7fd6a299;
  animation: dv-bb-pulse 1.4s step-end infinite;
}

.dv-link {
  position: relative;
  flex: 1 1 18px;
  min-width: 14px;
  height: 2px;
  margin: 0 9px;
  background: repeating-linear-gradient(90deg, #ffffff26 0 3px, transparent 3px 6px);
}

.dv-link::after {
  content: '';
  position: absolute;
  inset: 0;
  opacity: 0;
  background: repeating-linear-gradient(90deg, var(--primary) 0 8px, transparent 8px 40px);
  background-size: 40px 2px;
}

.dv-bb--live .dv-link::after {
  opacity: 1;
  animation: dv-bb-flow 1s steps(5, end) infinite;
}

@keyframes dv-bb-flow {
  to { background-position: 40px 0; }
}

.dv-bb-kv {
  flex: none;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 20px;
}

.dv-bb-kv > div {
  display: flex;
  align-items: baseline;
  gap: 7px;
}

.dv-bb-kv dt { color: var(--tertiary-foreground, #808084); }

.dv-bb-kv dd {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  color: var(--foreground);
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.dv-bb-kv u {
  margin-left: 2px;
  text-decoration: none;
  font-size: 10px;
  color: var(--muted-foreground);
}

.dv-bb-meter {
  position: relative;
  flex: none;
  width: 55px;
  height: 8px;
  background: repeating-linear-gradient(90deg, #ffffff17 0 3px, transparent 3px 5px);
}

.dv-bb-meter > i {
  position: absolute;
  inset: 0 auto 0 0;
  width: var(--w, 0px);
  background: repeating-linear-gradient(90deg, var(--tc, var(--primary)) 0 3px, transparent 3px 5px);
  transition: width 0.28s steps(7, end);
}

@container (max-width: 600px) {
  .dv-bb-main { column-gap: 14px; padding-left: 16px; padding-right: 16px; }
  .dv-bb-top { padding-left: 16px; padding-right: 16px; }
  .dv-bb-foot { padding-left: 16px; padding-right: 16px; }
  .dv-rn--edge .dv-rl { display: none; }
  .dv-rt { flex-basis: 100%; }
  .dv-bb-addr { display: none; }
  .dv-bb-tag { margin-left: auto; }
}

@media (prefers-reduced-motion: reduce) {
  .dv-bb *,
  .dv-bb *::before,
  .dv-bb *::after {
    animation: none !important;
    transition-duration: 0.01ms !important;
  }
}

html.motion-simple .dv-bb *,
html.motion-simple .dv-bb *::before,
html.motion-simple .dv-bb *::after {
  animation: none !important;
}
</style>
