<template>
  <div class="dv-split" data-no-press>
    <div v-if="vpn.splitDirty" class="dv-apply">
      <span class="dv-apply-led" aria-hidden="true" />
      <span class="dv-apply-text" v-text="t('settings.splitPending')" />
      <button
        type="button"
        class="dv-apply-btn"
        :disabled="vpn.splitApplying"
        @click="vpn.applySplitRules()"
      >
        <Loader2 v-if="vpn.splitApplying" :size="13" class="spin" />
        <span v-text="vpn.splitApplying ? t('settings.splitApplying') : t('settings.splitApply')" />
      </button>
    </div>

    <section class="dv-blk">
      <div class="dv-blk-head">
        <span class="dv-blk-title" v-text="t('settings.stSplitRouteTitle')" />
      </div>

      <div class="dv-modes" role="radiogroup" :aria-label="t('settings.stSplitRouteTitle')">
        <button
          v-for="m in modes"
          :key="m.key"
          type="button"
          role="radio"
          class="dv-mode"
          :class="{ 'is-on': vpn.settings.split_mode === m.key }"
          :aria-checked="vpn.settings.split_mode === m.key"
          @click="ctx.chooseSplitMode(m.key)"
        >
          <span class="dv-mode-top">
            <i class="dv-mode-led" aria-hidden="true" />
            <span class="dv-mode-code" v-text="m.code" />
            <component :is="m.icon" :size="13" class="dv-mode-ico" aria-hidden="true" />
          </span>
          <span class="dv-mode-name" v-text="t(m.shortKey)" />
        </button>
      </div>

      <p class="dv-mode-hint">
        <strong v-text="t(activeMode.labelKey)" />
        <span v-text="t(activeMode.descKey)" />
      </p>
    </section>

    <div v-if="!splitOn" class="dv-off-note" v-text="t('settings.stSplitOffCard')" />

    <template v-else>
      <section v-if="vpn.settings.split_mode === 'smart'" class="dv-blk">
        <div class="dv-blk-head">
          <span class="dv-blk-tag">PROBE</span>
          <span class="dv-blk-title" v-text="t('settings.splitModeSmart')" />
          <button
            type="button"
            class="dv-cmd-btn"
            :disabled="vpn.detectingBlocks"
            @click="ctx.runDetect()"
          >
            <Loader2 v-if="vpn.detectingBlocks" :size="12" class="spin" />
            <Radar v-else :size="12" />
            <span v-text="vpn.detectingBlocks ? t('settings.smartScanning') : t('settings.smartScan')" />
          </button>
        </div>
        <p class="dv-blk-note" v-text="t('settings.smartDesc')" />
        <ul v-if="ctx.blockReports.value.length > 0" class="dv-ledger">
          <li v-for="r in ctx.blockReports.value" :key="r.domain" class="dv-lrow">
            <i class="dv-sq" :class="r.blocked ? 'is-bad' : 'is-ok'" aria-hidden="true" />
            <span class="dv-lval" v-text="r.label" />
            <span class="dv-ltag" v-text="t('settings.verdict_' + r.verdict)" />
          </li>
        </ul>
      </section>

      <section class="dv-blk">
        <div class="dv-blk-head">
          <span class="dv-blk-tag">PRESETS</span>
          <span class="dv-blk-title" v-text="t('settings.splitTemplates')" />
          <span class="dv-blk-meta">{{ activePresetCount }}/{{ ctx.SPLIT_TEMPLATES.length }}</span>
        </div>

        <div class="dv-tpls">
          <div v-for="tpl in ctx.SPLIT_TEMPLATES" :key="tpl.id" class="dv-tpl" :class="{ 'is-on': ctx.isTemplateOn(tpl.id) }">
            <div class="dv-tpl-row">
              <button type="button" class="dv-tpl-hit" @click="ctx.toggleTemplate(tpl)">
                <span class="dv-tpl-box" :class="{ 'is-on': ctx.isTemplateOn(tpl.id) }" aria-hidden="true">
                  <Check v-if="ctx.isTemplateOn(tpl.id)" :size="11" />
                </span>
                <span class="dv-tpl-name" v-text="t(tpl.labelKey)" />
                <span class="dv-tpl-cnt">[{{ ctx.templateItems(tpl).length }}]</span>
              </button>
              <button
                type="button"
                class="dv-tpl-help"
                :class="{ 'is-open': ctx.openTemplate.value === tpl.id }"
                :title="t('settings.tplWhatsInside')"
                @click="ctx.toggleTemplateHelp(tpl.id)"
              >
                <HelpCircle :size="13" />
              </button>
            </div>
            <div v-if="ctx.openTemplate.value === tpl.id" class="dv-tpl-detail">
              <p v-text="t(tpl.detailKey)" />
              <div class="dv-tags">
                <span v-for="item in ctx.templateItems(tpl)" :key="item" class="dv-tag" v-text="item" />
              </div>
            </div>
          </div>
        </div>
      </section>

      <section class="dv-blk">
        <div class="dv-stabs" role="tablist" :aria-label="t('settings.stSplitRulesTitle')">
          <button
            v-for="tab in sourceTabs"
            :key="tab.key"
            type="button"
            role="tab"
            class="dv-stab"
            :class="{ 'is-on': ctx.splitTab.value === tab.key }"
            :aria-selected="ctx.splitTab.value === tab.key"
            @click="tab.key === 'process' ? ctx.switchToProcess() : (ctx.splitTab.value = tab.key)"
          >
            <component :is="tab.icon" :size="12" aria-hidden="true" />
            <span v-text="tab.label" />
            <em v-if="tab.count > 0" v-text="tab.count" />
          </button>
        </div>

        <div class="dv-work">
          <div v-if="ctx.splitTab.value === 'file'" class="dv-add">
            <input
              v-model="ctx.newApp.value"
              type="text"
              :placeholder="t('settings.appPathPlaceholder')"
              class="dv-in"
              @keydown.enter="ctx.addAppManual()"
            />
            <button type="button" class="dv-btn" :title="t('settings.browseTitle')" @click="ctx.browseFile()">
              <FolderOpen :size="13" />
            </button>
            <button
              type="button"
              class="dv-btn dv-btn--pri"
              :disabled="!ctx.newApp.value.trim()"
              @click="ctx.addAppManual()"
              v-text="t('settings.addApp')"
            />
          </div>

          <template v-else-if="ctx.splitTab.value === 'process'">
            <div class="dv-add">
              <input
                v-model="ctx.newProcess.value"
                type="text"
                :placeholder="t('settings.processPlaceholder')"
                class="dv-in"
                @keydown.enter="ctx.submitProcess()"
              />
              <button
                type="button"
                class="dv-btn dv-btn--pri"
                :disabled="!ctx.newProcess.value.trim()"
                @click="ctx.submitProcess()"
                v-text="t('settings.addProcess')"
              />
            </div>

            <ul v-if="vpn.settings.split_processes.length > 0" class="dv-ledger">
              <li v-for="name in vpn.settings.split_processes" :key="name" class="dv-lrow">
                <Cpu :size="12" class="dv-lico" aria-hidden="true" />
                <span class="dv-lval dv-mono" v-text="name" />
                <button type="button" class="dv-del" :title="t('settings.removeTitle')" @click="vpn.removeSplitProcess(name)">
                  <X :size="12" />
                </button>
              </li>
            </ul>

            <div class="dv-toolbar">
              <div class="dv-seg2" role="tablist">
                <button
                  type="button"
                  role="tab"
                  class="dv-seg2-btn"
                  :class="{ 'is-on': ctx.procSource.value === 'installed' }"
                  :aria-selected="ctx.procSource.value === 'installed'"
                  @click="ctx.setProcSource('installed')"
                >
                  <Package :size="12" />
                  <span v-text="t('settings.installedApps')" />
                </button>
                <button
                  type="button"
                  role="tab"
                  class="dv-seg2-btn"
                  :class="{ 'is-on': ctx.procSource.value === 'running' }"
                  :aria-selected="ctx.procSource.value === 'running'"
                  @click="ctx.setProcSource('running')"
                >
                  <Activity :size="12" />
                  <span v-text="t('settings.runningProcesses')" />
                </button>
              </div>

              <div class="dv-search">
                <Search :size="12" aria-hidden="true" />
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
                  class="dv-ref"
                  :disabled="ctx.loadingProcs.value || ctx.loadingRunning.value"
                  :title="t('settings.refreshTitle')"
                  @click="ctx.loadProcesses()"
                >
                  <Loader2 v-if="ctx.loadingProcs.value || ctx.loadingRunning.value" :size="12" class="spin" />
                  <RefreshCw v-else :size="12" />
                </button>
              </div>
            </div>

            <div class="dv-scroll">
              <template v-if="ctx.procSource.value === 'running'">
                <p v-if="ctx.loadingRunning.value && ctx.filteredRunning.value.length === 0" class="dv-empty" v-text="t('settings.loadingProcesses')" />
                <p v-else-if="ctx.filteredRunning.value.length === 0" class="dv-empty" v-text="t('settings.noRunningProcesses')" />
                <ul v-else class="dv-ledger">
                  <li
                    v-for="proc in ctx.filteredRunning.value"
                    :key="proc.path"
                    class="dv-lrow dv-lrow--pick"
                    :class="{ 'is-on': ctx.isBypassed(proc.path) }"
                    @click="ctx.toggleProcess(proc.path)"
                  >
                    <span class="dv-ico">
                      <img v-if="ctx.appIcons[proc.path]" :src="ctx.appIcons[proc.path]" alt="" loading="lazy" decoding="async" />
                      <span v-else v-text="proc.name.slice(0, 1).toUpperCase()" />
                    </span>
                    <span class="dv-lcol">
                      <span class="dv-lval" v-text="proc.name" />
                      <span class="dv-lpath" v-text="proc.path" />
                    </span>
                    <span class="dv-pid" v-text="proc.pid" />
                    <span class="dv-mark">
                      <Check v-if="ctx.isBypassed(proc.path)" :size="11" />
                      <Plus v-else :size="11" />
                    </span>
                  </li>
                </ul>
              </template>
              <template v-else>
                <p v-if="ctx.loadingProcs.value && ctx.filteredProcs.value.length === 0" class="dv-empty" v-text="t('settings.loadingProcesses')" />
                <p v-else-if="ctx.filteredProcs.value.length === 0" class="dv-empty" v-text="t('settings.noProcessesFound')" />
                <ul v-else class="dv-ledger">
                  <li
                    v-for="proc in ctx.filteredProcs.value"
                    :key="proc.path"
                    class="dv-lrow dv-lrow--pick"
                    :class="{ 'is-on': ctx.isBypassed(proc.path) }"
                    @click="ctx.toggleProcess(proc.path)"
                  >
                    <span class="dv-ico">
                      <img v-if="ctx.appIcons[proc.path]" :src="ctx.appIcons[proc.path]" alt="" loading="lazy" decoding="async" />
                      <span v-else v-text="proc.name.slice(0, 1).toUpperCase()" />
                    </span>
                    <span class="dv-lcol">
                      <span class="dv-lval" v-text="proc.name" />
                      <span class="dv-lpath" v-text="proc.path" />
                    </span>
                    <span class="dv-mark">
                      <Check v-if="ctx.isBypassed(proc.path)" :size="11" />
                      <Plus v-else :size="11" />
                    </span>
                  </li>
                </ul>
              </template>
            </div>
          </template>

          <template v-else-if="ctx.splitTab.value === 'games'">
            <div class="dv-toolbar">
              <p class="dv-blk-note dv-grow" v-text="t('settings.gamesScanDesc')" />
              <button
                type="button"
                class="dv-btn dv-btn--pri"
                :disabled="ctx.scanningGames.value"
                @click="ctx.scanGames()"
              >
                <Loader2 v-if="ctx.scanningGames.value" :size="12" class="spin" />
                <Gamepad2 v-else :size="12" />
                <span v-text="ctx.scanningGames.value ? t('settings.scanning') : t('settings.scanForGames')" />
              </button>
            </div>

            <template v-if="ctx.detectedGames.value.length > 0">
              <div class="dv-toolbar">
                <div class="dv-search">
                  <Search :size="12" aria-hidden="true" />
                  <input v-model="ctx.gameQuery.value" type="text" :placeholder="t('settings.gamesSearch')" />
                </div>
                <button type="button" class="dv-btn" @click="ctx.selectAllGames()" v-text="t('settings.gamesSelectAll')" />
                <button type="button" class="dv-btn" @click="ctx.selectedGameKeys.value.clear()" v-text="t('settings.gamesClearSel')" />
              </div>

              <p v-if="ctx.filteredGames.value.length === 0" class="dv-empty" v-text="t('settings.gamesNothingFound')" />
              <ul v-else class="dv-ledger dv-scroll">
                <li
                  v-for="game in ctx.filteredGames.value"
                  :key="game.key"
                  class="dv-lrow dv-lrow--pick"
                  :class="{ 'is-on': ctx.selectedGameKeys.value.has(game.key) }"
                  @click="ctx.toggleGameSelection(game.key)"
                >
                  <span class="dv-ico">
                    <img v-if="ctx.appIcons[game.exePaths[0]]" :src="ctx.appIcons[game.exePaths[0]]" alt="" loading="lazy" decoding="async" />
                    <Gamepad2 v-else :size="12" />
                  </span>
                  <span class="dv-lcol">
                    <span class="dv-lval" v-text="game.displayName" />
                    <span class="dv-lpath">{{ game.launcher }} / {{ t('settings.executables', { count: game.exePaths.length }) }}</span>
                  </span>
                  <span v-if="game.recommended" class="dv-rec" v-text="t('settings.gamesRecommended')" />
                  <span class="dv-mark">
                    <Check v-if="ctx.selectedGameKeys.value.has(game.key)" :size="11" />
                    <Plus v-else :size="11" />
                  </span>
                </li>
              </ul>

              <button
                type="button"
                class="dv-btn dv-btn--pri dv-btn--wide"
                :disabled="ctx.selectedGameKeys.value.size === 0"
                @click="ctx.addSelectedGames()"
                v-text="t('settings.addSelectedToBypass')"
              />
            </template>
          </template>

          <template v-else-if="ctx.splitTab.value === 'domains'">
            <div class="dv-add">
              <input
                v-model="ctx.newDomain.value"
                type="text"
                :placeholder="t('settings.domainPlaceholder')"
                class="dv-in"
                @keydown.enter="ctx.submitDomain()"
              />
              <button
                type="button"
                class="dv-btn dv-btn--pri"
                :disabled="!ctx.newDomain.value.trim()"
                @click="ctx.submitDomain()"
                v-text="t('settings.addDomain')"
              />
            </div>
            <p v-if="vpn.settings.split_domains.length === 0" class="dv-empty" v-text="t('settings.noDomains')" />
            <ul v-else class="dv-ledger">
              <li v-for="domain in vpn.settings.split_domains" :key="domain" class="dv-lrow">
                <Globe :size="12" class="dv-lico" aria-hidden="true" />
                <span class="dv-lval dv-mono" v-text="domain" />
                <button type="button" class="dv-del" :title="t('settings.removeTitle')" @click="vpn.removeSplitDomain(domain)">
                  <X :size="12" />
                </button>
              </li>
            </ul>
          </template>

          <template v-else-if="ctx.splitTab.value === 'ips'">
            <div class="dv-add">
              <input
                v-model="ctx.newIp.value"
                type="text"
                :placeholder="t('settings.ipPlaceholder')"
                class="dv-in"
                @keydown.enter="ctx.submitIp()"
              />
              <button
                type="button"
                class="dv-btn dv-btn--pri"
                :disabled="!ctx.newIp.value.trim()"
                @click="ctx.submitIp()"
                v-text="t('settings.addIp')"
              />
            </div>
            <p v-if="vpn.settings.split_ips.length === 0" class="dv-empty" v-text="t('settings.noIps')" />
            <ul v-else class="dv-ledger">
              <li v-for="cidr in vpn.settings.split_ips" :key="cidr" class="dv-lrow">
                <Network :size="12" class="dv-lico" aria-hidden="true" />
                <span class="dv-lval dv-mono" v-text="cidr" />
                <button type="button" class="dv-del" :title="t('settings.removeTitle')" @click="vpn.removeSplitIp(cidr)">
                  <X :size="12" />
                </button>
              </li>
            </ul>
          </template>
        </div>
      </section>

      <section class="dv-blk">
        <div class="dv-blk-head">
          <span class="dv-blk-tag">APPS</span>
          <span
            class="dv-blk-title"
            v-text="
              vpn.settings.bypass_apps.length > 0
                ? t('settings.bypassedApps', { count: vpn.settings.bypass_apps.length })
                : t('settings.stSplitBypassShort')
            "
          />
          <span class="dv-blk-meta">{{ vpn.settings.bypass_apps.length }}</span>
        </div>

        <ul v-if="vpn.settings.bypass_apps.length > 0" class="dv-ledger">
          <li v-for="app in vpn.settings.bypass_apps" :key="app" class="dv-lrow">
            <span class="dv-ico">
              <img v-if="ctx.appIcons[app]" :src="ctx.appIcons[app]" alt="" />
              <AppWindow v-else :size="12" />
            </span>
            <span class="dv-lcol">
              <span class="dv-lval" v-text="ctx.appDisplayName(app)" />
              <span class="dv-lpath" v-text="app" />
            </span>
            <button type="button" class="dv-del" :title="t('settings.removeTitle')" @click="ctx.removeApp(app)">
              <X :size="12" />
            </button>
          </li>
        </ul>
        <p v-else class="dv-empty" v-text="t('settings.noAppsConfigured')" />
      </section>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, type Component } from 'vue';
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
  X,
} from '../../lib/appIcons';
import { t } from '../../i18n';
import { useVpnStore } from '../../stores/vpn';
import type { AppSettings } from '../../types/vpn.d';
import type { SplitContext } from './MaterialSplitPane.vue';

const props = defineProps<{ ctx: SplitContext }>();
const vpn = useVpnStore();
const splitOn = computed(() => vpn.settings.split_mode !== 'off');

const modes: Array<{
  key: AppSettings['split_mode'];
  code: string;
  shortKey: string;
  labelKey: string;
  descKey: string;
  icon: Component;
}> = [
  { key: 'off', code: 'OFF', shortKey: 'settings.splitModeOff', labelKey: 'settings.splitModeOff', descKey: 'settings.splitModeOffDesc', icon: ShieldOff },
  { key: 'exclude', code: 'EXC', shortKey: 'settings.stSplitExcludeShort', labelKey: 'settings.splitModeExclude', descKey: 'settings.splitModeExcludeDesc', icon: Filter },
  { key: 'include', code: 'INC', shortKey: 'settings.stSplitIncludeShort', labelKey: 'settings.splitModeInclude', descKey: 'settings.splitModeIncludeDesc', icon: Crosshair },
  { key: 'smart', code: 'SMT', shortKey: 'settings.stSplitSmartShort', labelKey: 'settings.splitModeSmart', descKey: 'settings.splitModeSmartDesc', icon: Radar },
];

const activeMode = computed(() => modes.find((m) => m.key === vpn.settings.split_mode) ?? modes[0]);
const activePresetCount = computed(() => props.ctx.SPLIT_TEMPLATES.filter((tpl) => props.ctx.isTemplateOn(tpl.id)).length);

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

<style scoped>.dv-split {
  --step: steps(3, end);
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.dv-blk {
  display: flex;
  flex-direction: column;
  border-block: 1px solid #ffffff1a;
  overflow: hidden;
}

.dv-blk-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 8px;
  border-bottom: 1px solid #ffffff12;
  background: transparent;
}

.dv-blk-tag {
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.06em;
  padding: 2px 6px;
  border: 1px solid #caaaeb44;
  border-radius: 2px;
  background: #caaaeb12;
  color: var(--primary);
}

.dv-blk-title {
  flex: 1;
  font-size: 13px;
  font-weight: 500;
  color: var(--foreground);
}

.dv-blk-meta {
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--muted-foreground);
  font-variant-numeric: tabular-nums;
}

.dv-blk-note {
  margin: 0;
  padding: 10px 14px;
  font-size: 12px;
  line-height: 1.5;
  color: var(--muted-foreground);
}

.dv-grow { flex: 1; padding: 0; }

.dv-apply {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 14px;
  border: 1px solid #e3c8724d;
  border-radius: var(--r-lg);
  background: #e3c87212;
  font-size: 12px;
  color: #f4df9b;
}

.dv-apply-led {
  flex: none;
  width: 7px;
  height: 7px;
  background: #e3c872;
}

.dv-apply-text { flex: 1; }

.dv-apply-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 30px;
  padding: 0 13px;
  border: 1px solid #e3c872;
  border-radius: var(--r-xs);
  background: #e3c872;
  color: #1a1608;
  font-family: var(--font-mono);
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
}

.dv-modes {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 8px;
  padding-block: 10px;
}

.dv-mode {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 11px 12px;
  border: 1px solid #ffffff1a;
  border-radius: 6px;
  background: #19191e;
  color: var(--muted-foreground);
  text-align: left;
  cursor: pointer;
  transition: background 0.1s var(--step), color 0.1s var(--step);
}

.dv-mode:hover { background: #19191d; color: var(--foreground); }

.dv-mode.is-on {
  background: #352a41;
  color: #f2e3ff;
  border-color: var(--primary);
}

@container (max-width: 490px) {
  .dv-modes { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}

.dv-mode-top {
  display: flex;
  align-items: center;
  gap: 7px;
}

.dv-mode-led {
  width: 6px;
  height: 6px;
  background: #484852;
}

.dv-mode.is-on .dv-mode-led {
  background: var(--primary);
  box-shadow: 0 0 6px #caaaeb99;
}

.dv-mode-code {
  font-family: var(--font-mono);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.04em;
}

.dv-mode.is-on .dv-mode-code { color: var(--primary); }

.dv-mode-ico { margin-left: auto; opacity: 0.65; }
.dv-mode.is-on .dv-mode-ico { opacity: 1; color: var(--primary); }

.dv-mode-name {
  font-size: 12px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dv-mode-hint {
  display: flex;
  flex-direction: column;
  gap: 2px;
  margin: 0;
  padding: 11px 14px;
  font-size: 12px;
  line-height: 1.45;
  color: var(--muted-foreground);
}

.dv-mode-hint strong {
  font-weight: 500;
  color: var(--foreground);
}

.dv-off-note {
  padding: 18px 16px;
  border: 1px dashed #ffffff1c;
  border-radius: var(--r-lg);
  background: var(--surface-recessed);
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--muted-foreground);
  text-align: center;
}

.dv-tpls { display: flex; flex-direction: column; }

.dv-tpl { border-bottom: 1px solid #ffffff10; }
.dv-tpl:last-child { border-bottom: 0; }
.dv-tpl.is-on { background: #caaaeb08; box-shadow: inset 2px 0 0 var(--primary); }

.dv-tpl-row {
  display: flex;
  align-items: center;
  padding-right: 10px;
}

.dv-tpl-hit {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 11px 10px 11px 14px;
  border: 0;
  background: transparent;
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
}

.dv-tpl-box {
  flex: none;
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  border: 1px solid #4a4a55;
  border-radius: 2px;
  background: var(--surface-recessed);
  color: var(--primary-foreground);
}

.dv-tpl-box.is-on {
  border-color: var(--primary);
  background: var(--primary);
}

.dv-tpl-name {
  flex: 1;
  min-width: 0;
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dv-tpl-cnt {
  flex: none;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--muted-foreground);
}

.dv-tpl-help {
  flex: none;
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border: 1px solid transparent;
  border-radius: 3px;
  background: transparent;
  color: #7c7c86;
  cursor: pointer;
}

.dv-tpl-help:hover,
.dv-tpl-help.is-open {
  border-color: #ffffff1c;
  background: var(--surface-recessed);
  color: var(--primary);
}

.dv-tpl-detail {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 0 14px 12px 41px;
}

.dv-tpl-detail p { margin: 0; font-size: 12px; color: var(--muted-foreground); line-height: 1.45; }

.dv-tags { display: flex; flex-wrap: wrap; gap: 4px; max-height: 120px; overflow-y: auto; }
.dv-tag {
  padding: 2px 7px;
  border: 1px solid #ffffff16;
  border-radius: 2px;
  background: var(--surface-recessed);
  font-family: var(--font-mono);
  font-size: 10.5px;
  color: var(--muted-foreground);
}

.dv-stabs {
  display: flex;
  flex-wrap: wrap;
  gap: 1px;
  border-bottom: 1px solid #ffffff14;
  background: #ffffff10;
}

.dv-stab {
  flex: 1 1 auto;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 36px;
  padding: 0 12px;
  border: 0;
  border-radius: 0;
  background: var(--surface-recessed);
  color: var(--muted-foreground);
  font-family: var(--font-mono);
  font-size: 11.5px;
  cursor: pointer;
  white-space: nowrap;
  transition: background 0.1s var(--step), color 0.1s var(--step);
}

.dv-stab:hover { background: #16161a; color: var(--foreground); }

.dv-stab.is-on {
  background: var(--surface);
  color: var(--primary);
  box-shadow: inset 0 -2px 0 var(--primary);
}

.dv-stab em {
  font-style: normal;
  font-size: 10px;
  padding: 1px 5px;
  border-radius: 2px;
  background: #ffffff10;
  color: var(--foreground);
}

.dv-work {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px;
}

.dv-add,
.dv-toolbar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.dv-in {
  flex: 1 1 200px;
  min-width: 0;
  height: 32px !important;
  padding: 0 10px !important;
  border: 1px solid var(--border) !important;
  border-radius: var(--r-xs) !important;
  background: var(--surface-recessed) !important;
  color: var(--foreground) !important;
  font-family: var(--font-mono) !important;
  font-size: 12px !important;
  outline: none;
}

.dv-in:focus {
  border-color: var(--primary) !important;
  box-shadow: 0 0 0 2px #caaaeb22 !important;
}

.dv-btn,
.dv-cmd-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: 32px;
  padding: 0 12px;
  border: 1px solid var(--border);
  border-radius: var(--r-xs);
  background: var(--surface-muted);
  color: var(--foreground);
  font-family: var(--font-mono);
  font-size: 11.5px;
  cursor: pointer;
  white-space: nowrap;
}

.dv-cmd-btn { height: 26px; padding: 0 10px; font-size: 11px; }

.dv-btn:hover:not(:disabled),
.dv-cmd-btn:hover:not(:disabled) { border-color: #52525c; background: #26262b; }

.dv-btn--pri {
  border-color: var(--primary);
  background: var(--primary);
  color: var(--primary-foreground);
  font-weight: 600;
}

.dv-btn--pri:hover:not(:disabled) {
  border-color: var(--ember-soft);
  background: var(--ember-soft);
}

.dv-btn--wide { width: 100%; }
.dv-btn:disabled,
.dv-cmd-btn:disabled { opacity: 0.4; cursor: default; }

.dv-seg2 {
  display: inline-flex;
  border: 1px solid var(--border);
  border-radius: var(--r-xs);
  overflow: hidden;
}

.dv-seg2-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 30px;
  padding: 0 10px;
  border: 0;
  background: var(--surface-recessed);
  color: var(--muted-foreground);
  font-family: var(--font-mono);
  font-size: 11px;
  cursor: pointer;
}

.dv-seg2-btn.is-on {
  background: var(--surface-muted);
  color: var(--primary);
}

.dv-search {
  flex: 1 1 180px;
  display: flex;
  align-items: center;
  gap: 7px;
  height: 32px;
  padding: 0 6px 0 10px;
  border: 1px solid var(--border);
  border-radius: var(--r-xs);
  background: var(--surface-recessed);
  color: var(--muted-foreground);
}

.dv-search input {
  flex: 1;
  min-width: 0;
  height: 100% !important;
  border: 0 !important;
  background: transparent !important;
  color: var(--foreground) !important;
  font-family: var(--font-mono) !important;
  font-size: 11.5px !important;
  padding: 0 !important;
  box-shadow: none !important;
  outline: none;
}

.dv-ref {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border: 0;
  border-radius: 2px;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}

.dv-ref:hover { color: var(--foreground); background: #ffffff10; }

.dv-scroll { max-height: 230px; overflow-y: auto; }

.dv-ledger {
  list-style: none;
  margin: 0;
  padding: 0;
  border: 1px solid #ffffff12;
  border-radius: var(--r-sm);
  background: var(--surface-recessed);
  overflow: hidden;
}

.dv-blk > .dv-ledger {
  border: 0;
  border-radius: 0;
  background: transparent;
}

.dv-lrow {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  border-bottom: 1px solid #ffffff0e;
  font-size: 12.5px;
}

.dv-lrow:last-child { border-bottom: 0; }
.dv-lrow--pick { cursor: pointer; transition: background 0.1s var(--step); }
.dv-lrow--pick:hover { background: #ffffff07; }
.dv-lrow--pick.is-on { background: #caaaeb10; box-shadow: inset 2px 0 0 var(--primary); }

.dv-sq { flex: none; width: 7px; height: 7px; }
.dv-sq.is-ok { background: var(--success); }
.dv-sq.is-bad { background: var(--destructive); }
.dv-lico { flex: none; color: var(--muted-foreground); }

.dv-ico {
  flex: none;
  display: grid;
  place-items: center;
  width: 24px;
  height: 24px;
  border: 1px solid #ffffff14;
  border-radius: 3px;
  background: var(--surface);
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--muted-foreground);
  overflow: hidden;
}

.dv-ico img { width: 15px; height: 15px; object-fit: contain; }

.dv-lcol { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 1px; }
.dv-lval { flex: 1; min-width: 0; color: var(--foreground); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dv-lcol .dv-lval { flex: none; }
.dv-lpath { font-family: var(--font-mono); font-size: 10.5px; color: #7c7c86; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.dv-mono { font-family: var(--font-mono); font-size: 12px; }
.dv-pid,
.dv-ltag { font-family: var(--font-mono); font-size: 10.5px; color: #7c7c86; }

.dv-rec {
  padding: 1px 6px;
  border: 1px solid #7fd6a244;
  border-radius: 2px;
  background: #7fd6a214;
  color: var(--success);
  font-family: var(--font-mono);
  font-size: 10px;
}

.dv-mark,
.dv-del {
  flex: none;
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border: 1px solid #ffffff18;
  border-radius: 2px;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
}

.dv-lrow--pick.is-on .dv-mark {
  border-color: var(--primary);
  background: var(--primary);
  color: var(--primary-foreground);
}

.dv-del:hover {
  border-color: #ff5c6c55;
  background: #ff5c6c18;
  color: var(--destructive);
}

.dv-empty {
  margin: 0;
  padding: 14px;
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: #7a7a84;
  text-align: center;
}

@media (max-width: 620px) {
  .dv-modes { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
</style>
