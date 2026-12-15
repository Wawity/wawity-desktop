<template>
  <div
    class="dv"
    :class="{ 'dv--compact': compact, 'dv--live': connected, 'dv--boot': boot }"
    data-sensitive
    data-no-press
  >
    <DevBillboard v-if="!compact" />

    <div v-if="!compact" class="dv-bar" role="toolbar" :aria-label="t('servers.pkFilters')">
      <div class="dv-pills">
        <button
          type="button"
          class="dv-pill"
          :class="{ 'is-on': filters.size === 0 }"
          :aria-pressed="filters.size === 0"
          @click="p.clearFilters()"
        >
          <span v-text="t('servers.pkAll')" /><em v-text="counts.all" />
        </button>
        <button
          v-for="c in chipDefs"
          :key="c.key"
          type="button"
          class="dv-pill"
          :class="{ 'is-on': filters.has(c.key) }"
          :aria-pressed="filters.has(c.key)"
          :disabled="counts[c.key] === 0 && !filters.has(c.key)"
          @click="p.toggleFilter(c.key)"
        >
          <span v-text="c.label" /><em v-text="counts[c.key]" />
        </button>
      </div>

      <div class="dv-seg" role="group" :aria-label="t('servers.pkSort')">
        <span class="dv-seg-cap" v-text="t('servers.pkSort')" />
        <button
          type="button"
          class="dv-seg-btn"
          :class="{ 'is-on': sort === 'ping' }"
          :aria-pressed="sort === 'ping'"
          @click="p.setSort('ping')"
          v-text="t('servers.pkSortPing')"
        />
        <button
          type="button"
          class="dv-seg-btn"
          :class="{ 'is-on': sort === 'name' }"
          :aria-pressed="sort === 'name'"
          @click="p.setSort('name')"
          v-text="t('servers.pkSortName')"
        />
      </div>
    </div>

    <div class="dv-table">
      <div v-if="buckets.length" class="dv-th" aria-hidden="true">
        <span class="dv-th-node" v-text="t('servers.pkNode')" />
        <span class="dv-th-lat" v-text="t('servers.pkLatency')" />
        <span class="dv-th-st" v-text="t('servers.pkStatus')" />
      </div>

      <section v-for="g in buckets" :key="g.code" class="dv-group" :class="{ 'dv-group--shut': isShut(g.code) }">
        <button
          type="button"
          class="dv-gh"
          :aria-expanded="!isShut(g.code)"
          :title="isShut(g.code) ? t('servers.pkOpen') : t('servers.pkShut')"
          @click="toggleGroup(g.code)"
        >
          <PxChevronRight :size="14" class="dv-gch" />
          <span v-if="p.bySub.value" class="dv-gbadge" :style="{ color: p.subTone(g.code), background: p.subTint(g.code, 0.18) }">
            <component :is="p.subGlyph(g.code)" :size="12" aria-hidden="true" />
          </span>
          <PixelFlag v-else :code="g.code" :w="12" :h="8" :scale="2" />
          <span class="dv-gname" v-text="g.name" />
          <span class="dv-gcount" v-text="g.servers.length" />
          <span class="dv-gfill"></span>
          <span v-if="g.best !== null" class="dv-gbest" :class="p.tierOf(g.best)">
            <span v-text="t('servers.pkBest')" /> <b v-text="g.best" /><u>ms</u>
          </span>
        </button>

        <div class="dv-gbody">
          <div class="dv-gclip">
            <TransitionGroup tag="ul" name="dv-flip" class="dv-rows">
              <li
                v-for="s in g.servers"
                :key="s.id"
                class="dv-item"
                :class="itemClass(s)"
                :style="{ '--i': Math.min(index.get(s.id) ?? 0, 16) }"
              >
                <button
                  type="button"
                  class="dv-row"
                  :disabled="p.stateOf(s) === 'expired'"
                  :aria-current="isOn(s) ? 'true' : undefined"
                  :title="isOn(s) ? t('servers.pkNowOn') : connected ? t('servers.pkSwitchTo') : t('servers.pkSelectThis')"
                  @click="p.hop(s.id)"
                >
                  <span class="dv-fl">
                    <PixelFlag :code="s.countryCode" :w="16" :h="11" :scale="2" />
                  </span>

                  <span class="dv-tx">
                    <span class="dv-nm">
                      <span class="dv-name" v-text="s.name" />
                      <i v-if="p.stateOf(s) === 'connected'" class="dv-caret" aria-hidden="true"></i>
                      <PxStarFill v-if="p.isFav(s.id)" :size="12" class="dv-favmark" />
                      <span v-if="isUdp(s)" class="dv-tag dv-tag--udp" :title="udpTip(s)" v-text="udpLabel(s)" />
                      <span v-if="p.isEntry(s.id)" class="dv-tag dv-tag--entry" :title="t('servers.entryTitle')">
                        <PxShuffle :size="11" />
                      </span>
                    </span>
                    <span class="dv-mt">
                      <span v-text="s.protocol" />
                      <span class="dv-sep" aria-hidden="true">/</span>
                      <span class="dv-mt-host" v-text="s.server" />
                    </span>
                  </span>

                  <span
                    class="dv-lat"
                    :class="[p.tierOf(s.latencyMs), { 'is-wait': vpn.latencyLoading && (s.latencyMs === null || s.latencyMs === undefined) }]"
                  >
                    <span class="dv-meter" aria-hidden="true">
                      <i :style="{ '--w': meterPx(p.fillOf(s.latencyMs), 100, 19) }"></i>
                    </span>
                    <span class="dv-ms">
                      <PxLoader v-if="hoppingId === s.id" :size="14" class="dv-spin" />
                      <template v-else-if="s.latencyMs !== null && s.latencyMs !== undefined">
                        <b v-text="s.latencyMs" /><u>ms</u>
                      </template>
                      <span v-else-if="vpn.latencyLoading" class="dv-wait" aria-hidden="true"><i></i><i></i><i></i></span>
                      <template v-else>—</template>
                    </span>
                  </span>

                  <span class="dv-st" :class="`dv-st--${status(s).key}`">
                    <i class="dv-dot" aria-hidden="true"></i>
                    <span class="dv-st-text" v-text="hoppingId === s.id ? t('servers.pkSwitching') : status(s).label" />
                  </span>

                  <span class="dv-gap" aria-hidden="true"></span>
                </button>

                <div class="dv-acts">
                  <button
                    type="button"
                    class="dv-act dv-act--fav"
                    :class="{ 'is-on': p.isFav(s.id) }"
                    :title="t('servers.favTitle')"
                    :aria-pressed="p.isFav(s.id)"
                    @click.stop="p.toggleFav(s.id)"
                  >
                    <component :is="p.isFav(s.id) ? PxStarFill : PxStar" :size="16" />
                  </button>
                  <button
                    v-if="multihop"
                    type="button"
                    class="dv-act"
                    :class="{ 'is-on': p.isEntry(s.id) }"
                    :title="t('servers.entryTitle')"
                    :aria-pressed="p.isEntry(s.id)"
                    @click.stop="p.setEntry(s.id)"
                  >
                    <PxShuffle :size="16" />
                  </button>
                  <button
                    type="button"
                    class="dv-act"
                    :class="{ 'is-done': copiedId === s.id }"
                    :title="t('connection.copyIpTitle')"
                    @click.stop="p.copyIp(s)"
                  >
                    <component :is="copiedId === s.id ? PxCheck : PxCopy" :size="16" />
                  </button>
                </div>
              </li>
            </TransitionGroup>
          </div>
        </div>
      </section>

      <div v-if="!buckets.length" class="dv-empty">
        <PxServer :size="26" class="dv-empty-mark" />
        <p v-text="query.trim() ? t('servers.noServersMatch', { query }) : t('servers.pkNoMatch')" />
        <button v-if="filters.size" type="button" class="dv-empty-btn" @click="p.clearFilters()" v-text="t('servers.pkReset')" />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { t } from '../../i18n';
import {
  PxCheck,
  PxChevronRight,
  PxCopy,
  PxLoader,
  PxServer,
  PxShuffle,
  PxStar,
  PxStarFill,
} from '../../lib/pixelIcons';
import { syncDitherRest } from '../../appearance/dither';
import type { ServerEntry } from '../../lib/geo';
import PixelFlag from '../PixelFlag.vue';
import DevBillboard from './DevBillboard.vue';
import { isUdp, udpLabel, udpTip, useServerPicker, type PickFilter } from './useServerPicker';

const props = withDefaults(defineProps<{ query?: string; compact?: boolean }>(), {
  query: '',
  compact: false,
});

const p = useServerPicker(() => props.query);
const { vpn, filters, sort, buckets, counts, connected, multihop, hoppingId, arriveId, copiedId } = p;

const boot = ref(true);
let bootTimer = 0;
onMounted(() => {
  bootTimer = window.setTimeout(() => (boot.value = false), 1400);
});
onBeforeUnmount(() => window.clearTimeout(bootTimer));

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

function itemClass(s: ServerEntry) {
  const st = p.stateOf(s);
  return {
    'dv-item--on': st === 'connected' || st === 'selected',
    'dv-item--live': st === 'connected',
    'dv-item--blocked': st === 'blocked',
    'dv-item--expired': st === 'expired',
    'dv-item--arrive': arriveId.value === s.id,
  };
}

function status(s: ServerEntry): { key: string; label: string } {
  const st = p.stateOf(s);
  if (st === 'connected') return { key: 'live', label: t('servers.pkConnected') };
  if (st === 'selected') return { key: 'pick', label: t('servers.pkSelected') };
  if (st === 'blocked') return { key: 'bad', label: t('servers.pkBlocked') };
  if (st === 'expired') return { key: 'off', label: t('servers.pkExpired') };
  if (s.latencyMs !== null && s.latencyMs !== undefined) return { key: 'ok', label: t('servers.pkReachable') };
  return { key: 'none', label: t('servers.pkUntested') };
}

function meterPx(value: number, max: number, cells: number): string {
  const lit = Math.round((Math.max(0, Math.min(max, value)) / max) * cells);
  return `${lit * 5}px`;
}

watch(
  () => [vpn.selectedServerId, connected.value, buckets.value.length, boot.value],
  () => nextTick(syncDitherRest),
  { flush: 'post' },
);
onMounted(() => nextTick(syncDitherRest));
</script>

<style scoped>.dv {
  --dv-step: steps(3, end);
  display: flex;
  flex-direction: column;
  gap: 14px;
  container-type: inline-size;
  font-family: var(--font-sans);
  color: var(--foreground);
}

.dv--compact {
  gap: 0;
  max-height: min(58vh, 480px);
  overflow-y: auto;
}

.tier-good { --tc: var(--success); }
.tier-ok { --tc: #e3c872; }
.tier-slow { --tc: #ec9b62; }
.tier-bad { --tc: #ff7c88; }

.dv-meter {
  position: relative;
  flex: none;
  width: 95px;
  height: 8px;
  background: repeating-linear-gradient(90deg, #ffffff17 0 3px, transparent 3px 5px);
}

.dv-meter > i {
  position: absolute;
  inset: 0 auto 0 0;
  width: var(--w, 0px);
  background: repeating-linear-gradient(90deg, var(--tc, var(--primary)) 0 3px, transparent 3px 5px);
  transition: width 0.28s steps(7, end);
}

.dv-lat.is-wait .dv-meter > i {
  width: 20px;
  background: repeating-linear-gradient(90deg, var(--primary) 0 3px, transparent 3px 5px);
  animation: dv-scan 0.9s steps(15, end) infinite;
}

@keyframes dv-scan {
  from { transform: translateX(0); }
  to { transform: translateX(75px); }
}

.dv-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px 14px;
  padding: 10px 14px;
  border: 1px solid var(--border-subtle);
  border-radius: var(--r-md);
  background: var(--surface);
}

.dv-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.dv-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 32px;
  padding: 0 12px;
  border: 0;
  border-radius: 9999px;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 13px;
  cursor: pointer;
  transition:
    color 0.12s var(--dv-step),
    background-color 0.12s var(--dv-step);
}

.dv-pill em {
  font-style: normal;
  font-size: 12px;
  color: var(--tertiary-foreground, #808084);
  font-variant-numeric: tabular-nums;
}

.dv-pill:hover:not(:disabled):not(.is-on) {
  background: var(--hover-tint);
  color: var(--foreground);
}

.dv-pill.is-on {
  background: var(--surface-muted);
  color: var(--foreground);
}

.dv-pill:disabled {
  opacity: 0.4;
  cursor: default;
}

.dv-seg {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 3px;
  border: 1px solid var(--border);
  border-radius: var(--r-sm);
  background: var(--surface-recessed);
  box-shadow: inset 0 1px 0 #ffffff06;
}

.dv-seg-cap {
  padding: 0 8px 0 7px;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--tertiary-foreground, #808084);
}

.dv-seg-btn {
  display: inline-flex;
  align-items: center;
  height: 26px;
  padding: 0 10px;
  border: 0;
  border-radius: 0.25rem;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 12.5px;
  cursor: pointer;
  transition:
    color 0.12s var(--dv-step),
    background-color 0.12s var(--dv-step);
}

.dv-seg-btn:hover:not(.is-on) {
  background: var(--hover-tint);
  color: var(--foreground);
}

.dv-seg-btn.is-on {
  background: var(--surface-muted);
  color: var(--foreground);
  box-shadow: inset 0 1px 0 #ffffff0a;
}

.dv-seg-btn.is-on::before {
  content: '';
  width: 5px;
  height: 5px;
  margin-right: 7px;
  border-radius: 1px;
  background: var(--primary);
  box-shadow: 0 0 6px #caaaeb99;
}

.dv-table {
  --c-fl: 34px;
  --c-bar: 95px;
  --c-ms: 54px;
  --c-st: 112px;
  --c-act: 92px;
  --c-gap: 12px;
  overflow: hidden;
  border: 1px solid var(--border-subtle);
  border-radius: var(--r-md);
  background: var(--surface);
}

.dv--compact .dv-table {
  border-radius: var(--r-sm);
}

.dv-th {
  display: grid;
  grid-template-columns: var(--c-fl) minmax(0, 1fr) calc(var(--c-bar) + var(--c-ms) + 10px) var(--c-st) var(--c-act);
  column-gap: var(--c-gap);
  align-items: center;
  height: 34px;
  padding: 0 14px 0 16px;
  border-bottom: 1px solid var(--border-subtle);
  font-size: 12px;
  color: var(--tertiary-foreground, #808084);
}

.dv-th-node {
  grid-column: 1 / 3;
}

.dv-th-lat {
  text-align: right;
}

.dv-th-st {
  grid-column: 4;
}

.dv-group + .dv-group {
  border-top: 1px solid var(--border-subtle);
}

.dv-gh {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 36px;
  padding: 0 14px 0 12px;
  border: 0;
  background: #ffffff05;
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
  transition: background-color 0.12s var(--dv-step);
}

.dv-gh:hover {
  background: var(--selected-tint);
}

.dv-gch {
  flex: none;
  color: var(--muted-foreground);
  transform: rotate(90deg);
  transition: transform 0.18s steps(3, end);
}

.dv-group--shut .dv-gch {
  transform: none;
}

.dv-gbadge {
  display: grid;
  place-items: center;
  flex: none;
  width: 24px;
  height: 16px;
  border-radius: 2px;
}

.dv-gname {
  font-size: 13px;
  font-weight: 600;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.dv-gcount {
  flex: none;
  min-width: 18px;
  padding: 0 5px;
  border: 1px solid var(--border);
  border-radius: 2px;
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 16px;
  text-align: center;
  color: var(--muted-foreground);
}

.dv-gfill {
  flex: 1;
}

.dv-gbest {
  flex: none;
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--muted-foreground);
}

.dv-gbest b {
  color: var(--tc, var(--foreground));
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.dv-gbest u {
  margin-left: 1px;
  text-decoration: none;
  font-size: 10px;
}

.dv-gbody {
  display: grid;
  grid-template-rows: 1fr;
  transition: grid-template-rows 0.2s steps(5, end);
}

.dv-group--shut .dv-gbody {
  grid-template-rows: 0fr;
}

.dv-gclip {
  min-height: 0;
  overflow: hidden;
}

.dv-rows {
  list-style: none;
}

.dv-flip-move {
  transition: transform 0.26s steps(6, end);
}

html.motion-simple .dv-flip-move {
  transition: none;
}

.dv-item {
  position: relative;
  border-top: 1px solid var(--border-subtle);
  transition: background-color 0.12s var(--dv-step);
}

.dv-item:hover {
  background: var(--hover-tint);
}

.dv-item--on,
.dv-item--on:hover {
  background: var(--selected-tint);
  box-shadow: inset 2px 0 0 var(--primary);
}

.dv-item--arrive {
  animation: dv-arrive 1.2s steps(3, end);
}

@keyframes dv-arrive {
  0% { background-color: #caaaeb38; }
  60% { background-color: #caaaeb14; }
  100% { background-color: transparent; }
}

.dv-item--expired {
  opacity: 0.4;
  background: repeating-linear-gradient(135deg, transparent 0 5px, #ffffff08 5px 6px);
}

.dv-row {
  display: grid;
  grid-template-columns: var(--c-fl) minmax(0, 1fr) calc(var(--c-bar) + var(--c-ms) + 10px) var(--c-st) var(--c-act);
  column-gap: var(--c-gap);
  align-items: center;
  width: 100%;
  min-height: 54px;
  padding: 0 14px 0 16px;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}

.dv-row:disabled {
  cursor: default;
}

.dv .dv-row:focus-visible,
.dv .dv-gh:focus-visible,
.dv .dv-act:focus-visible {
  outline: 2px solid var(--focus) !important;
  outline-offset: -2px !important;
}

.dv-fl {
  display: grid;
  place-items: center;
  width: var(--c-fl);
  height: 26px;
  border: 1px solid #ffffff1f;
  border-radius: 2px;
  background: var(--surface-recessed);
  box-shadow: inset 0 0 0 1px #00000066;
  overflow: hidden;
}

.dv-fl :deep(.px-flag) {
  width: 32px !important;
  height: 22px !important;
}

.dv-tx {
  display: grid;
  gap: 3px;
  min-width: 0;
}

.dv-nm {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.dv-name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 500;
  color: var(--foreground);
  transition: color 0.12s var(--dv-step);
}

.dv-item--on .dv-name {
  color: var(--primary);
}

.dv-item--blocked .dv-name {
  color: var(--muted-foreground);
  text-decoration: line-through;
  text-decoration-color: #ff5c6c99;
}

.dv-favmark {
  flex: none;
  color: #ffd47a;
}

.dv-caret {
  flex: none;
  width: 6px;
  height: 13px;
  background: var(--primary);
  animation: dv-blink 1.1s step-end infinite;
}

@keyframes dv-blink {
  0%,
  49.9% { opacity: 1; }
  50%,
  100% { opacity: 0; }
}

.dv-tag {
  flex: none;
  display: inline-flex;
  align-items: center;
  height: 18px;
  padding: 0 6px;
  border: 1px solid var(--border);
  border-radius: 2px;
  font-family: var(--font-mono);
  font-size: 10px;
  letter-spacing: 0.02em;
}

.dv-tag--udp {
  border-color: #7fd6a24d;
  background: #7fd6a214;
  color: #9be3b8;
}

.dv-tag--entry {
  border-color: #caaaeb59;
  background: #caaaeb1f;
  color: var(--primary);
}

.dv-mt {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--muted-foreground);
}

.dv-mt-host {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dv-lat {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 10px;
}

.dv-ms {
  flex: none;
  min-width: var(--c-ms);
  text-align: right;
  font-family: var(--font-mono);
  font-size: 12.5px;
  color: var(--muted-foreground);
  font-variant-numeric: tabular-nums;
}

.dv-ms b {
  font-weight: 500;
  color: var(--tc, var(--foreground));
}

.dv-ms u {
  margin-left: 2px;
  text-decoration: none;
  font-size: 10px;
  color: var(--muted-foreground);
}

.dv-wait {
  display: inline-flex;
  gap: 3px;
}

.dv-wait i {
  width: 4px;
  height: 4px;
  background: var(--muted-foreground);
  animation: dv-wait 0.9s step-end infinite;
}

.dv-wait i:nth-child(2) { animation-delay: 0.3s; }
.dv-wait i:nth-child(3) { animation-delay: 0.6s; }

@keyframes dv-wait {
  0%,
  33% { opacity: 1; }
  34%,
  100% { opacity: 0.25; }
}

.dv-spin {
  color: var(--primary);
  animation: dv-spin 0.8s steps(8, end) infinite;
}

@keyframes dv-spin {
  to { transform: rotate(360deg); }
}

.dv-st {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  font-size: 12.5px;
  color: var(--secondary-foreground, #d6d6d9);
}

.dv-st-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dv-dot {
  flex: none;
  width: 6px;
  height: 6px;
  background: #5c5c63;
}

.dv-st--live .dv-dot {
  background: var(--success);
  box-shadow: 0 0 6px #7fd6a2aa;
  animation: dv-blink-soft 1.4s step-end infinite;
}

.dv-st--pick .dv-dot {
  background: var(--primary);
  box-shadow: 0 0 6px #caaaeb88;
}

.dv-st--ok .dv-dot {
  background: #7fd6a2;
  opacity: 0.55;
}

.dv-st--none .dv-dot {
  background: transparent;
  box-shadow: inset 0 0 0 1px #6a6a72;
}

.dv-st--bad .dv-dot {
  background: var(--destructive);
}

.dv-st--none,
.dv-st--off {
  color: var(--muted-foreground);
}

.dv-st--live {
  color: var(--success);
}

.dv-st--pick {
  color: var(--primary);
}

.dv-gap {
  display: block;
}

.dv-acts {
  position: absolute;
  top: 50%;
  right: 12px;
  display: flex;
  align-items: center;
  gap: 2px;
  transform: translateY(-50%);
  opacity: 0;
  transition: opacity 0.12s var(--dv-step);
}

.dv-item:hover .dv-acts,
.dv-item:focus-within .dv-acts {
  opacity: 1;
}

.dv-act {
  display: grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border: 1px solid transparent;
  border-radius: 2px;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    color 0.12s var(--dv-step),
    background-color 0.12s var(--dv-step),
    border-color 0.12s var(--dv-step);
}

.dv-act:hover {
  border-color: var(--border);
  background: var(--surface-muted);
  color: var(--foreground);
}

.dv-act:active {
  transform: translateY(1px);
}

.dv-act--fav.is-on {
  color: #ffd47a;
}

.dv-act.is-on:not(.dv-act--fav) {
  border-color: #caaaeb59;
  color: var(--primary);
}

.dv-act.is-done {
  color: var(--success);
}

.dv-item .dv-act--fav.is-on {
  position: relative;
}

@media (hover: none) {
  .dv-acts {
    opacity: 1;
  }
}

.dv--boot .dv-item {
  animation: dv-in 0.2s steps(3, end) backwards;
  animation-delay: calc(var(--i, 0) * 22ms);
}

@keyframes dv-in {
  from {
    opacity: 0;
    transform: translateY(5px);
  }
}

.dv-empty {
  display: grid;
  justify-items: center;
  gap: 12px;
  margin: 14px;
  padding: 34px 18px;
  border: 1px dashed #3a3a40;
  border-radius: var(--r-lg);
  background:
    radial-gradient(circle, #ffffff10 0.8px, transparent 1px) 0 0 / 6px 6px,
    var(--surface-recessed);
  color: var(--muted-foreground);
  font-size: 13px;
  text-align: center;
}

.dv-empty-mark {
  color: var(--primary);
}

.dv-empty-btn {
  height: 30px;
  padding: 0 14px;
  border: 1px solid var(--primary);
  border-radius: var(--r-sm);
  background: var(--primary);
  color: var(--primary-foreground);
  font-family: var(--font-mono);
  font-size: 12px;
  cursor: pointer;
}

@container (max-width: 700px) {
  .dv-table {
    --c-bar: 0px;
    --c-st: 104px;
    --c-act: 84px;
  }

  .dv-lat .dv-meter {
    display: none;
  }

  .dv-lat {
    gap: 0;
  }

  .dv-row,
  .dv-th {
    grid-template-columns: var(--c-fl) minmax(0, 1fr) var(--c-ms) var(--c-st) var(--c-act);
  }
}

@container (max-width: 560px) {
  .dv-table {
    --c-st: 22px;
    --c-act: 78px;
  }

  .dv-st-text,
  .dv-th-st {
    display: none;
  }

  .dv-seg-cap {
    display: none;
  }
}

@media (prefers-reduced-motion: reduce) {
  .dv *,
  .dv *::before,
  .dv *::after {
    animation: none !important;
    transition-duration: 0.01ms !important;
  }
}

html.motion-simple .dv *,
html.motion-simple .dv *::before,
html.motion-simple .dv *::after {
  animation: none !important;
}
</style>
