import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { writeText } from '@tauri-apps/api/clipboard';
import { useVpnStore } from '../../stores/vpn';
import { showCopyHint } from '../../composables/useCopyHint';
import { getLanguage, t } from '../../i18n';
import {
  groupServers,
  groupServersBySubscription,
  pingTier,
  type ServerEntry,
} from '../../lib/geo';
import { iconByKey, tintSoft } from '../../lib/subicons';


export type PickFilter = 'fav' | 'udp' | 'fast';
export type PickSort = 'ping' | 'name';
export type RowState = 'connected' | 'selected' | 'blocked' | 'expired' | 'idle';

export interface Bucket {
  code: string;
  name: string;
  servers: ServerEntry[];
  best: number | null;
}

export const FAST_MS = 90;
const SORT_KEY = 'wawity_pick_sort';
const nameCollator = new Intl.Collator(undefined, { sensitivity: 'base', numeric: true });

export const isUdp = (s: ServerEntry) => !!s.udp && s.udp !== 'tcp';
export const isFast = (s: ServerEntry) =>
  s.latencyMs !== null && s.latencyMs !== undefined && s.latencyMs < FAST_MS;

export const udpLabel = (s: ServerEntry) =>
  s.udp === 'full' ? 'UDP' : `UDP/${s.transport || 'quic'}`;
export const udpTip = (s: ServerEntry) =>
  s.udp === 'full' ? t('servers.udpFull') : t('servers.udpOk');

export function flagSrc(code: string | null | undefined): string | null {
  if (!code || code.toUpperCase() === 'UN') return null;
  return `/flags/${code.toLowerCase()}.svg`;
}

async function copyText(text: string): Promise<boolean> {
  try {
    await writeText(text);
    return true;
  } catch {
  }
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

function readSort(): PickSort {
  try {
    return localStorage.getItem(SORT_KEY) === 'name' ? 'name' : 'ping';
  } catch {
    return 'ping';
  }
}

type VpnStore = ReturnType<typeof useVpnStore>;

export function portOf(s: ServerEntry): string {
  const m = /@(?:\[[^\]]+\]|[^:/?#]+):(\d{1,5})/.exec(s.url || '');
  return m ? m[1] : '';
}

export function agoLabel(ts: number | null | undefined): string {
  if (!ts) return '—';
  const sec = Math.max(0, Math.round((Date.now() - ts) / 1000));
  if (sec < 45) return t('servers.agoNow');
  const min = Math.round(sec / 60);
  if (min < 60) return t('servers.agoMin', { n: min });
  const hrs = Math.round(min / 60);
  if (hrs < 48) return t('servers.agoHour', { n: hrs });
  return t('servers.agoDay', { n: Math.round(hrs / 24) });
}

export function statsOf(vpn: VpnStore, s: ServerEntry) {
  const st = vpn.serverStats[s.id];
  const attempts = st?.attempts ?? 0;
  const drops = st?.drops ?? 0;
  return {
    rtt: s.latencyMs ?? null,
    jitter: st && st.jitterMs > 0 ? Math.round(st.jitterMs) : null,
    attempts,
    drops,
    reliability: attempts > 0 ? Math.round(((attempts - drops) / attempts) * 100) : null,
    lastOkAt: st?.lastOkAt || null,
    score: s.latencyMs === null || s.latencyMs === undefined ? null : Math.round(vpn.scoreServer(s)),
  };
}

export function useServerPicker(getQuery: () => string) {
  const vpn = useVpnStore();

  const filters = ref<Set<PickFilter>>(new Set());
  const sort = ref<PickSort>(readSort());
  const switching = ref(false);
  const hoppingId = ref<string | null>(null);
  const copiedId = ref<string | null>(null);
  const arriveId = ref<string | null>(null);

  let copyTimer = 0;
  let arriveTimer = 0;

  watch(sort, (value) => {
    try {
      localStorage.setItem(SORT_KEY, value);
    } catch {
    }
  });

  watch(
    () => vpn.selectedServerId,
    (id, prev) => {
      if (!id || id === prev) return;
      arriveId.value = id;
      window.clearTimeout(arriveTimer);
      arriveTimer = window.setTimeout(() => {
        arriveId.value = null;
      }, 1300);
    },
  );

  onBeforeUnmount(() => {
    window.clearTimeout(copyTimer);
    window.clearTimeout(arriveTimer);
  });

  const bySub = computed(() => vpn.settings.server_group === 'subscription');
  const multihop = computed(() => vpn.settings.multihop_enabled);
  const busy = computed(() => switching.value || (vpn.loading && !vpn.tunnelBlocked));
  const selected = computed(() => vpn.selectedServer);
  const connected = computed(() => vpn.status.connected);
  const hasQuery = computed(() => getQuery().trim().length > 0);

  const rawBuckets = computed<Bucket[]>(() =>
    bySub.value
      ? groupServersBySubscription(vpn.subscriptions, getQuery(), vpn.hiddenSubIds)
      : groupServers(vpn.subscriptions, getQuery(), vpn.settings.language, vpn.hiddenSubIds),
  );

  const universe = computed(() => rawBuckets.value.flatMap((b) => b.servers));

  const counts = computed(() => ({
    all: universe.value.length,
    fav: universe.value.filter((s) => vpn.isFavorite(s.id)).length,
    udp: universe.value.filter(isUdp).length,
    fast: universe.value.filter(isFast).length,
  }));

  function passes(s: ServerEntry, active: Set<PickFilter>): boolean {
    if (active.has('fav') && !vpn.isFavorite(s.id)) return false;
    if (active.has('udp') && !isUdp(s)) return false;
    if (active.has('fast') && !isFast(s)) return false;
    return true;
  }

  const bestOf = (list: ServerEntry[]): number | null => {
    let best: number | null = null;
    for (const s of list) {
      const ms = s.latencyMs;
      if (ms === null || ms === undefined) continue;
      if (best === null || ms < best) best = ms;
    }
    return best;
  };

  const buckets = computed<Bucket[]>(() => {
    const active = filters.value;
    const byPing = sort.value === 'ping';
    const out: Bucket[] = [];
    for (const b of rawBuckets.value) {
      const list = b.servers.filter((s) => passes(s, active));
      if (!list.length) continue;
      list.sort((a, c) =>
        byPing
          ? (a.latencyMs ?? 99999) - (c.latencyMs ?? 99999) || nameCollator.compare(a.name, c.name)
          : nameCollator.compare(a.name, c.name),
      );
      out.push({ code: b.code, name: b.name, servers: list, best: bestOf(list) });
    }
    out.sort((a, c) =>
      byPing
        ? (a.best ?? 99999) - (c.best ?? 99999) || nameCollator.compare(a.name, c.name)
        : nameCollator.compare(a.name, c.name),
    );
    return out;
  });

  const shown = computed(() => buckets.value.reduce((n, b) => n + b.servers.length, 0));

  function toggleFilter(f: PickFilter) {
    const next = new Set(filters.value);
    if (next.has(f)) next.delete(f);
    else next.add(f);
    filters.value = next;
  }

  function clearFilters() {
    filters.value = new Set();
  }

  function setSort(value: PickSort) {
    sort.value = value;
  }

  function stateOf(s: ServerEntry): RowState {
    if (vpn.isServerExpired(s.id)) return 'expired';
    if (vpn.selectedServerId === s.id) return vpn.status.connected ? 'connected' : 'selected';
    if (vpn.hiddenServers.includes(s.id)) return 'blocked';
    return 'idle';
  }

  async function hop(id: string) {
    if (busy.value || vpn.isServerExpired(id)) return;
    switching.value = true;
    hoppingId.value = id;
    try {
      await vpn.switchServer(id);
    } finally {
      switching.value = false;
      hoppingId.value = null;
    }
  }

  async function copyIp(s: ServerEntry) {
    if (!(await copyText(s.server))) return;
    copiedId.value = s.id;
    showCopyHint(t('connection.ipCopied'));
    window.clearTimeout(copyTimer);
    copyTimer = window.setTimeout(() => {
      copiedId.value = null;
    }, 1600);
  }

  const toggleFav = (id: string) => vpn.toggleFavorite(id);
  const isFav = (id: string) => vpn.isFavorite(id);
  const setEntry = (id: string) => vpn.selectEntryServer(vpn.selectedEntryServerId === id ? null : id);
  const isEntry = (id: string) => multihop.value && vpn.selectedEntryServerId === id;

  function ladder(ms: number | null | undefined): number {
    if (ms === null || ms === undefined) return 0;
    if (ms < 40) return 5;
    if (ms < 90) return 4;
    if (ms < 180) return 3;
    if (ms < 300) return 2;
    return 1;
  }

  function fillOf(ms: number | null | undefined): number {
    if (ms === null || ms === undefined) return 0;
    return Math.max(8, Math.min(100, Math.round(100 - (Math.min(ms, 400) / 400) * 92)));
  }

  function quality(s: ServerEntry | null | undefined): number | null {
    if (!s || s.latencyMs === null || s.latencyMs === undefined) return null;
    return Math.round(vpn.scoreServer(s));
  }

  function countLabel(n: number): string {
    if (getLanguage() === 'ru') {
      const m10 = n % 10;
      const m100 = n % 100;
      if (m10 === 1 && m100 !== 11) return t('servers.cntOne', { count: n });
      if (m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14)) return t('servers.cntFew', { count: n });
      return t('servers.cntMany', { count: n });
    }
    return n === 1 ? t('servers.cntOne', { count: n }) : t('servers.cntMany', { count: n });
  }

  const meta = (s: ServerEntry) => `${s.protocol} · ${s.server}`;

  const stats = (s: ServerEntry) => statsOf(vpn, s);

  function subGlyph(id: string) {
    const badge = (vpn.badgeBySubId || {})[id];
    return iconByKey(badge ? badge.icon : 'shield');
  }

  function subTone(id: string): string {
    const badge = (vpn.badgeBySubId || {})[id];
    return badge ? badge.color : '#ff7a5c';
  }

  const subTint = (id: string, alpha = 0.2) => tintSoft(subTone(id), alpha);

  return {
    vpn,
    filters,
    sort,
    switching,
    hoppingId,
    copiedId,
    arriveId,
    bySub,
    multihop,
    busy,
    selected,
    connected,
    hasQuery,
    buckets,
    counts,
    shown,
    toggleFilter,
    clearFilters,
    setSort,
    stateOf,
    hop,
    copyIp,
    toggleFav,
    isFav,
    setEntry,
    isEntry,
    meta,
    tierOf: pingTier,
    ladder,
    fillOf,
    quality,
    countLabel,
    portOf,
    ago: agoLabel,
    stats,
    subGlyph,
    subTone,
    subTint,
  };
}
