<template>
  <div
    class="mp"
    :class="{ 'mp--compact': compact, 'mp--bloom': bloom, 'mp--busy': p.busy.value }"
    data-sensitive
    data-no-press
    :style="shapeStyle"
  >
    <section v-if="!compact" class="mp-hero" :class="heroClass" :aria-label="t('servers.pkPicked')">
      <span class="mp-hero-mark" aria-hidden="true"></span>

      <Transition name="mp-swap" mode="out-in">
        <div v-if="hero" :key="hero.id" class="mp-hero-body">
          <p class="mp-state">
            <i class="mp-state-dot" aria-hidden="true"></i>
            <span v-text="connected ? t('servers.pkLive') : t('servers.pkPicked')" />
          </p>
          <div class="mp-hero-id">
            <span class="mp-av mp-av--hero" aria-hidden="true">
              <img v-if="heroFlag" :src="heroFlag" alt="" draggable="false" />
              <Globe v-else :size="24" />
            </span>
            <div class="mp-hero-text">
              <h2 class="mp-hero-name" v-text="hero.name" />
              <p class="mp-hero-meta">
                <span class="mp-proto" v-text="hero.protocol" />
                <span v-text="heroHost" />
              </p>
              <div v-if="heroTags.length" class="mp-tags">
                <span
                  v-for="tag in heroTags"
                  :key="tag.key"
                  class="mp-tag"
                  :class="`mp-tag--${tag.key}`"
                  :title="tag.tip"
                  v-text="tag.text"
                />
              </div>
            </div>
          </div>
          <dl class="mp-facts">
            <div class="mp-fact">
              <dt v-text="t('servers.pkQuality')" />
              <dd v-text="heroStats.score ?? '—'" />
            </div>
            <div class="mp-fact">
              <dt v-text="t('servers.pkJitter')" />
              <dd v-text="heroStats.jitter === null ? '—' : `${heroStats.jitter} ms`" />
            </div>
            <div class="mp-fact">
              <dt v-text="t('servers.pkSuccess')" />
              <dd v-text="heroStats.reliability === null ? '—' : `${heroStats.reliability}%`" />
            </div>
            <div class="mp-fact">
              <dt v-text="t('servers.pkSeen')" />
              <dd v-text="p.ago(heroStats.lastOkAt)" />
            </div>
          </dl>
        </div>
        <div v-else key="none" class="mp-hero-body mp-hero-body--empty">
          <p class="mp-hero-none" v-text="t('servers.pkPickNode')" />
        </div>
      </Transition>

      <div
        class="mp-gauge"
        :class="heroTier"
        role="img"
        :aria-label="hero && hero.latencyMs !== null && hero.latencyMs !== undefined ? `${hero.latencyMs} ms` : t('servers.pkUntested')"
      >
        <svg viewBox="0 0 72 72" aria-hidden="true">
          <circle class="mp-gauge-track" cx="36" cy="36" r="30" />
          <circle
            class="mp-gauge-bar"
            cx="36"
            cy="36"
            r="30"
            :stroke-dasharray="CIRC"
            :stroke-dashoffset="ringOffset"
          />
        </svg>
        <span class="mp-gauge-num">
          <b v-text="hero && hero.latencyMs !== null && hero.latencyMs !== undefined ? hero.latencyMs : '—'" />
          <em>ms</em>
        </span>
      </div>
    </section>

    <div v-if="!compact" class="mp-bar" role="toolbar" :aria-label="t('servers.pkFilters')">
      <div class="mp-chips">
        <button
          v-ripple
          type="button"
          class="mp-chip"
          :class="{ 'is-on': filters.size === 0 }"
          :aria-pressed="filters.size === 0"
          @click="p.clearFilters()"
        >
          <span class="mp-chip-check"><Check :size="15" /></span>
          <span v-text="t('servers.pkAll')" />
          <em v-text="counts.all" />
        </button>
        <button
          v-for="c in chipDefs"
          :key="c.key"
          v-ripple
          type="button"
          class="mp-chip"
          :class="{ 'is-on': filters.has(c.key) }"
          :aria-pressed="filters.has(c.key)"
          :disabled="counts[c.key] === 0 && !filters.has(c.key)"
          @click="p.toggleFilter(c.key)"
        >
          <span class="mp-chip-check"><Check :size="15" /></span>
          <span v-text="c.label" />
          <em v-text="counts[c.key]" />
        </button>
      </div>

      <div class="mp-seg" role="group" :aria-label="t('servers.pkSort')">
        <button
          v-ripple
          type="button"
          class="mp-seg-btn"
          :class="{ 'is-on': sort === 'ping' }"
          :aria-pressed="sort === 'ping'"
          @click="p.setSort('ping')"
        >
          <span class="mp-chip-check"><Check :size="15" /></span>
          <span v-text="t('servers.pkSortPing')" />
        </button>
        <button
          v-ripple
          type="button"
          class="mp-seg-btn"
          :class="{ 'is-on': sort === 'name' }"
          :aria-pressed="sort === 'name'"
          @click="p.setSort('name')"
        >
          <span class="mp-chip-check"><Check :size="15" /></span>
          <span v-text="t('servers.pkSortName')" />
        </button>
      </div>
    </div>

    <div class="mp-groups">
      <section
        v-for="g in buckets"
        :key="g.code"
        class="mp-group"
        :class="{ 'mp-group--shut': isShut(g.code) }"
      >
        <button
          v-ripple
          type="button"
          class="mp-ghead"
          :aria-expanded="!isShut(g.code)"
          :title="isShut(g.code) ? t('servers.pkOpen') : t('servers.pkShut')"
          @click="toggleGroup(g.code)"
        >
          <span v-if="p.bySub.value" class="mp-gbadge" :style="{ color: p.subTone(g.code), background: p.subTint(g.code, 0.2) }">
            <component :is="p.subGlyph(g.code)" :size="16" aria-hidden="true" />
          </span>
          <span v-else class="mp-gbadge mp-gbadge--flag" aria-hidden="true">
            <img v-if="flagSrc(g.code)" :src="flagSrc(g.code) || ''" alt="" draggable="false" />
            <Globe v-else :size="16" />
          </span>
          <span class="mp-gname" v-text="g.name" />
          <span class="mp-gcount" v-text="p.countLabel(g.servers.length)" />
          <span v-if="g.best !== null" class="mp-gbest" :class="p.tierOf(g.best)">
            <span v-text="t('servers.pkBest')" /> <b v-text="g.best" /><em>ms</em>
          </span>
          <ChevronDown :size="18" class="mp-gchev" aria-hidden="true" />
        </button>

        <div class="mp-gbody">
          <div class="mp-gclip">
            <TransitionGroup tag="ul" name="mp-flip" class="mp-list">
              <li
                v-for="(s, i) in g.servers"
                :key="s.id"
                class="mp-item"
                :class="{ 'is-early': (index.get(s.id) ?? 99) < EARLY }"
                :style="{
                  '--i': Math.min(index.get(s.id) ?? 0, EARLY - 1),
                  '--sh-pick': `var(--sh-${personalShape(s.id)})`,
                  '--acts': multihop ? '102px' : '68px',
                }"
              >
                <button
                  v-ripple="p.stateOf(s) !== 'expired'"
                  type="button"
                  class="mp-row"
                  :class="rowClass(s, i, g.servers.length)"
                  :disabled="p.stateOf(s) === 'expired'"
                  :aria-current="isOn(s) ? 'true' : undefined"
                  @click="p.hop(s.id)"
                >
                  <span class="mp-avw">
                    <span class="mp-av" aria-hidden="true">
                      <img v-if="flagSrc(s.countryCode)" :src="flagSrc(s.countryCode) || ''" alt="" draggable="false" />
                      <Globe v-else :size="20" />
                    </span>
                    <i v-if="p.stateOf(s) === 'connected'" class="mp-pip" aria-hidden="true"></i>
                  </span>

                  <span class="mp-txt">
                    <span class="mp-name">
                      <span class="mp-name-text" v-text="s.name" />
                      <Star v-if="p.isFav(s.id)" :size="13" class="mp-favmark" aria-hidden="true" />
                      <span
                        v-if="isUdp(s)"
                        class="mp-tag"
                        :class="s.udp === 'full' ? 'mp-tag--udp' : 'mp-tag--udp2'"
                        :title="udpTip(s)"
                        v-text="udpLabel(s)"
                      />
                      <span v-if="p.isEntry(s.id)" class="mp-tag mp-tag--entry" :title="t('servers.entryTitle')">
                        <Shuffle :size="11" aria-hidden="true" />
                      </span>
                      <span v-if="p.stateOf(s) === 'blocked'" class="mp-tag mp-tag--blocked">
                        <Lock :size="11" aria-hidden="true" /> {{ t('servers.pkBlocked') }}
                      </span>
                      <span v-if="p.stateOf(s) === 'expired'" class="mp-tag mp-tag--blocked" v-text="t('servers.pkExpired')" />
                    </span>
                    <span class="mp-meta">
                      <span class="mp-proto" v-text="s.protocol" />
                      <span v-text="s.server" />
                    </span>
                  </span>

                  <span class="mp-gap" aria-hidden="true"></span>

                  <span class="mp-sig" :class="p.tierOf(s.latencyMs)">
                    <template v-if="hoppingId === s.id">
                      <Loader2 :size="20" class="mp-spin" aria-hidden="true" />
                    </template>
                    <template v-else>
                      <span class="mp-bars" aria-hidden="true">
                        <i
                          v-for="k in 5"
                          :key="k"
                          :class="{ on: k <= p.ladder(s.latencyMs) }"
                          :style="{ '--k': k }"
                        ></i>
                      </span>
                      <span class="mp-ms">
                        <template v-if="s.latencyMs !== null && s.latencyMs !== undefined">
                          <b v-text="s.latencyMs" /><em>ms</em>
                        </template>
                        <span v-else-if="vpn.latencyLoading" class="mp-dots" aria-hidden="true"><i></i><i></i><i></i></span>
                        <template v-else>—</template>
                      </span>
                    </template>
                  </span>
                </button>

                <div class="mp-acts">
                  <button
                    v-ripple
                    type="button"
                    class="mp-act mp-act--fav"
                    :class="{ 'is-on': p.isFav(s.id) }"
                    :title="t('servers.favTitle')"
                    :aria-pressed="p.isFav(s.id)"
                    @click.stop="p.toggleFav(s.id)"
                  >
                    <Star :size="17" />
                  </button>
                  <button
                    v-if="multihop"
                    v-ripple
                    type="button"
                    class="mp-act"
                    :class="{ 'is-on': p.isEntry(s.id) }"
                    :title="t('servers.entryTitle')"
                    :aria-pressed="p.isEntry(s.id)"
                    @click.stop="p.setEntry(s.id)"
                  >
                    <Shuffle :size="17" />
                  </button>
                  <button
                    v-ripple
                    type="button"
                    class="mp-act"
                    :class="{ 'is-done': copiedId === s.id }"
                    :title="t('connection.copyIpTitle')"
                    @click.stop="p.copyIp(s)"
                  >
                    <Check v-if="copiedId === s.id" :size="17" />
                    <Copy v-else :size="17" />
                  </button>
                </div>
              </li>
            </TransitionGroup>
          </div>
        </div>
      </section>

      <div v-if="!buckets.length" class="mp-empty">
        <span class="mp-empty-mark" aria-hidden="true"><Filter :size="26" /></span>
        <p v-text="query.trim() ? t('servers.noServersMatch', { query }) : t('servers.pkNoMatch')" />
        <button v-if="filters.size" v-ripple type="button" class="mp-empty-btn" @click="p.clearFilters()" v-text="t('servers.pkReset')" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { Check, ChevronDown, Copy, Filter, Globe, Loader2, Lock, Shuffle, Star } from '../../lib/appIcons';
import { t } from '../../i18n';
import { personalShape, shapeVars } from '../../lib/shapes';
import { vRipple } from '../../lib/ripple';
import type { ServerEntry } from '../../lib/geo';
import { flagSrc, isUdp, udpLabel, udpTip, useServerPicker, type PickFilter } from './useServerPicker';

const props = withDefaults(defineProps<{ query?: string; compact?: boolean }>(), {
  query: '',
  compact: false,
});

const p = useServerPicker(() => props.query);
const { vpn, filters, sort, buckets, counts, selected, connected, multihop, hoppingId, arriveId, copiedId } = p;

const shapeStyle = shapeVars();

const EARLY = 15;
const bloom = ref(true);
const ready = ref(false);
let bloomTimer = 0;
onMounted(() => {
  requestAnimationFrame(() => (ready.value = true));
  bloomTimer = window.setTimeout(() => (bloom.value = false), 1800);
});
onBeforeUnmount(() => window.clearTimeout(bloomTimer));

const shut = ref<Set<string>>(new Set());
const forceOpen = computed(() => p.hasQuery.value || filters.value.size > 0);
const isShut = (code: string) => shut.value.has(code) && !forceOpen.value;
function toggleGroup(code: string) {
  const next = new Set(shut.value);
  if (next.has(code)) next.delete(code);
  else next.add(code);
  shut.value = next;
}

const index = computed(() => {
  const map = new Map<string, number>();
  let n = 0;
  for (const g of buckets.value) for (const s of g.servers) map.set(s.id, n++);
  return map;
});

const chipDefs = computed<{ key: PickFilter; label: string }[]>(() => [
  { key: 'fav', label: t('servers.pkFav') },
  { key: 'udp', label: 'UDP' },
  { key: 'fast', label: t('servers.pkFast') },
]);

const isOn = (s: ServerEntry) => {
  const st = p.stateOf(s);
  return st === 'connected' || st === 'selected';
};

function rowClass(s: ServerEntry, i: number, n: number) {
  const st = p.stateOf(s);
  return {
    'is-solo': n === 1,
    'is-first': n > 1 && i === 0,
    'is-last': n > 1 && i === n - 1,
    'is-on': st === 'connected' || st === 'selected',
    'mp-row--connected': st === 'connected',
    'mp-row--selected': st === 'selected',
    'mp-row--hopping': hoppingId.value === s.id,
    'mp-row--blocked': st === 'blocked',
    'mp-row--expired': st === 'expired',
    'mp-row--arrive': arriveId.value === s.id,
  };
}

const hero = selected;
const heroFlag = computed(() => flagSrc(hero.value?.countryCode));
const heroTier = computed(() => p.tierOf(hero.value?.latencyMs));
const heroClass = computed(() => ({
  'mp-hero--live': connected.value && !!hero.value,
  'mp-hero--empty': !hero.value,
}));
const heroHost = computed(() => {
  const s = hero.value;
  if (!s) return '';
  const port = p.portOf(s);
  return port ? `${s.server}:${port}` : s.server;
});
const heroStats = computed(() =>
  hero.value
    ? p.stats(hero.value)
    : { rtt: null, jitter: null, attempts: 0, drops: 0, reliability: null, lastOkAt: null, score: null },
);
const heroTags = computed(() => {
  const s = hero.value;
  if (!s) return [];
  const tags: { key: string; text: string; tip: string }[] = [];
  if (isUdp(s)) tags.push({ key: s.udp === 'full' ? 'udp' : 'udp2', text: udpLabel(s), tip: udpTip(s) });
  if (s.transport && s.transport !== 'tcp') tags.push({ key: 'net', text: s.transport, tip: s.transport });
  if (p.isEntry(s.id)) tags.push({ key: 'entry', text: t('servers.pkEntryOn'), tip: t('servers.entryTitle') });
  return tags;
});

const CIRC = 2 * Math.PI * 30;
const ringOffset = computed(() => {
  const fill = ready.value && hero.value ? p.fillOf(hero.value.latencyMs) : 0;
  return CIRC * (1 - fill / 100);
});
</script>

<style scoped>.mp {
  --mp-ease: cubic-bezier(0.2, 0, 0, 1);
  --mp-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
  display: flex;
  flex-direction: column;
  gap: 16px;
  container-type: inline-size;
  color: var(--foreground);
}

.mp--compact {
  gap: 8px;
  max-height: min(58vh, 480px);
  overflow-y: auto;
  padding-right: 2px;
}

.tier-good { --tc: #8bd5a2; }
.tier-ok { --tc: #e8d17a; }
.tier-slow { --tc: #ffb59b; }
.tier-bad { --tc: #f2b8b5; }

.mp-hero {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 18px;
  min-height: 176px;
  padding: 22px 24px 22px 26px;
  border-radius: 28px;
  background: var(--secondary-container);
  color: var(--on-secondary-container);
  transition:
    background 0.45s var(--mp-ease),
    color 0.45s var(--mp-ease);
}

.mp-hero--live {
  background: var(--primary-container);
  color: var(--on-primary-container);
}

.mp-hero--empty {
  background: var(--surface-container-low);
  color: var(--muted-foreground);
  outline: 1px dashed var(--outline-variant);
  outline-offset: -1px;
}

.mp-hero-mark {
  position: absolute;
  z-index: -1;
  top: -78px;
  right: -64px;
  width: 250px;
  aspect-ratio: 1;
  background: currentColor;
  opacity: 0.07;
  clip-path: var(--sh-flower);
  transition: clip-path 0.9s var(--mp-spring);
}

.mp-hero--live .mp-hero-mark {
  clip-path: var(--sh-cookie);
}

.mp-hero-body {
  display: grid;
  gap: 14px;
  min-width: 0;
}

.mp-state {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0.02em;
  opacity: 0.86;
}

.mp-state-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: currentColor;
  opacity: 0.55;
}

.mp-hero--live .mp-state-dot {
  background: #8bd5a2;
  opacity: 1;
  box-shadow: 0 0 0 0 rgba(139, 213, 162, 0.55);
  animation: mp-live 2.2s ease-out infinite;
}

@keyframes mp-live {
  70% { box-shadow: 0 0 0 9px rgba(139, 213, 162, 0); }
  100% { box-shadow: 0 0 0 0 rgba(139, 213, 162, 0); }
}

.mp-hero-id {
  display: flex;
  align-items: center;
  gap: 16px;
  min-width: 0;
}

.mp-hero-text {
  display: grid;
  gap: 5px;
  min-width: 0;
}

.mp-hero-name {
  font-family: var(--font-display);
  font-size: 26px;
  font-weight: 500;
  line-height: 1.1;
  letter-spacing: -0.02em;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mp-hero-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  font-size: 13px;
  opacity: 0.8;
}

.mp-hero-meta > span:last-child {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}

.mp-hero-none {
  font-family: var(--font-display);
  font-size: 18px;
}

.mp-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 3px;
}

.mp-facts {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, auto));
  justify-content: start;
  gap: 8px 26px;
}

.mp-fact {
  display: grid;
  gap: 1px;
}

.mp-fact dt {
  font-size: 11.5px;
  opacity: 0.66;
}

.mp-fact dd {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.mp-gauge {
  position: relative;
  flex: none;
  width: 96px;
  height: 96px;
}

.mp-gauge svg {
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}

.mp-gauge circle {
  fill: none;
  stroke-width: 6;
}

.mp-gauge-track {
  stroke: color-mix(in srgb, currentColor 18%, transparent);
}

.mp-gauge-bar {
  stroke: var(--tc, currentColor);
  stroke-linecap: round;
  transition:
    stroke-dashoffset 1s var(--mp-ease),
    stroke 0.4s var(--mp-ease);
}

.mp-gauge-num {
  position: absolute;
  inset: 0;
  display: grid;
  place-content: center;
  justify-items: center;
  gap: 1px;
  font-family: var(--font-display);
}

.mp-gauge-num b {
  font-size: 26px;
  font-weight: 500;
  line-height: 1;
  letter-spacing: -0.03em;
  font-variant-numeric: tabular-nums;
}

.mp-gauge-num em {
  font-style: normal;
  font-size: 11px;
  opacity: 0.7;
}

.mp-swap-enter-active {
  transition:
    opacity 0.3s var(--mp-ease),
    transform 0.4s var(--mp-spring);
}
.mp-swap-leave-active {
  transition:
    opacity 0.14s ease,
    transform 0.14s ease;
}
.mp-swap-enter-from {
  opacity: 0;
  transform: translateY(10px);
}
.mp-swap-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}

.mp-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 16px;
}

.mp-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.mp-chip,
.mp-seg-btn {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  height: 36px;
  padding: 0 16px;
  border: 1px solid var(--outline-variant);
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 13.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background 0.22s var(--mp-ease),
    color 0.22s var(--mp-ease),
    border-color 0.22s var(--mp-ease),
    padding 0.3s var(--mp-spring);
}

.mp-chip {
  gap: 0;
  border-radius: 10px;
}

.mp-chip em {
  margin-left: 8px;
  font-style: normal;
  font-size: 12px;
  opacity: 0.62;
  font-variant-numeric: tabular-nums;
}

.mp-chip-check {
  display: grid;
  place-items: center;
  width: 0;
  opacity: 0;
  overflow: hidden;
  transition:
    width 0.3s var(--mp-spring),
    opacity 0.2s ease,
    margin 0.3s var(--mp-spring);
}

.mp-chip.is-on .mp-chip-check,
.mp-seg-btn.is-on .mp-chip-check {
  width: 15px;
  margin-right: 8px;
  opacity: 1;
}

.mp-chip:hover:not(:disabled),
.mp-seg-btn:hover:not(.is-on) {
  background: color-mix(in srgb, var(--foreground) 7%, transparent);
  color: var(--foreground);
}

.mp-chip.is-on,
.mp-seg-btn.is-on {
  border-color: transparent;
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.mp-chip:disabled {
  opacity: 0.4;
  cursor: default;
}

.mp-seg {
  display: inline-flex;
}

.mp-seg-btn:first-child {
  border-radius: 999px 0 0 999px;
}

.mp-seg-btn:last-child {
  margin-left: -1px;
  border-radius: 0 999px 999px 0;
}

.mp-groups {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.mp--compact .mp-groups {
  gap: 10px;
}

.mp-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.mp-ghead {
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  padding: 6px 10px 6px 6px;
  border: 0;
  border-radius: 18px;
  background: transparent;
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
  transition: background 0.2s var(--mp-ease);
}

.mp-ghead:hover {
  background: color-mix(in srgb, var(--foreground) 6%, transparent);
}

.mp-gbadge {
  flex: none;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 12px;
  overflow: hidden;
}

.mp-gbadge--flag {
  background: var(--surface-container-high);
  clip-path: var(--sh-squircle);
  border-radius: 0;
}

.mp-gbadge img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.mp-gname {
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 500;
  letter-spacing: -0.01em;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mp-gcount {
  flex: none;
  padding: 2px 10px;
  border-radius: 999px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
  font-size: 12px;
  font-weight: 500;
}

.mp-gbest {
  margin-left: auto;
  flex: none;
  display: inline-flex;
  align-items: baseline;
  gap: 4px;
  font-size: 12.5px;
  color: var(--muted-foreground);
}

.mp-gbest b {
  color: var(--tc, inherit);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.mp-gbest em {
  font-style: normal;
  font-size: 11px;
  margin-left: -2px;
  color: var(--tc, inherit);
}

.mp-gchev {
  flex: none;
  color: var(--muted-foreground);
  transition: transform 0.45s var(--mp-spring);
}

.mp-gbest + .mp-gchev {
  margin-left: 2px;
}

.mp-gname + .mp-gcount + .mp-gchev {
  margin-left: auto;
}

.mp-group--shut .mp-gchev {
  transform: rotate(-90deg);
}

.mp-gbody {
  display: grid;
  grid-template-rows: 1fr;
  transition: grid-template-rows 0.45s var(--mp-ease);
}

.mp-group--shut .mp-gbody {
  grid-template-rows: 0fr;
}

.mp-gclip {
  min-height: 0;
  overflow: hidden;
}

.mp-list {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 1px 0;
}

.mp-item {
  position: relative;
}

.mp-flip-move {
  transition: transform 0.55s var(--mp-ease);
}

html.motion-simple .mp-flip-move {
  transition: none;
}

.mp-row {
  --rt: 6px;
  --rb: 6px;
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  gap: 14px;
  width: 100%;
  min-height: 68px;
  padding: 9px 14px 9px 12px;
  border: 0;
  border-radius: var(--rt) var(--rt) var(--rb) var(--rb);
  background: var(--surface-container);
  color: var(--foreground);
  font-family: var(--font-sans);
  text-align: left;
  cursor: pointer;
  transition:
    background 0.3s var(--mp-ease),
    color 0.3s var(--mp-ease),
    border-radius 0.5s var(--mp-spring);
}

.mp-row.is-first { --rt: 24px; }
.mp-row.is-last { --rb: 24px; }
.mp-row.is-solo { --rt: 24px; --rb: 24px; }
.mp-row.is-on { --rt: 24px; --rb: 24px; }
.mp-row:active:not(:disabled) { --rt: 12px; --rb: 12px; }

.mp-row::before {
  content: '';
  position: absolute;
  inset: 0;
  background: currentColor;
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.18s ease;
}

.mp-row:hover:not(:disabled)::before { opacity: 0.08; }
.mp-row:focus-visible::before { opacity: 0.12; }
.mp-row:active:not(:disabled)::before { opacity: 0.14; }

html.theme-material .mp .mp-row:focus-visible {
  outline: 3px solid color-mix(in srgb, var(--primary) 70%, transparent) !important;
  outline-offset: -3px !important;
}

.mp-row--selected {
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.mp-row--connected {
  background: var(--primary-container);
  color: var(--on-primary-container);
}

.mp-row--blocked .mp-name-text {
  text-decoration: line-through;
  text-decoration-color: color-mix(in srgb, currentColor 45%, transparent);
}

.mp-row--blocked .mp-avw,
.mp-row--blocked .mp-sig {
  opacity: 0.5;
}

.mp-row--expired {
  opacity: 0.4;
  filter: grayscale(0.8);
  cursor: default;
}

.mp-row--arrive {
  animation: mp-pop 0.6s var(--mp-spring);
}

.mp--busy .mp-row:not(.mp-row--hopping):not(.mp-row--expired) {
  opacity: 0.62;
  cursor: progress;
}

@keyframes mp-pop {
  0% { transform: scale(0.965); }
  50% { transform: scale(1.012); }
  100% { transform: none; }
}

.mp-avw {
  position: relative;
  flex: none;
  width: 46px;
  height: 46px;
}

.mp-av {
  display: grid;
  place-items: center;
  width: 100%;
  height: 100%;
  background: var(--surface-container-highest);
  color: var(--muted-foreground);
  clip-path: var(--sh-circle);
  transition:
    clip-path 0.55s var(--mp-spring),
    transform 0.55s var(--mp-spring);
}

.mp-av img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.mp-item:hover .mp-av { clip-path: var(--sh-pick); transform: rotate(8deg); }
.mp-row.is-on .mp-av { clip-path: var(--sh-cookie); transform: none; }

.mp--bloom .mp-item.is-early .mp-av {
  animation: mp-bloom 0.8s var(--mp-spring) backwards;
  animation-delay: calc(var(--i, 0) * 30ms);
}

@keyframes mp-bloom {
  from {
    clip-path: var(--sh-flower);
    transform: scale(0.55) rotate(-40deg);
    opacity: 0;
  }
}

.mp-av--hero {
  flex: none;
  width: 64px;
  height: 64px;
  background: color-mix(in srgb, currentColor 14%, transparent);
  clip-path: var(--sh-cookie);
  color: inherit;
}

.mp-pip {
  position: absolute;
  right: -1px;
  bottom: -1px;
  width: 13px;
  height: 13px;
  border-radius: 50%;
  background: #8bd5a2;
  box-shadow: 0 0 0 3px var(--primary-container);
}

.mp-pip::after {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: 50%;
  background: #8bd5a2;
  animation: mp-pip 2.2s ease-out infinite;
}

@keyframes mp-pip {
  0% { transform: scale(1); opacity: 0.6; }
  100% { transform: scale(2.6); opacity: 0; }
}

.mp-txt {
  flex: 1;
  min-width: 0;
  display: grid;
  gap: 3px;
}

.mp-name {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  font-family: var(--font-display);
  font-size: 15.5px;
  font-weight: 500;
  letter-spacing: -0.01em;
}

.mp-name-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mp-meta {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  font-size: 12px;
  opacity: 0.68;
  font-variant-numeric: tabular-nums;
}

.mp-meta > span:last-child {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mp-proto {
  flex: none;
  padding: 0 6px;
  border-radius: 5px;
  background: color-mix(in srgb, currentColor 14%, transparent);
  font-size: 10.5px;
  font-weight: 600;
  line-height: 17px;
}

.mp-tag {
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 20px;
  padding: 0 8px;
  border-radius: 7px;
  font-family: var(--font-sans);
  font-size: 10.5px;
  font-weight: 600;
  letter-spacing: 0.02em;
  background: color-mix(in srgb, currentColor 16%, transparent);
  color: inherit;
}

.mp-tag--udp {
  background: rgba(139, 213, 162, 0.2);
  color: #8bd5a2;
}

.mp-tag--udp2 {
  background: rgba(144, 202, 249, 0.18);
  color: #9ccaf5;
}

.mp-favmark {
  flex: none;
  color: #ffd47a;
}

.mp-favmark :deep(path),
.mp-act--fav.is-on :deep(path) {
  fill: currentColor;
}

.mp-tag--net {
  background: color-mix(in srgb, currentColor 16%, transparent);
  color: inherit;
}

.mp-tag--entry {
  background: color-mix(in srgb, var(--primary) 26%, transparent);
  color: var(--primary);
}

.mp-tag--blocked {
  background: var(--error-container);
  color: var(--on-error-container);
}

.mp-gap {
  flex: none;
  width: var(--acts, 64px);
}

.mp-sig {
  flex: none;
  display: grid;
  justify-items: end;
  align-content: center;
  gap: 5px;
  min-width: 58px;
}

.mp-bars {
  display: flex;
  align-items: flex-end;
  gap: 2px;
  height: 15px;
}

.mp-bars i {
  width: 3.5px;
  height: calc(4px + var(--k) * 2.2px);
  border-radius: 2px;
  background: color-mix(in srgb, currentColor 20%, transparent);
  transition: background 0.3s var(--mp-ease);
  transition-delay: calc(var(--k) * 35ms);
}

.mp-bars i.on {
  background: var(--tc, currentColor);
}

.mp-ms {
  display: inline-flex;
  align-items: baseline;
  gap: 1px;
  font-size: 13px;
  font-variant-numeric: tabular-nums;
}

.mp-ms b {
  font-weight: 600;
}

.mp-ms em {
  font-style: normal;
  font-size: 10.5px;
  opacity: 0.62;
}

.mp-dots {
  display: inline-flex;
  gap: 3px;
}

.mp-dots i {
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: currentColor;
  opacity: 0.3;
  animation: mp-dot 1s ease-in-out infinite;
}

.mp-dots i:nth-child(2) { animation-delay: 0.15s; }
.mp-dots i:nth-child(3) { animation-delay: 0.3s; }

@keyframes mp-dot {
  50% { opacity: 1; transform: translateY(-2px); }
}

.mp-spin {
  animation: mp-rot 0.8s linear infinite;
}

@keyframes mp-rot {
  to { transform: rotate(360deg); }
}

.mp-acts {
  position: absolute;
  top: 50%;
  right: calc(14px + 58px + 10px);
  display: flex;
  align-items: center;
  gap: 2px;
  transform: translateY(-50%);
  opacity: 0;
  transition: opacity 0.18s ease;
}

.mp-item:hover .mp-acts,
.mp-item:focus-within .mp-acts {
  opacity: 1;
}

.mp-act {
  position: relative;
  overflow: hidden;
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: color-mix(in srgb, currentColor 70%, transparent);
  cursor: pointer;
  transition:
    background 0.18s ease,
    color 0.18s ease,
    transform 0.4s var(--mp-spring);
}

.mp-item .mp-act {
  color: var(--muted-foreground);
}

.mp-row.is-on ~ .mp-acts .mp-act {
  color: inherit;
}

.mp-act:hover {
  background: color-mix(in srgb, var(--foreground) 12%, transparent);
  color: var(--foreground);
}

.mp-act:active {
  transform: scale(0.88);
}

.mp-act--fav.is-on {
  color: #ffd47a;
}

.mp-row.is-on ~ .mp-acts .mp-act--fav.is-on {
  color: #ffd47a;
}

.mp-act.is-on:not(.mp-act--fav) {
  color: var(--primary);
}

.mp-act.is-done {
  color: #8bd5a2;
}

@media (hover: none) {
  .mp-acts {
    opacity: 1;
  }
}

.mp-empty {
  display: grid;
  justify-items: center;
  gap: 12px;
  padding: 38px 20px;
  border-radius: 28px;
  background: var(--surface-container-low);
  color: var(--muted-foreground);
  font-size: 14px;
  text-align: center;
}

.mp-empty-mark {
  display: grid;
  place-items: center;
  width: 62px;
  height: 62px;
  background: var(--surface-container-high);
  color: var(--primary);
  clip-path: var(--sh-clover);
}

.mp-empty-btn {
  position: relative;
  overflow: hidden;
  height: 40px;
  padding: 0 22px;
  border: 0;
  border-radius: 999px;
  background: var(--primary);
  color: var(--primary-foreground);
  font-family: var(--font-sans);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
}

@container (max-width: 560px) {
  .mp-hero {
    grid-template-columns: minmax(0, 1fr);
    padding: 20px 20px 22px;
  }

  .mp-gauge {
    position: absolute;
    top: 18px;
    right: 18px;
    width: 72px;
    height: 72px;
  }

  .mp-gauge-num b {
    font-size: 20px;
  }

  .mp-hero-name {
    font-size: 22px;
    padding-right: 76px;
  }

  .mp-facts {
    grid-template-columns: repeat(2, minmax(0, auto));
  }
}

@container (max-width: 440px) {
  .mp-meta .mp-proto {
    display: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .mp *,
  .mp *::before,
  .mp *::after {
    animation: none !important;
    transition-duration: 0.01ms !important;
  }
}

html.motion-simple .mp *,
html.motion-simple .mp *::before,
html.motion-simple .mp *::after {
  animation: none !important;
}
</style>

<style>.mp-wave {
  position: absolute;
  border-radius: 50%;
  background: currentColor;
  opacity: 0;
  pointer-events: none;
  transform: scale(0);
  animation: mp-wave 0.62s cubic-bezier(0.2, 0, 0, 1) forwards;
}

@keyframes mp-wave {
  0% { transform: scale(0); opacity: 0.2; }
  60% { opacity: 0.13; }
  100% { transform: scale(1); opacity: 0; }
}
</style>
