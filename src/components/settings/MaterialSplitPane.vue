<template>
  <div class="ms-split" :style="shapes" data-no-press>
    <div v-if="vpn.splitDirty" class="ms-apply">
      <div class="ms-apply-copy">
        <span class="ms-apply-dot" aria-hidden="true" />
        <span v-text="t('settings.splitPending')" />
      </div>
      <button
        v-ripple
        type="button"
        class="ms-apply-btn"
        :disabled="vpn.splitApplying"
        @click="vpn.applySplitRules()"
      >
        <Loader2 v-if="vpn.splitApplying" :size="14" class="spin" />
        <span v-text="vpn.splitApplying ? t('settings.splitApplying') : t('settings.splitApply')" />
      </button>
    </div>

    <section class="ms-sp-sec">
      <div class="ms-sp-head">
        <h2 class="ms-sp-h2" v-text="t('settings.stSplitRouteTitle')" />
        <p class="ms-sp-sub" v-text="t('settings.splitDesc')" />
      </div>

      <div class="ms-mode-grid" role="radiogroup" :aria-label="t('settings.stSplitRouteTitle')">
        <button
          v-for="m in modes"
          :key="m.key"
          v-ripple
          type="button"
          role="radio"
          class="ms-mode"
          :class="[`ms-mode--${m.key}`, { 'is-on': vpn.settings.split_mode === m.key }]"
          :aria-checked="vpn.settings.split_mode === m.key"
          @click="ctx.chooseSplitMode(m.key)"
        >
          <span class="ms-mode-ico" :style="{ '--sh-m': `var(--sh-${m.shape})` }" aria-hidden="true">
            <component :is="m.icon" :size="19" />
          </span>
          <span class="ms-mode-copy">
            <span class="ms-mode-title" v-text="t(m.labelKey)" />
            <span class="ms-mode-desc" v-text="t(m.descKey)" />
          </span>
          <span class="ms-mode-check" aria-hidden="true">
            <Check v-if="vpn.settings.split_mode === m.key" :size="14" />
          </span>
        </button>
      </div>
    </section>

    <div v-if="!splitOn" class="ms-sp-off">
      <span class="ms-sp-off-mark" aria-hidden="true"><ShieldOff :size="22" /></span>
      <p v-text="t('settings.stSplitOffCard')" />
    </div>

    <template v-else>
      <section v-if="vpn.settings.split_mode === 'smart'" class="ms-sp-card ms-smart">
        <div class="ms-smart-row">
          <div class="ms-smart-copy">
            <h3 class="ms-sp-h3" v-text="t('settings.splitModeSmart')" />
            <p class="ms-sp-note" v-text="t('settings.smartDesc')" />
          </div>
          <button
            v-ripple
            type="button"
            class="ms-tonal-btn"
            :disabled="vpn.detectingBlocks"
            @click="ctx.runDetect()"
          >
            <Loader2 v-if="vpn.detectingBlocks" :size="14" class="spin" />
            <Radar v-else :size="14" />
            <span v-text="vpn.detectingBlocks ? t('settings.smartScanning') : t('settings.smartScan')" />
          </button>
        </div>

        <div v-if="ctx.blockReports.value.length > 0" class="ms-verdicts">
          <div v-for="r in ctx.blockReports.value" :key="r.domain" class="ms-verdict">
            <i class="ms-vdot" :class="r.blocked ? 'is-bad' : 'is-ok'" aria-hidden="true" />
            <span class="ms-vname" v-text="r.label" />
            <span class="ms-vtag" v-text="t('settings.verdict_' + r.verdict)" />
          </div>
        </div>
      </section>

      <section class="ms-sp-sec">
        <h2 class="ms-sp-h2" v-text="t('settings.splitTemplates')" />
        <div class="ms-tpl-stack">
          <div
            v-for="(tpl, idx) in ctx.SPLIT_TEMPLATES"
            :key="tpl.id"
            class="ms-tpl"
            :class="{
              'is-on': ctx.isTemplateOn(tpl.id),
              'is-first': idx === 0,
              'is-last': idx === ctx.SPLIT_TEMPLATES.length - 1,
            }"
          >
            <div class="ms-tpl-main">
              <button
                v-ripple
                type="button"
                class="ms-tpl-hit"
                @click="ctx.toggleTemplate(tpl)"
              >
                <span class="ms-tpl-ico" aria-hidden="true">
                  <Check v-if="ctx.isTemplateOn(tpl.id)" :size="15" />
                  <Sparkles v-else :size="15" />
                </span>
                <span class="ms-tpl-text">
                  <span class="ms-tpl-name" v-text="t(tpl.labelKey)" />
                  <span class="ms-tpl-cnt" v-text="t('settings.tplEntries', { count: ctx.templateItems(tpl).length })" />
                </span>
              </button>

              <button
                v-ripple
                type="button"
                class="ms-tpl-info"
                :class="{ 'is-open': ctx.openTemplate.value === tpl.id }"
                :title="t('settings.tplWhatsInside')"
                @click="ctx.toggleTemplateHelp(tpl.id)"
              >
                <HelpCircle :size="16" />
              </button>
            </div>

            <div v-if="ctx.openTemplate.value === tpl.id" class="ms-tpl-drawer">
              <p class="ms-sp-note" v-text="t(tpl.detailKey)" />
              <div class="ms-chip-cloud">
                <span v-for="item in ctx.templateItems(tpl)" :key="item" class="ms-mchip" v-text="item" />
              </div>
            </div>
          </div>
        </div>
      </section>

      <section class="ms-sp-card">
        <div class="ms-src-bar" role="tablist" :aria-label="t('settings.stSplitRulesTitle')">
          <button
            v-for="tab in sourceTabs"
            :key="tab.key"
            v-ripple
            type="button"
            role="tab"
            class="ms-src-chip"
            :class="{ 'is-on': ctx.splitTab.value === tab.key }"
            :aria-selected="ctx.splitTab.value === tab.key"
            @click="tab.key === 'process' ? ctx.switchToProcess() : (ctx.splitTab.value = tab.key)"
          >
            <component :is="tab.icon" :size="15" aria-hidden="true" />
            <span v-text="tab.label" />
            <em v-if="tab.count > 0" v-text="tab.count" />
          </button>
        </div>

        <div v-if="ctx.splitTab.value === 'file'" class="ms-pane">
          <div class="ms-add-bar">
            <input
              v-model="ctx.newApp.value"
              type="text"
              :placeholder="t('settings.appPathPlaceholder')"
              class="ms-field"
              @keydown.enter="ctx.addAppManual()"
            />
            <button
              v-ripple
              type="button"
              class="ms-ico-btn"
              :title="t('settings.browseTitle')"
              @click="ctx.browseFile()"
            >
              <FolderOpen :size="16" />
            </button>
            <button
              v-ripple
              type="button"
              class="ms-filled-btn"
              :disabled="!ctx.newApp.value.trim()"
              @click="ctx.addAppManual()"
              v-text="t('settings.addApp')"
            />
          </div>
        </div>

        <div v-else-if="ctx.splitTab.value === 'process'" class="ms-pane">
          <div class="ms-add-bar">
            <input
              v-model="ctx.newProcess.value"
              type="text"
              :placeholder="t('settings.processPlaceholder')"
              class="ms-field"
              @keydown.enter="ctx.submitProcess()"
            />
            <button
              v-ripple
              type="button"
              class="ms-filled-btn"
              :disabled="!ctx.newProcess.value.trim()"
              @click="ctx.submitProcess()"
              v-text="t('settings.addProcess')"
            />
          </div>

          <div v-if="vpn.settings.split_processes.length > 0" class="ms-chip-cloud">
            <span v-for="name in vpn.settings.split_processes" :key="name" class="ms-rule-pill">
              <Cpu :size="13" aria-hidden="true" />
              <span v-text="name" />
              <button
                type="button"
                class="ms-pill-x"
                :title="t('settings.removeTitle')"
                @click="vpn.removeSplitProcess(name)"
              >
                <X :size="12" />
              </button>
            </span>
          </div>

          <div class="ms-subbar">
            <div class="ms-seg-pair" role="tablist">
              <button
                v-ripple
                type="button"
                role="tab"
                class="ms-seg-opt"
                :class="{ 'is-on': ctx.procSource.value === 'installed' }"
                :aria-selected="ctx.procSource.value === 'installed'"
                @click="ctx.setProcSource('installed')"
              >
                <Package :size="14" />
                <span v-text="t('settings.installedApps')" />
              </button>
              <button
                v-ripple
                type="button"
                role="tab"
                class="ms-seg-opt"
                :class="{ 'is-on': ctx.procSource.value === 'running' }"
                :aria-selected="ctx.procSource.value === 'running'"
                @click="ctx.setProcSource('running')"
              >
                <Activity :size="14" />
                <span v-text="t('settings.runningProcesses')" />
              </button>
            </div>

            <div class="ms-search">
              <Search :size="15" aria-hidden="true" />
              <input
                v-model="ctx.procQuery.value"
                type="text"
                :placeholder="
                  ctx.procSource.value === 'running'
                    ? t('settings.searchRunningProcesses')
                    : t('settings.searchRunningApps')
                "
              />
              <button
                type="button"
                class="ms-search-ref"
                :disabled="ctx.loadingProcs.value || ctx.loadingRunning.value"
                :title="t('settings.refreshTitle')"
                @click="ctx.loadProcesses()"
              >
                <Loader2 v-if="ctx.loadingProcs.value || ctx.loadingRunning.value" :size="14" class="spin" />
                <RefreshCw v-else :size="14" />
              </button>
            </div>
          </div>

          <div class="ms-scroll">
            <template v-if="ctx.procSource.value === 'running'">
              <p v-if="ctx.loadingRunning.value && ctx.filteredRunning.value.length === 0" class="ms-empty" v-text="t('settings.loadingProcesses')" />
              <p v-else-if="ctx.filteredRunning.value.length === 0" class="ms-empty" v-text="t('settings.noRunningProcesses')" />
              <ul v-else class="ms-rows">
                <li
                  v-for="proc in ctx.filteredRunning.value"
                  :key="proc.path"
                  class="ms-row"
                  :class="{ 'is-added': ctx.isBypassed(proc.path) }"
                  @click="ctx.toggleProcess(proc.path)"
                >
                  <span class="ms-ico">
                    <img v-if="ctx.appIcons[proc.path]" :src="ctx.appIcons[proc.path]" alt="" loading="lazy" decoding="async" />
                    <span v-else v-text="proc.name.slice(0, 1).toUpperCase()" />
                  </span>
                  <span class="ms-row-info">
                    <span class="ms-row-name" v-text="proc.name" />
                    <span class="ms-row-path" v-text="proc.path" />
                  </span>
                  <span class="ms-pid" v-text="proc.pid" />
                  <span class="ms-row-act">
                    <Check v-if="ctx.isBypassed(proc.path)" :size="14" />
                    <Plus v-else :size="14" />
                  </span>
                </li>
              </ul>
            </template>

            <template v-else>
              <p v-if="ctx.loadingProcs.value && ctx.filteredProcs.value.length === 0" class="ms-empty" v-text="t('settings.loadingProcesses')" />
              <p v-else-if="ctx.filteredProcs.value.length === 0" class="ms-empty" v-text="t('settings.noProcessesFound')" />
              <ul v-else class="ms-rows">
                <li
                  v-for="proc in ctx.filteredProcs.value"
                  :key="proc.path"
                  class="ms-row"
                  :class="{ 'is-added': ctx.isBypassed(proc.path) }"
                  @click="ctx.toggleProcess(proc.path)"
                >
                  <span class="ms-ico">
                    <img v-if="ctx.appIcons[proc.path]" :src="ctx.appIcons[proc.path]" alt="" loading="lazy" decoding="async" />
                    <span v-else v-text="proc.name.slice(0, 1).toUpperCase()" />
                  </span>
                  <span class="ms-row-info">
                    <span class="ms-row-name" v-text="proc.name" />
                    <span class="ms-row-path" v-text="proc.path" />
                  </span>
                  <span class="ms-row-act">
                    <Check v-if="ctx.isBypassed(proc.path)" :size="14" />
                    <Plus v-else :size="14" />
                  </span>
                </li>
              </ul>
            </template>
          </div>
        </div>

        <div v-else-if="ctx.splitTab.value === 'games'" class="ms-pane">
          <div class="ms-smart-row">
            <p class="ms-sp-note" v-text="t('settings.gamesScanDesc')" />
            <button
              v-ripple
              type="button"
              class="ms-tonal-btn"
              :disabled="ctx.scanningGames.value"
              @click="ctx.scanGames()"
            >
              <Loader2 v-if="ctx.scanningGames.value" :size="14" class="spin" />
              <Gamepad2 v-else :size="14" />
              <span v-text="ctx.scanningGames.value ? t('settings.scanning') : t('settings.scanForGames')" />
            </button>
          </div>

          <div v-if="ctx.detectedGames.value.length > 0" class="ms-pane">
            <div class="ms-subbar">
              <div class="ms-search">
                <Search :size="15" aria-hidden="true" />
                <input v-model="ctx.gameQuery.value" type="text" :placeholder="t('settings.gamesSearch')" />
              </div>
              <div class="ms-bulk">
                <button type="button" class="ms-ghost-btn" @click="ctx.selectAllGames()" v-text="t('settings.gamesSelectAll')" />
                <button type="button" class="ms-ghost-btn" @click="ctx.selectedGameKeys.value.clear()" v-text="t('settings.gamesClearSel')" />
              </div>
            </div>

            <p v-if="ctx.filteredGames.value.length === 0" class="ms-empty" v-text="t('settings.gamesNothingFound')" />
            <ul v-else class="ms-rows ms-scroll">
              <li
                v-for="game in ctx.filteredGames.value"
                :key="game.key"
                class="ms-row"
                :class="{ 'is-added': ctx.selectedGameKeys.value.has(game.key) }"
                @click="ctx.toggleGameSelection(game.key)"
              >
                <span class="ms-ico">
                  <img v-if="ctx.appIcons[game.exePaths[0]]" :src="ctx.appIcons[game.exePaths[0]]" alt="" loading="lazy" decoding="async" />
                  <Gamepad2 v-else :size="15" />
                </span>
                <span class="ms-row-info">
                  <span class="ms-row-name" v-text="game.displayName" />
                  <span class="ms-row-path">
                    {{ game.launcher }} · {{ t('settings.executables', { count: game.exePaths.length }) }}
                  </span>
                </span>
                <span v-if="game.recommended" class="ms-rec-chip" v-text="t('settings.gamesRecommended')" />
                <span class="ms-row-act">
                  <Check v-if="ctx.selectedGameKeys.value.has(game.key)" :size="14" />
                  <Plus v-else :size="14" />
                </span>
              </li>
            </ul>

            <button
              v-ripple
              type="button"
              class="ms-filled-btn ms-filled-btn--wide"
              :disabled="ctx.selectedGameKeys.value.size === 0"
              @click="ctx.addSelectedGames()"
              v-text="t('settings.addSelectedToBypass')"
            />
          </div>
        </div>

        <div v-else-if="ctx.splitTab.value === 'domains'" class="ms-pane">
          <div class="ms-add-bar">
            <input
              v-model="ctx.newDomain.value"
              type="text"
              :placeholder="t('settings.domainPlaceholder')"
              class="ms-field"
              @keydown.enter="ctx.submitDomain()"
            />
            <button
              v-ripple
              type="button"
              class="ms-filled-btn"
              :disabled="!ctx.newDomain.value.trim()"
              @click="ctx.submitDomain()"
              v-text="t('settings.addDomain')"
            />
          </div>
          <p v-if="vpn.settings.split_domains.length === 0" class="ms-empty" v-text="t('settings.noDomains')" />
          <div v-else class="ms-chip-cloud">
            <span v-for="domain in vpn.settings.split_domains" :key="domain" class="ms-rule-pill">
              <Globe :size="13" aria-hidden="true" />
              <span v-text="domain" />
              <button
                type="button"
                class="ms-pill-x"
                :title="t('settings.removeTitle')"
                @click="vpn.removeSplitDomain(domain)"
              >
                <X :size="12" />
              </button>
            </span>
          </div>
        </div>

        <div v-else-if="ctx.splitTab.value === 'ips'" class="ms-pane">
          <div class="ms-add-bar">
            <input
              v-model="ctx.newIp.value"
              type="text"
              :placeholder="t('settings.ipPlaceholder')"
              class="ms-field"
              @keydown.enter="ctx.submitIp()"
            />
            <button
              v-ripple
              type="button"
              class="ms-filled-btn"
              :disabled="!ctx.newIp.value.trim()"
              @click="ctx.submitIp()"
              v-text="t('settings.addIp')"
            />
          </div>
          <p v-if="vpn.settings.split_ips.length === 0" class="ms-empty" v-text="t('settings.noIps')" />
          <div v-else class="ms-chip-cloud">
            <span v-for="cidr in vpn.settings.split_ips" :key="cidr" class="ms-rule-pill">
              <Network :size="13" aria-hidden="true" />
              <span v-text="cidr" />
              <button
                type="button"
                class="ms-pill-x"
                :title="t('settings.removeTitle')"
                @click="vpn.removeSplitIp(cidr)"
              >
                <X :size="12" />
              </button>
            </span>
          </div>
        </div>
      </section>

      <section class="ms-sp-sec">
        <h2
          class="ms-sp-h2"
          v-text="
            vpn.settings.bypass_apps.length > 0
              ? t('settings.bypassedApps', { count: vpn.settings.bypass_apps.length })
              : t('settings.stSplitBypassShort')
          "
        />
        <ul v-if="vpn.settings.bypass_apps.length > 0" class="ms-app-stack">
          <li
            v-for="(app, idx) in vpn.settings.bypass_apps"
            :key="app"
            class="ms-app"
            :class="{
              'is-first': idx === 0,
              'is-last': idx === vpn.settings.bypass_apps.length - 1,
            }"
          >
            <span class="ms-ico">
              <img v-if="ctx.appIcons[app]" :src="ctx.appIcons[app]" alt="" />
              <AppWindow v-else :size="15" />
            </span>
            <span class="ms-row-info">
              <span class="ms-row-name" v-text="ctx.appDisplayName(app)" />
              <span class="ms-row-path" v-text="app" />
            </span>
            <button
              type="button"
              class="ms-del-btn"
              :title="t('settings.removeTitle')"
              @click="ctx.removeApp(app)"
            >
              <X :size="15" />
            </button>
          </li>
        </ul>
        <div v-else class="ms-sp-empty" v-text="t('settings.noAppsConfigured')" />
      </section>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, type Component, type Ref } from 'vue';
import {
  Activity,
  AppWindow,
  Check,
  Cpu,
  Crosshair,
  Filter,
  FolderOpen,
  Gamepad2,
  Globe,
  HelpCircle,
  Loader2,
  Network,
  Package,
  Plus,
  Radar,
  RefreshCw,
  Search,
  ShieldOff,
  Sparkles,
  X,
} from '../../lib/appIcons';
import { t } from '../../i18n';
import { vRipple } from '../../lib/ripple';
import { shapeVars, type ShapeName } from '../../lib/shapes';
import { useVpnStore } from '../../stores/vpn';
import type { AppSettings, BlockReport, DetectedGame } from '../../types/vpn.d';

export interface SplitTemplateDef {
  id: string;
  labelKey: string;
  detailKey: string;
  domains: string[];
  matchNames?: string[];
}

export interface SplitContext {
  SPLIT_TEMPLATES: SplitTemplateDef[];
  splitTab: Ref<'file' | 'process' | 'games' | 'domains' | 'ips'>;
  openTemplate: Ref<string>;
  blockReports: Ref<BlockReport[]>;
  newApp: Ref<string>;
  newProcess: Ref<string>;
  newDomain: Ref<string>;
  newIp: Ref<string>;
  procSource: Ref<'installed' | 'running'>;
  procQuery: Ref<string>;
  loadingProcs: Ref<boolean>;
  loadingRunning: Ref<boolean>;
  filteredProcs: Ref<Array<{ name: string; path: string }>>;
  filteredRunning: Ref<Array<{ pid: number; name: string; path: string }>>;
  scanningGames: Ref<boolean>;
  detectedGames: Ref<DetectedGame[]>;
  filteredGames: Ref<DetectedGame[]>;
  selectedGameKeys: Ref<Set<string>>;
  gameQuery: Ref<string>;
  appIcons: Record<string, string>;
  chooseSplitMode: (m: AppSettings['split_mode']) => void;
  runDetect: () => Promise<void> | void;
  isTemplateOn: (id: string) => boolean;
  templateItems: (tpl: SplitTemplateDef) => string[];
  toggleTemplate: (tpl: SplitTemplateDef) => Promise<void> | void;
  toggleTemplateHelp: (id: string) => void;
  switchToProcess: () => Promise<void> | void;
  browseFile: () => Promise<void> | void;
  addAppManual: () => Promise<void> | void;
  removeApp: (path: string) => Promise<void> | void;
  submitProcess: () => void;
  setProcSource: (src: 'installed' | 'running') => Promise<void> | void;
  loadProcesses: () => Promise<void> | void;
  isBypassed: (path: string) => boolean;
  toggleProcess: (path: string) => Promise<void> | void;
  scanGames: () => Promise<void> | void;
  selectAllGames: () => void;
  toggleGameSelection: (key: string) => void;
  addSelectedGames: () => Promise<void> | void;
  submitDomain: () => Promise<void> | void;
  submitIp: () => Promise<void> | void;
  appDisplayName: (path: string) => string;
}

const props = defineProps<{ ctx: SplitContext }>();
const vpn = useVpnStore();
const shapes = shapeVars();

const splitOn = computed(() => vpn.settings.split_mode !== 'off');

const modes: Array<{
  key: AppSettings['split_mode'];
  labelKey: string;
  descKey: string;
  icon: Component;
  shape: ShapeName;
}> = [
  { key: 'off', labelKey: 'settings.splitModeOff', descKey: 'settings.splitModeOffDesc', icon: ShieldOff, shape: 'circle' },
  { key: 'exclude', labelKey: 'settings.splitModeExclude', descKey: 'settings.splitModeExcludeDesc', icon: Filter, shape: 'squircle' },
  { key: 'include', labelKey: 'settings.splitModeInclude', descKey: 'settings.splitModeIncludeDesc', icon: Crosshair, shape: 'cookie' },
  { key: 'smart', labelKey: 'settings.splitModeSmart', descKey: 'settings.splitModeSmartDesc', icon: Radar, shape: 'flower' },
];

const sourceTabs = computed<
  Array<{ key: 'file' | 'process' | 'games' | 'domains' | 'ips'; label: string; icon: Component; count: number }>
>(() => [
  { key: 'file', label: t('settings.stSplitFileShort'), icon: FolderOpen, count: vpn.settings.bypass_apps.length },
  { key: 'process', label: t('settings.stSplitBypassShort'), icon: AppWindow, count: vpn.settings.split_processes.length },
  { key: 'games', label: t('settings.stSplitGamesShort'), icon: Gamepad2, count: props.ctx.detectedGames.value.length },
  { key: 'domains', label: t('settings.stSplitDomainsShort'), icon: Globe, count: vpn.settings.split_domains.length },
  { key: 'ips', label: t('settings.stSplitIpsShort'), icon: Network, count: vpn.settings.split_ips.length },
]);
</script>

<style scoped>.ms-split {
  --ms-ease: cubic-bezier(0.2, 0, 0, 1);
  --ms-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.ms-sp-sec {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.ms-sp-head {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 0 4px;
}

.ms-sp-h2 {
  margin: 0;
  padding: 0 4px;
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 500;
  letter-spacing: -0.01em;
  color: var(--foreground);
}

.ms-sp-head .ms-sp-h2 { padding: 0; }

.ms-sp-h3 {
  margin: 0;
  font-family: var(--font-display);
  font-size: 14.5px;
  font-weight: 500;
  color: var(--foreground);
}

.ms-sp-sub,
.ms-sp-note {
  margin: 0;
  font-size: 12.5px;
  line-height: 1.45;
  color: var(--muted-foreground);
}

.ms-apply {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 13px 16px 13px 18px;
  border-radius: 22px;
  background: #48381d;
  color: #ffe1ad;
}

.ms-apply-copy {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
  line-height: 1.35;
}

.ms-apply-dot {
  flex: none;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: #f2c374;
}

.ms-apply-btn {
  position: relative;
  overflow: hidden;
  flex: none;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 36px;
  padding: 0 18px;
  border: 0;
  border-radius: 999px;
  background: #f2c374;
  color: #3a2600;
  font-family: var(--font-sans);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.ms-apply-btn:disabled { opacity: 0.55; cursor: default; }

.ms-mode-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}

.ms-mode {
  position: relative;
  overflow: hidden;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: start;
  gap: 12px;
  padding: 15px 15px 15px 16px;
  border: 0;
  border-radius: 22px;
  background: var(--surface-container);
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
  transition:
    background 0.24s var(--ms-ease),
    color 0.24s var(--ms-ease),
    border-radius 0.45s var(--ms-spring),
    transform 0.32s var(--ms-spring);
}

.ms-mode:hover { background: var(--surface-container-high); }
.ms-mode:active { transform: scale(0.985); }

.ms-mode.is-on {
  border-radius: 28px;
  background: #48381d;
  color: #ffe1ad;
}

.ms-mode--off.is-on {
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.ms-mode--smart.is-on {
  background: #1f4238;
  color: #c2f0df;
}

.ms-mode-ico {
  flex: none;
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  background: var(--surface-container-highest);
  color: var(--primary);
  clip-path: var(--sh-circle);
  transition:
    clip-path 0.52s var(--ms-spring),
    transform 0.52s var(--ms-spring),
    background 0.25s ease,
    color 0.25s ease;
}

.ms-mode:hover .ms-mode-ico {
  clip-path: var(--sh-m);
  transform: rotate(6deg);
}

.ms-mode.is-on .ms-mode-ico {
  clip-path: var(--sh-m);
  background: #f2c374;
  color: #3d2800;
}

.ms-mode--off.is-on .ms-mode-ico {
  background: var(--primary);
  color: var(--primary-foreground);
}

.ms-mode--smart.is-on .ms-mode-ico {
  background: #8bd5a2;
  color: #003824;
}

.ms-mode-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.ms-mode-title {
  font-family: var(--font-display);
  font-size: 13.5px;
  font-weight: 500;
  line-height: 1.25;
}

.ms-mode-desc {
  font-size: 11.5px;
  line-height: 1.4;
  opacity: 0.72;
}

.ms-mode-check {
  flex: none;
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 1.5px solid color-mix(in srgb, currentColor 28%, transparent);
  transition: background 0.2s ease, border-color 0.2s ease;
}

.ms-mode.is-on .ms-mode-check {
  border-color: transparent;
  background: color-mix(in srgb, currentColor 18%, transparent);
}

.ms-sp-off {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding: 28px 20px;
  border-radius: 26px;
  background: var(--surface-container-low);
  color: var(--muted-foreground);
  font-size: 13px;
  text-align: center;
}

.ms-sp-off-mark {
  display: grid;
  place-items: center;
  width: 52px;
  height: 52px;
  background: var(--surface-container-high);
  color: var(--primary);
  clip-path: var(--sh-squircle);
}

.ms-sp-off p { margin: 0; max-width: 44ch; }

.ms-sp-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 18px;
  border-radius: 26px;
  background: var(--surface-container);
}

.ms-smart-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
}

.ms-smart-copy { display: flex; flex-direction: column; gap: 3px; min-width: 0; }

.ms-verdicts {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.ms-verdict {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-radius: 12px;
  background: var(--surface-container-low);
  font-size: 12.5px;
}

.ms-vdot { width: 8px; height: 8px; border-radius: 50%; flex: none; }
.ms-vdot.is-ok { background: #8bd5a2; }
.ms-vdot.is-bad { background: #ffb4ab; }
.ms-vname { flex: 1; color: var(--foreground); }
.ms-vtag { font-size: 11px; color: var(--muted-foreground); }

.ms-tpl-stack {
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.ms-tpl {
  border-radius: 8px;
  background: var(--surface-container);
  overflow: hidden;
  transition: background 0.22s var(--ms-ease), border-radius 0.4s var(--ms-spring);
}

.ms-tpl.is-first { border-top-left-radius: 24px; border-top-right-radius: 24px; }
.ms-tpl.is-last { border-bottom-left-radius: 24px; border-bottom-right-radius: 24px; }

.ms-tpl.is-on {
  background: color-mix(in srgb, #48381d 65%, var(--surface-container));
}

.ms-tpl-main {
  display: flex;
  align-items: center;
  gap: 6px;
  padding-right: 10px;
}

.ms-tpl-hit {
  position: relative;
  overflow: hidden;
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 13px 12px 13px 16px;
  border: 0;
  background: transparent;
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
}

.ms-tpl-ico {
  flex: none;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 12px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
  transition: background 0.22s ease, color 0.22s ease, border-radius 0.35s var(--ms-spring);
}

.ms-tpl.is-on .ms-tpl-ico {
  border-radius: 50%;
  background: #f2c374;
  color: #3a2600;
}

.ms-tpl-text { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.ms-tpl-name { font-size: 13.5px; font-weight: 500; color: var(--foreground); }
.ms-tpl-cnt { font-size: 11.5px; color: var(--muted-foreground); }

.ms-tpl-info {
  position: relative;
  overflow: hidden;
  flex: none;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition: background 0.18s ease, color 0.18s ease;
}

.ms-tpl-info:hover,
.ms-tpl-info.is-open {
  background: var(--surface-container-highest);
  color: var(--primary);
}

.ms-tpl-drawer {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 0 16px 15px 62px;
}

.ms-src-bar {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.ms-src-chip {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 36px;
  padding: 0 14px;
  border: 1px solid var(--outline-variant);
  border-radius: 12px;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: background 0.2s var(--ms-ease), color 0.2s ease, border-radius 0.35s var(--ms-spring), border-color 0.2s ease;
}

.ms-src-chip:hover:not(.is-on) {
  background: color-mix(in srgb, var(--foreground) 7%, transparent);
  color: var(--foreground);
}

.ms-src-chip.is-on {
  border-color: transparent;
  border-radius: 999px;
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.ms-src-chip em {
  font-style: normal;
  font-size: 11px;
  padding: 1px 6px;
  border-radius: 999px;
  background: color-mix(in srgb, currentColor 14%, transparent);
  font-variant-numeric: tabular-nums;
}

.ms-pane {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.ms-add-bar {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ms-field {
  flex: 1;
  min-width: 0;
  height: 42px !important;
  padding: 0 16px !important;
  border: 0 !important;
  border-radius: 999px !important;
  background: var(--surface-container-high) !important;
  color: var(--foreground) !important;
  font-family: var(--font-mono) !important;
  font-size: 12.5px !important;
  outline: none;
}

.ms-field:focus {
  background: var(--surface-container-highest) !important;
  box-shadow: inset 0 0 0 2px color-mix(in srgb, var(--primary) 65%, transparent) !important;
}

.ms-ico-btn {
  position: relative;
  overflow: hidden;
  flex: none;
  display: grid;
  place-items: center;
  width: 42px;
  height: 42px;
  border: 0;
  border-radius: 50%;
  background: var(--surface-container-high);
  color: var(--foreground);
  cursor: pointer;
}

.ms-ico-btn:hover { background: var(--surface-container-highest); }

.ms-filled-btn,
.ms-tonal-btn {
  position: relative;
  overflow: hidden;
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  height: 42px;
  padding: 0 20px;
  border: 0;
  border-radius: 999px;
  font-family: var(--font-sans);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
}

.ms-filled-btn {
  background: var(--primary);
  color: var(--primary-foreground);
}

.ms-filled-btn--wide { width: 100%; }

.ms-tonal-btn {
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.ms-filled-btn:disabled,
.ms-tonal-btn:disabled { opacity: 0.42; cursor: default; }

.ms-ghost-btn {
  height: 34px;
  padding: 0 13px;
  border: 1px solid var(--outline-variant);
  border-radius: 999px;
  background: transparent;
  color: var(--foreground);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
}

.ms-ghost-btn:hover { background: color-mix(in srgb, var(--foreground) 8%, transparent); }

.ms-subbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.ms-seg-pair {
  display: inline-flex;
  border: 1px solid var(--outline-variant);
  border-radius: 999px;
  overflow: hidden;
  flex: none;
}

.ms-seg-opt {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 36px;
  padding: 0 14px;
  border: 0;
  background: transparent;
  color: var(--muted-foreground);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
}

.ms-seg-opt.is-on {
  background: var(--secondary-container);
  color: var(--on-secondary-container);
}

.ms-search {
  flex: 1 1 200px;
  display: flex;
  align-items: center;
  gap: 9px;
  height: 36px;
  padding: 0 10px 0 14px;
  border-radius: 999px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
}

.ms-search input {
  flex: 1;
  min-width: 0;
  height: 100% !important;
  border: 0 !important;
  background: transparent !important;
  color: var(--foreground) !important;
  font-size: 12.5px !important;
  padding: 0 !important;
  box-shadow: none !important;
  outline: none;
}

.ms-search-ref {
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}

.ms-search-ref:hover { background: color-mix(in srgb, var(--foreground) 10%, transparent); color: var(--foreground); }

.ms-bulk { display: inline-flex; gap: 6px; }

.ms-chip-cloud {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.ms-mchip {
  padding: 3px 10px;
  border-radius: 999px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
  font-family: var(--font-mono);
  font-size: 11px;
}

.ms-rule-pill {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 32px;
  padding: 0 6px 0 12px;
  border-radius: 999px;
  background: var(--surface-container-high);
  color: var(--foreground);
  font-family: var(--font-mono);
  font-size: 12px;
}

.ms-pill-x {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}

.ms-pill-x:hover { background: var(--error-container); color: var(--on-error-container); }

.ms-scroll {
  max-height: 240px;
  overflow-y: auto;
}

.ms-rows {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.ms-row {
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 9px 12px;
  border-radius: 14px;
  background: var(--surface-container-low);
  cursor: pointer;
  transition: background 0.16s ease;
}

.ms-row:hover { background: var(--surface-container-high); }
.ms-row.is-added { background: var(--secondary-container); color: var(--on-secondary-container); }

.ms-ico {
  flex: none;
  display: grid;
  place-items: center;
  width: 30px;
  height: 30px;
  border-radius: 10px;
  background: var(--surface-container-high);
  color: var(--muted-foreground);
  font-size: 12px;
  font-weight: 600;
  overflow: hidden;
}

.ms-ico img { width: 18px; height: 18px; object-fit: contain; }

.ms-row-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.ms-row-name { font-size: 13px; font-weight: 500; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ms-row-path { font-family: var(--font-mono); font-size: 10.5px; opacity: 0.62; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.ms-pid { font-family: var(--font-mono); font-size: 11px; opacity: 0.55; }

.ms-rec-chip {
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(139, 213, 162, 0.2);
  color: #8bd5a2;
  font-size: 10.5px;
  font-weight: 600;
}

.ms-row-act {
  flex: none;
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border-radius: 50%;
  background: color-mix(in srgb, currentColor 12%, transparent);
}

.ms-app-stack {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 3px;
}

.ms-app {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 12px 11px 14px;
  border-radius: 8px;
  background: var(--surface-container);
}

.ms-app.is-first { border-top-left-radius: 22px; border-top-right-radius: 22px; }
.ms-app.is-last { border-bottom-left-radius: 22px; border-bottom-right-radius: 22px; }

.ms-del-btn {
  flex: none;
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border: 0;
  border-radius: 50%;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}

.ms-del-btn:hover { background: var(--error-container); color: var(--on-error-container); }

.ms-empty,
.ms-sp-empty {
  margin: 0;
  padding: 16px;
  border-radius: 18px;
  background: var(--surface-container-low);
  color: var(--muted-foreground);
  font-size: 12.5px;
  text-align: center;
}

@media (max-width: 660px) {
  .ms-mode-grid { grid-template-columns: 1fr; }
}
</style>
