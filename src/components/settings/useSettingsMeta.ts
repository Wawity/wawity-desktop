import { computed, type Component, type Ref } from 'vue';
import { AppWindow, Globe2, Info, Power, ShieldAlert, Sparkles } from '../../lib/appIcons';
import { t } from '../../i18n';
import type { ShapeName } from '../../lib/shapes';
import { useVpnStore } from '../../stores/vpn';

export type SettingsTabKey = 'security' | 'connection' | 'privacy' | 'appearance' | 'split' | 'about';

export interface SettingBit {
  on: boolean;
  warn?: boolean;
}

export interface SettingChip {
  text: string;
  tone?: 'accent' | 'warn' | 'ok';
}

export interface SettingsSectionMeta {
  key: SettingsTabKey;
  hotkey: number;
  path: string;
  label: string;
  dockLabel: string;
  hint: string;
  icon: Component;
  shape: ShapeName;
  mood: 'shield' | 'flow' | 'cloak' | 'canvas' | 'split' | 'info';
  summary: string;
  tileStat: string;
  metric: string;
  metricUnit: string;
  metricTone: 'accent' | 'ok' | 'warn' | 'dim';
  chips: SettingChip[];
  bits: SettingBit[];
  alert: boolean;
}

function rulesCountLabel(n: number): string {
  const m10 = n % 10;
  const m100 = n % 100;
  if (m10 === 1 && m100 !== 11) return t('settings.stRuleOne');
  if (m10 >= 2 && m10 <= 4 && (m100 < 12 || m100 > 14)) return t('settings.stRuleFew', { n });
  return t('settings.stRuleMany', { n });
}

function dpiShort(mode: string | undefined): string {
  const m = mode || 'off';
  return t('settings.dpi' + m.charAt(0).toUpperCase() + m.slice(1));
}

export function useSettingsMeta(coreVersion: Ref<string | null>) {
  const vpn = useVpnStore();

  const sections = computed<SettingsSectionMeta[]>(() => {
    const s = vpn.settings;

    const secBits: SettingBit[] = [
      { on: !!s.kill_switch, warn: true },
      { on: !!s.always_on, warn: true },
      { on: !!s.guard_enabled, warn: true },
      { on: !!s.quantum_resistant },
      { on: !!s.strict_route },
      { on: !!s.dns_leak_guard },
      { on: !!s.tunnel_own_traffic },
      { on: !!s.allow_insecure_tls, warn: true },
    ];
    const secOn = secBits.filter((b) => b.on).length;
    const lockdown = !!s.kill_switch || !!s.always_on;
    const secChips: SettingChip[] = [
      { text: t('settings.stActiveOf', { on: secOn, total: secBits.length }), tone: lockdown ? 'warn' : 'accent' },
      { text: `DPI: ${dpiShort(s.dpi_profile)}` },
    ];
    if (s.kill_switch) secChips.push({ text: t('settings.killSwitch'), tone: 'warn' });
    else if (s.always_on) secChips.push({ text: t('settings.stArmed'), tone: 'warn' });
    else if (s.dns_leak_guard) secChips.push({ text: 'DNS', tone: 'ok' });

    const connBits: SettingBit[] = [
      { on: !!s.smart_connect },
      { on: !!s.failover_enabled },
      { on: !!s.start_on_boot },
      { on: !!s.auto_connect },
      { on: !!s.lan_access },
      { on: !!s.multihop_enabled },
      { on: !!s.hotkeys_enabled },
      { on: !!s.overlay_enabled },
    ];
    const connOn = connBits.filter((b) => b.on).length;
    const connChips: SettingChip[] = [
      { text: t('settings.stActiveOf', { on: connOn, total: connBits.length }), tone: 'accent' },
    ];
    if (s.multihop_enabled) connChips.push({ text: t('settings.multihop'), tone: 'ok' });
    if (s.failover_enabled) connChips.push({ text: t('settings.failover') });
    if (s.auto_connect) connChips.push({ text: t('settings.autoConnect') });

    const privBits: SettingBit[] = [
      { on: !!s.streamer_mode },
      { on: !!s.block_trackers },
      { on: !!s.online_geolocation },
      { on: !!s.notifications },
      { on: !!s.telemetry, warn: true },
      { on: !!s.hwid_enabled },
      { on: !!s.discord_rpc },
    ];
    const privOn = privBits.filter((b) => b.on).length;
    const privChips: SettingChip[] = [
      { text: t('settings.stActiveOf', { on: privOn, total: privBits.length }), tone: 'accent' },
    ];
    if (s.streamer_mode) privChips.push({ text: t('settings.streamerTitle'), tone: 'ok' });
    if (s.block_trackers) privChips.push({ text: t('settings.blockTrackers') });
    if (s.discord_rpc) privChips.push({ text: 'Discord RPC' });

    const styleName = s.ui_style || 'wawity';
    const langCode = (s.language || 'ru').toUpperCase();
    const motionLabel = s.motion_level === 'fancy' ? t('settings.motionFancy') : t('settings.motionSimple');
    const appMetric = styleName === 'developer' ? 'DEV' : styleName === 'material' ? 'M3E' : 'WAW';
    const appChips: SettingChip[] = [
      { text: styleName, tone: 'accent' },
      { text: langCode },
      { text: motionLabel },
    ];

    const splitMode = s.split_mode || 'off';
    const splitCode =
      splitMode === 'exclude' ? 'EXC' : splitMode === 'include' ? 'INC' : splitMode === 'smart' ? 'SMT' : 'OFF';
    const splitModeName =
      splitMode === 'exclude'
        ? t('settings.splitModeExclude')
        : splitMode === 'include'
          ? t('settings.splitModeInclude')
          : splitMode === 'smart'
            ? t('settings.splitModeSmart')
            : t('settings.splitModeOff');
    const splitShortMode =
      splitMode === 'exclude'
        ? t('settings.stSplitExcludeShort')
        : splitMode === 'include'
          ? t('settings.stSplitIncludeShort')
          : splitMode === 'smart'
            ? t('settings.stSplitSmartShort')
            : t('settings.splitModeOff');
    const ruleTotal =
      (s.bypass_apps?.length ?? 0) +
      (s.split_processes?.length ?? 0) +
      (s.split_domains?.length ?? 0) +
      (s.split_ips?.length ?? 0) +
      (splitMode === 'smart' ? s.smart_detected_domains?.length ?? 0 : 0);
    const splitChips: SettingChip[] = [
      { text: splitModeName, tone: splitMode === 'off' ? undefined : 'accent' },
    ];
    if (splitMode !== 'off') splitChips.push({ text: rulesCountLabel(ruleTotal) });
    if (vpn.splitDirty) splitChips.push({ text: t('settings.stUnsaved'), tone: 'warn' });
    const splitTileStat =
      splitMode === 'off' ? splitShortMode : `${splitShortMode} · ${rulesCountLabel(ruleTotal)}`;

    const core = coreVersion.value;
    const aboutChips: SettingChip[] = [{ text: 'v0.5.0', tone: 'accent' }];
    if (core) aboutChips.push({ text: `sing-box ${core}` });

    return [
      {
        key: 'security',
        hotkey: 1,
        path: 'cfg/security',
        label: t('settings.security'),
        dockLabel: t('settings.security'),
        hint: t('settings.stSecHint'),
        icon: ShieldAlert,
        shape: lockdown ? 'flower' : 'cookie',
        mood: 'shield',
        summary: lockdown ? `${secOn}/${secBits.length} / ${t('settings.stArmed')}` : `${secOn}/${secBits.length} / dpi:${s.dpi_profile || 'off'}`,
        tileStat: lockdown ? `${t('settings.stActiveOf', { on: secOn, total: secBits.length })} · ${t('settings.stArmed')}` : t('settings.stActiveOf', { on: secOn, total: secBits.length }),
        metric: `${secOn}/${secBits.length}`,
        metricUnit: t('settings.stUnitOn'),
        metricTone: lockdown ? 'warn' : secOn > 0 ? 'accent' : 'dim',
        chips: secChips.slice(0, 3),
        bits: secBits,
        alert: lockdown,
      },
      {
        key: 'connection',
        hotkey: 2,
        path: 'cfg/connection',
        label: t('settings.connectionSection'),
        dockLabel: t('settings.connectionSection'),
        hint: t('settings.stConnHint'),
        icon: Power,
        shape: 'clover',
        mood: 'flow',
        summary: s.multihop_enabled ? `${connOn}/${connBits.length} / multi-hop` : `${connOn}/${connBits.length}`,
        tileStat: t('settings.stActiveOf', { on: connOn, total: connBits.length }),
        metric: `${connOn}/${connBits.length}`,
        metricUnit: t('settings.stUnitOn'),
        metricTone: connOn > 0 ? 'ok' : 'dim',
        chips: connChips.slice(0, 3),
        bits: connBits,
        alert: false,
      },
      {
        key: 'privacy',
        hotkey: 3,
        path: 'cfg/privacy',
        label: t('settings.privacy'),
        dockLabel: t('settings.privacy'),
        hint: t('settings.stPrivHint'),
        icon: Globe2,
        shape: 'penta',
        mood: 'cloak',
        summary: s.streamer_mode ? `${privOn}/${privBits.length} / streamer` : `${privOn}/${privBits.length}`,
        tileStat: t('settings.stActiveOf', { on: privOn, total: privBits.length }),
        metric: `${privOn}/${privBits.length}`,
        metricUnit: t('settings.stUnitOn'),
        metricTone: privOn > 0 ? 'accent' : 'dim',
        chips: privChips.slice(0, 3),
        bits: privBits,
        alert: !!vpn.captureActive,
      },
      {
        key: 'appearance',
        hotkey: 4,
        path: 'cfg/appearance',
        label: t('settings.appearance'),
        dockLabel: t('settings.appearance'),
        hint: t('settings.stAppHint'),
        icon: Sparkles,
        shape: 'flower',
        mood: 'canvas',
        summary: `${styleName} / ${langCode.toLowerCase()}`,
        tileStat: `${styleName} · ${langCode}`,
        metric: appMetric,
        metricUnit: t('settings.stUnitStyle'),
        metricTone: 'accent',
        chips: appChips,
        bits: [
          { on: styleName === 'wawity' },
          { on: styleName === 'material' },
          { on: styleName === 'developer' },
          { on: s.motion_level === 'fancy' },
        ],
        alert: false,
      },
      {
        key: 'split',
        hotkey: 5,
        path: 'cfg/split',
        label: t('settings.splitTunneling'),
        dockLabel: t('settings.stShortSplit'),
        hint: t('settings.stSplitHint'),
        icon: AppWindow,
        shape: 'squircle',
        mood: 'split',
        summary: splitMode === 'off' ? 'off' : `${splitMode} / ${ruleTotal}`,
        tileStat: splitTileStat,
        metric: splitCode,
        metricUnit: t('settings.stUnitMode'),
        metricTone: vpn.splitDirty ? 'warn' : splitMode === 'off' ? 'dim' : 'ok',
        chips: splitChips.slice(0, 3),
        bits: [
          { on: splitMode === 'exclude' },
          { on: splitMode === 'include' },
          { on: splitMode === 'smart' },
          { on: vpn.splitDirty, warn: true },
        ],
        alert: vpn.splitDirty,
      },
      {
        key: 'about',
        hotkey: 6,
        path: 'cfg/about',
        label: t('settings.about'),
        dockLabel: t('settings.about'),
        hint: t('settings.stAboutHint'),
        icon: Info,
        shape: 'cookie',
        mood: 'info',
        summary: core ? `v0.5.0 / ${core}` : 'v0.5.0',
        tileStat: core ? `v0.5.0 · ${core}` : 'v0.5.0',
        metric: '0.5.0',
        metricUnit: t('settings.stUnitVer'),
        metricTone: 'dim',
        chips: aboutChips,
        bits: [{ on: true }, { on: !!core }],
        alert: false,
      },
    ];
  });

  return { sections };
}
