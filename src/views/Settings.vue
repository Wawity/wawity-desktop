<template>
  <div class="page settings-page" :class="`settings-page--${uiStyle}`">
    <template v-if="uiStyle === 'wawity'">
      <div class="page-header">
        <h1 class="page-title" v-text="t('settings.title')" />
        <p class="page-sub" v-text="t('settings.subtitle')" />
      </div>

      <nav class="seg">
        <button
          v-for="tab in tabs"
          :key="tab.key"
          type="button"
          class="seg-btn"
          :class="{ 'seg-btn--active': activeTab === tab.key }"
          :title="t(tab.label)"
          @click="activeTab = tab.key"
        >
          <component :is="tab.icon" :size="15" />
          <span class="seg-label-wrap">
            <span class="seg-label" v-text="t(tab.label)" />
          </span>
        </button>
      </nav>
    </template>

    <MaterialSettingsTop
      v-else-if="uiStyle === 'material'"
      v-model="activeTab"
      :sections="sectionMeta"
    />

    <div class="settings-shell" :class="{ 'settings-shell--dev': uiStyle === 'developer' }">
      <DeveloperSettingsRail
        v-if="uiStyle === 'developer'"
        v-model="activeTab"
        :sections="sectionMeta"
      />

      <div class="settings-main">
        <DeveloperSectionHeader
          v-if="uiStyle === 'developer'"
          :section="currentSection"
        />

        <div ref="paneWrapRef" class="pane-wrap">
      <Transition name="pane" mode="out-in">
        <div :key="activeTab" class="pane">
          <div v-if="activeTab === 'security'" class="card">
            <div class="setting-row">
              <div class="row-left">
                <Network :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.dpiTitle')" />
                  <p class="row-desc" v-text="dpiHint" />
                </div>
              </div>
              <div class="seg seg--wrap">
                <button
                  v-for="mode in DPI_MODES"
                  :key="mode"
                  type="button"
                  :class="[
                    'seg-btn',
                    vpnStore.settings.dpi_profile === mode ? 'seg-btn--active' : '',
                  ]"
                  @click="setDpi(mode)"
                  v-text="dpiLabel(mode)"
                />
              </div>
            </div>

            <div
              ref="killSwitchRowRef"
              class="setting-row setting-row--danger"
              :class="{ 'setting-row--flash': flashTarget === 'killswitch' }"
            >
              <div class="row-left">
                <ShieldAlert :size="16" class="row-icon row-icon--danger" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.killSwitch')" />
                  <p class="row-desc" v-text="t('settings.killSwitchDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.kill_switch"
                :aria-label="t('settings.killSwitch')"
                :class="['toggle', vpnStore.settings.kill_switch ? 'toggle--accent' : '']"
                :disabled="killSwitchPending"
                @click="toggleKillSwitch"
              >
                <span
                  :class="['toggle-thumb', vpnStore.settings.kill_switch ? 'toggle-thumb--on' : '']"
                ><Check :size="13" /></span>
              </button>
            </div>

            <div
              ref="alwaysOnRowRef"
              class="setting-row setting-row--danger"
              :class="{ 'setting-row--flash': flashTarget === 'alwayson' }"
            >
              <div class="row-left">
                <Lock :size="16" class="row-icon row-icon--danger" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.alwaysOn')" />
                  <p class="row-desc" v-text="t('settings.alwaysOnDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.always_on"
                :aria-label="t('settings.alwaysOn')"
                :disabled="alwaysOnPending"
                :class="['toggle', vpnStore.settings.always_on ? 'toggle--accent' : '']"
                @click="toggleAlwaysOn"
              >
                <span
                  :class="['toggle-thumb', vpnStore.settings.always_on ? 'toggle-thumb--on' : '']"
                ><Check :size="13" /></span>
              </button>
            </div>

            <div
              class="setting-row"
              :class="{ 'setting-row--flash': flashTarget === 'guard' }"
            >
              <div class="row-left">
                <Server :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.guardTitle')" />
                  <p class="row-desc" v-text="t('settings.guardDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.guard_enabled"
                :aria-label="t('settings.guardTitle')"
                :disabled="guardPending"
                :class="['toggle', vpnStore.settings.guard_enabled ? 'toggle--accent' : '']"
                @click="toggleGuard"
              >
                <span
                  :class="['toggle-thumb', vpnStore.settings.guard_enabled ? 'toggle-thumb--on' : '']"
                ><Check :size="13" /></span>
              </button>
            </div>

            <div
              v-if="vpnStore.settings.guard_enabled"
              class="guard-note"
              v-text="t('settings.guardNote')"
            />

            <div class="app-protection-block">
              <button
                type="button"
                class="block-head block-head--toggle"
                :class="{ 'block-head--closed': !appProtectionOpen }"
                :aria-expanded="appProtectionOpen"
                :aria-controls="app-protection-body"
                @click="toggleAppProtection"
              >
                <div class="row-left">
                  <ShieldOff :size="16" class="row-icon row-icon--danger" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.appProtectionTitle')" />
                    <p class="row-desc" v-text="t('settings.appProtectionDesc')" />
                  </div>
                </div>
                <div class="row-right">
                  <span
                    v-if="blockedAppRows.length > 0"
                    class="block-count"
                    v-text="blockedAppRows.length"
                  />
                  <ChevronDown :size="16" class="block-caret" />
                </div>
              </button>

              <Transition name="nested-reveal">
                <div v-if="appProtectionOpen" id="app-protection-body" class="block-body">
                <ul v-if="blockedAppRows.length > 0" class="rule-list">
                  <li
                    v-for="row in blockedAppRows"
                    :key="row.path"
                    class="rule-item"
                  >
                    <span class="proc-ico">
                      <img
                        v-if="appIcons[row.path]"
                        :src="appIcons[row.path]"
                        alt=""
                        loading="lazy"
                        decoding="async"
                      />
                      <span v-else class="proc-ico-letter" v-text="row.name.slice(0, 1).toUpperCase()" />
                    </span>
                    <div class="proc-info">
                      <span class="proc-name" v-text="row.name" />
                      <span class="proc-path mono" v-text="row.path" />
                    </div>
                    <button
                      type="button"
                      class="bypass-remove"
                      :title="t('settings.removeTitle')"
                      @click="vpnStore.removeBlockedApp(row.path)"
                    >
                      <X :size="13" />
                    </button>
                  </li>
                </ul>
                <p v-else class="proc-hint" v-text="t('settings.appProtectionEmpty')" />

                <div class="process-search">
                  <Search :size="13" class="proc-search-icon" />
                  <input
                    v-model="protectQuery"
                    type="text"
                    :placeholder="t('settings.appProtectionSearch')"
                    class="proc-search-input"
                  />
                  <button
                    type="button"
                    class="proc-refresh-btn"
                    :disabled="loadingRunning"
                    :title="t('settings.refreshTitle')"
                    @click="loadRunningProcesses"
                  >
                    <Loader2 v-if="loadingRunning" :size="13" class="spin" />
                    <RefreshCw v-else :size="13" />
                  </button>
                </div>

                <div class="proc-list-wrap">
                  <p
                    v-if="loadingRunning && protectCandidates.length === 0"
                    class="proc-hint"
                    v-text="t('settings.loadingProcesses')"
                  />
                  <p
                    v-else-if="protectCandidates.length === 0"
                    class="proc-hint"
                    v-text="t('settings.appProtectionNone')"
                  />
                  <ul v-else class="proc-list">
                    <li
                      v-for="proc in protectCandidates"
                      :key="proc.path"
                      class="proc-row"
                      :class="{ 'proc-row--added': blockedSet.has(proc.path) }"
                      @click="toggleBlockedApp(proc.path)"
                    >
                      <span class="proc-ico">
                        <img
                          v-if="appIcons[proc.path]"
                          :src="appIcons[proc.path]"
                          alt=""
                          loading="lazy"
                          decoding="async"
                        />
                        <span v-else class="proc-ico-letter" v-text="proc.name.slice(0, 1).toUpperCase()" />
                      </span>
                      <div class="proc-info">
                        <span class="proc-name" v-text="proc.name" />
                        <span class="proc-path mono" v-text="proc.path" />
                      </div>
                      <div class="proc-check" :class="{ 'proc-check--on': blockedSet.has(proc.path) }">
                        <Check v-if="blockedSet.has(proc.path)" :size="12" />
                        <Plus v-else :size="12" />
                      </div>
                    </li>
                  </ul>
                </div>
              </div>
              </Transition>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Atom :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.quantum')" />
                  <p class="row-desc" v-text="t('settings.quantumDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="quantumResistant"
                :aria-label="t('settings.quantum')"
                :class="['toggle', quantumResistant ? 'toggle--on' : '']"
                @click="quantumResistant = !quantumResistant"
              >
                <span :class="['toggle-thumb', quantumResistant ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Lock :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.strictRoute')" />
                  <p class="row-desc" v-text="t('settings.strictRouteDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="strictRoute"
                :aria-label="t('settings.strictRoute')"
                :class="['toggle', strictRoute ? 'toggle--on' : '']"
                @click="strictRoute = !strictRoute"
              >
                <span :class="['toggle-thumb', strictRoute ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Wifi :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.dnsLeakGuard')" />
                  <p class="row-desc" v-text="t('settings.dnsLeakGuardDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="dnsLeakGuard"
                :aria-label="t('settings.dnsLeakGuard')"
                :class="['toggle', dnsLeakGuard ? 'toggle--on' : '']"
                @click="dnsLeakGuard = !dnsLeakGuard"
              >
                <span :class="['toggle-thumb', dnsLeakGuard ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <RefreshCw :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.tunnelOwnTraffic')" />
                  <p class="row-desc" v-text="t('settings.tunnelOwnTrafficDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="tunnelOwnTraffic"
                :aria-label="t('settings.tunnelOwnTraffic')"
                :class="['toggle', tunnelOwnTraffic ? 'toggle--on' : '']"
                @click="tunnelOwnTraffic = !tunnelOwnTraffic"
              >
                <span :class="['toggle-thumb', tunnelOwnTraffic ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <ShieldAlert :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.insecureTls')" />
                  <p class="row-desc" v-text="t('settings.insecureTlsDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="allowInsecureTls"
                :aria-label="t('settings.insecureTls')"
                :class="['toggle', allowInsecureTls ? 'toggle--on' : '']"
                @click="allowInsecureTls = !allowInsecureTls"
              >
                <span :class="['toggle-thumb', allowInsecureTls ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Globe2 :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.bootstrapDns')" />
                  <p class="row-desc" v-text="t('settings.bootstrapDnsDesc')" />
                </div>
              </div>
              <div class="boot-seg">
                <button
                  v-for="opt in bootstrapOptions"
                  :key="opt"
                  type="button"
                  class="seg-btn boot-pill-btn"
                  :class="vpnStore.settings.bootstrap_dns === opt ? 'seg-btn--active' : ''"
                  @click="setBootstrapDns(opt)"
                  v-text="opt"
                />
              </div>
            </div>

            <div class="setting-row setting-row--dns" :class="{ 'setting-row--menu-open': dnsDdOpen }">
              <div class="row-left">
                <Globe2 :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.dnsRemote')" />
                  <p class="row-desc" v-text="t('settings.dnsRemoteDesc')" />
                </div>
              </div>
              <div ref="dnsDdRef" class="dns-dd">
                <button
                  type="button"
                  class="dns-dd-btn"
                  :aria-expanded="dnsDdOpen"
                  :aria-label="t('settings.dnsRemote')"
                  @click="dnsDdOpen = !dnsDdOpen"
                >
                  <span
                    :class="['dns-dd-dot', { 'dns-dd-dot--custom': activeDnsKeyRef === 'custom' }]"
                    aria-hidden="true"
                  />
                  <span class="dns-dd-label" v-text="dnsActiveLabel" />
                  <ChevronDown :size="14" class="dns-dd-caret" />
                </button>
                <Transition name="dns-dd">
                  <div v-if="dnsDdOpen" class="dns-dd-menu" role="listbox">
                    <button
                      v-for="preset in DNS_PRESETS"
                      :key="preset.key"
                      type="button"
                      role="option"
                      :aria-selected="activeDnsKeyRef === preset.key"
                      class="dns-dd-item"
                      :class="{ 'dns-dd-item--active': activeDnsKeyRef === preset.key }"
                      @click="setDnsPreset(preset.key); dnsDdOpen = false"
                    >
                      <span class="dns-dd-dot" aria-hidden="true" />
                      <span class="dns-dd-item-label" v-text="t(preset.labelKey)" />
                      <span class="dns-dd-check" :class="{ on: activeDnsKeyRef === preset.key }" aria-hidden="true" />
                    </button>
                    <div class="dns-dd-custom">
                      <button
                        type="button"
                        role="option"
                        class="dns-dd-item"
                        :class="{ 'dns-dd-item--active': activeDnsKeyRef === 'custom' }"
                        @click="openCustomDns()"
                      >
                        <span class="dns-dd-dot dns-dd-dot--custom" aria-hidden="true" />
                        <span class="dns-dd-item-label" v-text="t('settings.dnsPresetCustom')" />
                        <span class="dns-dd-check" :class="{ on: activeDnsKeyRef === 'custom' }" aria-hidden="true" />
                      </button>
                      <div class="dns-dd-field">
                        <input
                          :value="vpnStore.settings.dns_custom_doh"
                          type="text"
                          placeholder="https://…/dns-query"
                          spellcheck="false"
                          class="app-input dns-custom-input mono"
                          :aria-label="t('settings.dnsCustom')"
                          @change="
                            commitCustomDoh(($event.target as HTMLInputElement).value);
                            if (!(vpnStore.settings.dns_custom_doh ?? '').trim()) dnsDdOpen = false
                          "
                        />
                        <button
                          v-if="(vpnStore.settings.dns_custom_doh ?? '').trim()"
                          type="button"
                          class="dns-reset-btn"
                          :aria-label="t('settings.dnsCustomReset')"
                          @click.stop="resetCustomDoh()"
                        >
                          <X :size="13" />
                        </button>
                      </div>
                    </div>
                  </div>
                </Transition>
              </div>
            </div>
          </div>

          <div v-else-if="activeTab === 'connection'" class="card">
            <div class="setting-row">
              <div class="row-left">
                <Wand2 :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.smartConnect')" />
                  <p class="row-desc" v-text="t('settings.smartConnectDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.smart_connect"
                :aria-label="t('settings.smartConnect')"
                :class="['toggle', vpnStore.settings.smart_connect ? 'toggle--on' : '']"
                @click="
                  vpnStore.updateSettings({ smart_connect: !vpnStore.settings.smart_connect })
                "
              >
                <span
                  :class="[
                    'toggle-thumb',
                    vpnStore.settings.smart_connect ? 'toggle-thumb--on' : '',
                  ]"
                ><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Network :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.failover')" />
                  <p class="row-desc" v-text="t('settings.failoverDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.failover_enabled"
                :aria-label="t('settings.failover')"
                :class="['toggle', vpnStore.settings.failover_enabled ? 'toggle--on' : '']"
                @click="
                  vpnStore.updateSettings({ failover_enabled: !vpnStore.settings.failover_enabled })
                "
              >
                <span
                  :class="[
                    'toggle-thumb',
                    vpnStore.settings.failover_enabled ? 'toggle-thumb--on' : '',
                  ]"
                ><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="nested-reveal">
              <div v-if="vpnStore.settings.failover_enabled" class="chain-box">
                <div class="chain-head">
                  <button
                    type="button"
                    class="chain-cal"
                    :disabled="vpnStore.calibrating"
                    @click="vpnStore.calibrateFailover()"
                  >
                    <Wand2 :size="13" />
                    <span
                      v-text="
                        vpnStore.calibrating
                          ? t('settings.failoverCalibrating')
                          : t('settings.failoverCalibrate')
                      "
                    />
                  </button>
                  <label class="chain-retry">
                    <span v-text="t('settings.failoverRetries')" />
                    <input
                      type="number"
                      min="0"
                      max="5"
                      :value="vpnStore.settings.failover_retries"
                      @change="onRetries"
                    />
                  </label>
                </div>

                <p
                  v-if="!vpnStore.failoverServers.length"
                  class="chain-empty"
                  v-text="t('settings.failoverEmpty')"
                />

                <div v-for="(srv, idx) in vpnStore.failoverServers" :key="srv.id" class="chain-row">
                  <span
                    class="chain-idx"
                    v-text="
                      idx === 0
                        ? t('settings.failoverPrimary')
                        : t('settings.failoverBackup') + ' ' + idx
                    "
                  />
                  <span class="chain-name" v-text="srv.name" />
                  <button
                    type="button"
                    class="chain-btn"
                    @click="vpnStore.moveFailoverEntry(srv.id, -1)"
                  >
                    &#8593;
                  </button>
                  <button
                    type="button"
                    class="chain-btn"
                    @click="vpnStore.moveFailoverEntry(srv.id, 1)"
                  >
                    &#8595;
                  </button>
                  <button
                    type="button"
                    class="chain-btn chain-btn--kill"
                    @click="vpnStore.removeFailoverEntry(srv.id)"
                  >
                    &#215;
                  </button>
                </div>
              </div>
            </Transition>

            <div class="setting-row">
              <div class="row-left">
                <Power :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.startOnBoot')" />
                  <p class="row-desc" v-text="t('settings.startOnBootDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.start_on_boot"
                :aria-label="t('settings.startOnBoot')"
                :disabled="startOnBootPending"
                :class="['toggle', vpnStore.settings.start_on_boot ? 'toggle--on' : '']"
                @click="toggleStartOnBoot"
              >
                <span
                  :class="[
                    'toggle-thumb',
                    vpnStore.settings.start_on_boot ? 'toggle-thumb--on' : '',
                  ]"
                ><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="nested-reveal">
              <div v-if="vpnStore.settings.start_on_boot" class="nested-setting-row">
                <div class="row-left">
                  <Rocket :size="15" class="row-icon row-icon--nested" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.autoConnect')" />
                    <p class="row-desc" v-text="t('settings.autoConnectDesc')" />
                  </div>
                </div>
                <button
                  type="button"
                  role="switch"
                  :aria-checked="autoConnect"
                  :aria-label="t('settings.autoConnect')"
                  :class="['toggle', autoConnect ? 'toggle--on' : '']"
                  @click="autoConnect = !autoConnect"
                >
                  <span :class="['toggle-thumb', autoConnect ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
                </button>
              </div>
            </Transition>

            <div class="setting-row">
              <div class="row-left">
                <Wifi :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.lanAccess')" />
                  <p class="row-desc" v-text="t('settings.lanAccessDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="lanAccess"
                :aria-label="t('settings.lanAccess')"
                :class="['toggle', lanAccess ? 'toggle--on' : '']"
                @click="lanAccess = !lanAccess"
              >
                <span :class="['toggle-thumb', lanAccess ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Timer :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.autoPing')" />
                  <p class="row-desc" v-text="t('settings.autoPingDesc')" />
                </div>
              </div>
              <select
                v-model.number="autoPingMinutes"
                class="row-select"
                :aria-label="t('settings.autoPing')"
              >
                <option :value="0" v-text="t('settings.autoPingOff')" />
                <option
                  v-for="span in AUTO_PING_CHOICES"
                  :key="span"
                  :value="span"
                  v-text="t('settings.autoPingEvery', { count: span })"
                />
              </select>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Timer :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('autoOff.title')" />
                  <p
                    class="row-desc"
                    v-text="vpnStore.autoOffArmed ? autoOffStatus : t('autoOff.subtitle')"
                  />
                </div>
              </div>
              <div class="autooff-modes">
                <button
                  v-for="mode in AUTO_OFF_MODES"
                  :key="mode"
                  type="button"
                  class="autooff-mode-btn"
                  :class="{ 'autooff-mode-btn--active': autoOffMode === mode }"
                  @click="chooseAutoOffMode(mode)"
                  v-text="t(`autoOff.${mode === 'off' ? 'none' : mode}`)"
                />
              </div>
            </div>

            <Transition name="nested-reveal" mode="out-in">
              <div v-if="autoOffMode === 'timer'" key="autooff-timer" class="autooff-panel">
                <div class="autooff-presets">
                  <button
                    v-for="span in AUTO_OFF_CHOICES"
                    :key="span"
                    type="button"
                    class="autooff-preset"
                    :class="{
                      'autooff-preset--active':
                        autoOffMinutes === span && vpnStore.autoOff.mode === 'timer',
                    }"
                    @click="armAutoOffMinutes(span)"
                    v-text="autoOffPresetLabel(span)"
                  />
                </div>
                <div class="autooff-line">
                  <input
                    v-model.number="autoOffMinutes"
                    class="autooff-input mono"
                    type="number"
                    min="1"
                    max="10080"
                    :placeholder="t('autoOff.custom')"
                  />
                  <button
                    type="button"
                    class="autooff-apply"
                    @click="armCustomAutoOff"
                    v-text="t('autoOff.apply')"
                  />
                </div>
              </div>

              <div
                v-else-if="autoOffMode === 'process'"
                key="autooff-process"
                class="autooff-panel"
              >
                <div class="autooff-line">
                  <select
                    v-model="autoOffProcess"
                    class="row-select autooff-app-select"
                    :disabled="loadingProcs"
                  >
                    <option
                      value=""
                      disabled
                      v-text="loadingProcs ? t('autoOff.loadingApps') : t('autoOff.chooseApp')"
                    />
                    <option
                      v-if="autoOffProcess && !processes.some((app) => app.path === autoOffProcess)"
                      :value="autoOffProcess"
                      v-text="appDisplayName(autoOffProcess)"
                    />
                    <option
                      v-for="app in processes"
                      :key="app.path"
                      :value="app.path"
                      v-text="app.name || appDisplayName(app.path)"
                    />
                  </select>
                  <button
                    type="button"
                    class="autooff-refresh"
                    :disabled="loadingProcs"
                    :title="t('autoOff.refreshApps')"
                    @click="loadProcesses"
                  >
                    <Loader2 v-if="loadingProcs" :size="13" class="spin" />
                    <RefreshCw v-else :size="13" />
                  </button>
                  <button
                    type="button"
                    class="autooff-apply"
                    :disabled="!autoOffProcess || loadingProcs"
                    @click="armProcessAutoOff"
                    v-text="t('autoOff.apply')"
                  />
                </div>
              </div>
            </Transition>

            <Transition name="nested-reveal">
              <div v-if="vpnStore.autoOffArmed" class="autooff-active">
                <span class="autooff-active-dot" aria-hidden="true" />
                <span class="autooff-active-text" v-text="autoOffStatus" />
                <button
                  type="button"
                  class="autooff-cancel"
                  @click="disableAutoOff"
                  v-text="t('autoOff.disarm')"
                />
              </div>
            </Transition>

            <div
              ref="multihopRowRef"
              class="setting-row"
              :class="{ 'setting-row--flash': flashTarget === 'multihop' }"
            >
              <div class="row-left">
                <Shuffle :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.multihop')" />
                  <p class="row-desc" v-text="t('settings.multihopDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="multihopEnabled"
                :aria-label="t('settings.multihop')"
                :class="['toggle', multihopEnabled ? 'toggle--on' : '']"
                @click="multihopEnabled = !multihopEnabled"
              >
                <span :class="['toggle-thumb', multihopEnabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Keyboard :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.hotkeys')" />
                  <p class="row-desc" v-text="t('settings.hotkeysDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="hotkeysEnabled"
                :aria-label="t('settings.hotkeys')"
                :class="['toggle', hotkeysEnabled ? 'toggle--on' : '']"
                @click="hotkeysEnabled = !hotkeysEnabled"
              >
                <span :class="['toggle-thumb', hotkeysEnabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="nested-reveal">
              <div v-if="hotkeysEnabled" class="nested-setting-row">
                <div class="row-left">
                  <Zap :size="15" class="row-icon row-icon--nested" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.hotkeyToggle')" />
                    <p class="row-desc" v-text="t('settings.hotkeyToggleDesc')" />
                  </div>
                </div>
                <button
                  type="button"
                  class="hotkey-btn"
                  :class="{ 'hotkey-btn--recording': recordingTarget === 'toggle' }"
                  @click="startHotkeyCapture($event, 'toggle')"
                  @keydown="captureHotkey"
                  @blur="stopHotkeyCapture"
                >
                  <span
                    class="mono"
                    v-text="recordingTarget === 'toggle' ? t('settings.hotkeyPress') : hotkeyLabel"
                  />
                </button>
              </div>
            </Transition>

            <Transition name="nested-reveal">
              <div v-if="hotkeysEnabled" class="nested-setting-row">
                <div class="row-left">
                  <ShieldAlert :size="15" class="row-icon row-icon--nested row-icon--danger" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.hotkeyPanic')" />
                    <p class="row-desc" v-text="t('settings.hotkeyPanicDesc')" />
                  </div>
                </div>
                <button
                  type="button"
                  class="hotkey-btn"
                  :class="{ 'hotkey-btn--recording': recordingTarget === 'panic' }"
                  @click="startHotkeyCapture($event, 'panic')"
                  @keydown="captureHotkey"
                  @blur="stopHotkeyCapture"
                >
                  <span
                    class="mono"
                    v-text="recordingTarget === 'panic' ? t('settings.hotkeyPress') : panicLabel"
                  />
                </button>
              </div>
            </Transition>

            <div class="setting-row overlay-setting-row">
              <div class="row-left">
                <Orbit :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.overlayTitle')" />
                  <p class="row-desc" v-text="t('settings.overlayDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="overlayEnabled"
                :aria-label="t('settings.overlayTitle')"
                :class="['toggle', overlayEnabled ? 'toggle--on' : '']"
                @click="overlayEnabled = !overlayEnabled"
              >
                <span :class="['toggle-thumb', overlayEnabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="nested-reveal">
              <div v-if="overlayEnabled" class="overlay-settings">
                <div class="nested-setting-row overlay-scope-row">
                  <div class="row-left">
                    <Crosshair :size="15" class="row-icon row-icon--nested" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.overlayScopeTitle')" />
                      <p class="row-desc" v-text="t('settings.overlayScopeDesc')" />
                    </div>
                  </div>
                  <div class="overlay-scope-options" role="group" :aria-label="t('settings.overlayScopeTitle')">
                    <button
                      type="button"
                      class="overlay-scope-btn"
                      :class="{ 'overlay-scope-btn--active': vpnStore.settings.overlay_scope === 'global' }"
                      @click="setOverlayScope('global')"
                      v-text="t('settings.overlayEverywhere')"
                    />
                    <button
                      type="button"
                      class="overlay-scope-btn"
                      :class="{ 'overlay-scope-btn--active': vpnStore.settings.overlay_scope === 'process' }"
                      @click="setOverlayScope('process')"
                      v-text="t('settings.overlayWindow')"
                    />
                  </div>
                </div>

                <div v-if="vpnStore.settings.overlay_scope === 'process'" class="nested-setting-row overlay-process-row">
                  <div class="row-left">
                    <AppWindow :size="15" class="row-icon row-icon--nested" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.overlayProcessTitle')" />
                      <p class="row-desc" v-text="t('settings.overlayProcessDesc')" />
                    </div>
                  </div>
                  <div class="overlay-process-control">
                    <select
                      class="row-select overlay-process-select"
                      :value="vpnStore.settings.overlay_process"
                      :disabled="loadingRunning"
                      :aria-label="t('settings.overlayProcessTitle')"
                      @change="setOverlayProcess(($event.target as HTMLSelectElement).value)"
                    >
                      <option v-if="!vpnStore.settings.overlay_process" value="" disabled v-text="loadingRunning ? t('settings.loadingProcesses') : t('settings.overlayChooseProcess')" />
                      <option
                        v-if="vpnStore.settings.overlay_process && !runningProcs.some((proc) => proc.path === vpnStore.settings.overlay_process)"
                        :value="vpnStore.settings.overlay_process"
                        v-text="appDisplayName(vpnStore.settings.overlay_process)"
                      />
                      <option v-for="proc in runningProcs" :key="proc.path" :value="proc.path" v-text="proc.name || appDisplayName(proc.path)" />
                    </select>
                    <button
                      type="button"
                      class="autooff-refresh"
                      :disabled="loadingRunning"
                      :title="t('settings.refreshTitle')"
                      @click="loadRunningProcesses"
                    >
                      <Loader2 v-if="loadingRunning" :size="13" class="spin" />
                      <RefreshCw v-else :size="13" />
                    </button>
                  </div>
                </div>

                <div class="nested-setting-row overlay-hotkey-row">
                  <div class="row-left">
                    <Keyboard :size="15" class="row-icon row-icon--nested" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.overlayHotkeyTitle')" />
                      <p class="row-desc" v-text="t('settings.overlayHotkeyDesc')" />
                    </div>
                  </div>
                  <button
                    type="button"
                    class="hotkey-btn"
                    :class="{ 'hotkey-btn--recording': recordingTarget === 'overlay' }"
                    @click="startHotkeyCapture($event, 'overlay')"
                    @keydown="captureHotkey"
                    @blur="stopHotkeyCapture"
                  >
                    <span
                      class="mono"
                      v-text="recordingTarget === 'overlay' ? t('settings.hotkeyPress') : overlayHotkeyLabel"
                    />
                  </button>
                </div>
              </div>
            </Transition>
          </div>

          <div v-else-if="activeTab === 'privacy'" class="card">
            <div class="setting-row" :class="{ 'setting-row--flash': vpnStore.captureActive }">
              <div class="row-left">
                <Radar :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title">
                    <span v-text="t('settings.streamerTitle')" />
                    <span
                      v-if="vpnStore.captureActive"
                      class="tl-badge tl-badge--on"
                      v-text="t('settings.streamerActive')"
                    />
                  </p>
                  <p class="row-desc" v-text="t('settings.streamerDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="streamerMode"
                :aria-label="t('settings.streamerTitle')"
                :class="['toggle', streamerMode ? 'toggle--on' : '']"
                @click="streamerMode = !streamerMode"
              >
                <span :class="['toggle-thumb', streamerMode ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Globe2 :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.blockTrackers')" />
                  <p class="row-desc" v-text="t('settings.blockTrackersDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="blockTrackers"
                :aria-label="t('settings.blockTrackers')"
                :class="['toggle', blockTrackers ? 'toggle--on' : '']"
                @click="blockTrackers = !blockTrackers"
              >
                <span :class="['toggle-thumb', blockTrackers ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <MapPin :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.onlineGeo')" />
                  <p class="row-desc" v-text="t('settings.onlineGeoDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="onlineGeo"
                :aria-label="t('settings.onlineGeo')"
                :class="['toggle', onlineGeo ? 'toggle--on' : '']"
                @click="onlineGeo = !onlineGeo"
              >
                <span :class="['toggle-thumb', onlineGeo ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Bell :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.notifications')" />
                  <p class="row-desc" v-text="t('settings.notificationsDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="notificationsEnabled"
                :aria-label="t('settings.notifications')"
                :class="['toggle', notificationsEnabled ? 'toggle--on' : '']"
                @click="notificationsEnabled = !notificationsEnabled"
              >
                <span :class="['toggle-thumb', notificationsEnabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div
              ref="telemetryRowRef"
              class="setting-row"
              :class="{ 'setting-row--danger': vpnStore.settings.telemetry }"
            >
              <div class="row-left">
                <Activity :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title">
                    <span v-text="t('settings.telemetry')" />
                    <span
                      v-if="vpnStore.settings.telemetry"
                      class="tl-badge tl-badge--on"
                      v-text="t('settings.telemetryBadgeOn')"
                    />
                    <span
                      v-else
                      class="tl-badge"
                      v-text="t('settings.telemetryBadgeOff')"
                    />
                  </p>
                  <p class="row-desc" v-text="t('settings.telemetryDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="vpnStore.settings.telemetry"
                :aria-label="t('settings.telemetry')"
                :class="['toggle', vpnStore.settings.telemetry ? 'toggle--on' : '']"
                @click="vpnStore.toggleTelemetry()"
              >
                <span
                  :class="['toggle-thumb', vpnStore.settings.telemetry ? 'toggle-thumb--on' : '']"
                ><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="nested-reveal">
              <div v-if="telemetryDetailsOpen" class="nested-setting-row telemetry-details">
                <ul class="tm-list">
                  <li v-text="t('settings.tmYes1')" />
                  <li v-text="t('settings.tmYes2')" />
                  <li v-text="t('settings.tmYes3')" />
                </ul>
                <ul class="tm-list tm-list--never">
                  <li v-for="item in TM_NEVER" :key="item" v-text="t(item)" />
                </ul>
                <pre class="tm-payload mono">{{ TELEMETRY_SAMPLE }}</pre>
                <p class="row-desc tm-note" v-text="t('settings.tmNote')" />
              </div>
            </Transition>

            <button type="button" class="telemetry-details-btn" @click="telemetryDetailsOpen = !telemetryDetailsOpen">
              <component :is="telemetryDetailsOpen ? ArrowUp : ArrowDown" :size="13" />
              <span v-text="telemetryDetailsOpen ? t('settings.hideTmDetails') : t('settings.showTmDetails')" />
            </button>

            <div class="setting-row">
              <div class="row-left">
                <Cpu :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.deviceId')" />
                  <p class="row-desc" v-text="t('settings.deviceIdDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="hwidEnabled"
                :aria-label="t('settings.deviceId')"
                :class="['toggle', hwidEnabled ? 'toggle--on' : '']"
                @click="hwidEnabled = !hwidEnabled"
              >
                <span :class="['toggle-thumb', hwidEnabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div v-if="hwidEnabled" data-sensitive class="hwid-panel">
              <span class="hwid-label" v-text="t('settings.deviceIdField')" />
              <div class="hwid-line">
                <code class="hwid-value" :title="hwidValue">{{ hwidShort }}</code>
                <div class="hwid-actions">
                  <button type="button" class="hwid-btn" :disabled="!hwidValue" @click="copyHwid">
                    <Check v-if="hwidCopied" :size="14" />
                    <span
                      v-text="hwidCopied ? t('settings.deviceIdCopied') : t('settings.deviceIdCopy')"
                    />
                  </button>
                  <button type="button" class="hwid-btn" @click="resetHwid">
                    <RotateCcw :size="14" />
                    <span v-text="t('settings.deviceIdReset')" />
                  </button>
                </div>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Gamepad2 :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.discordRpc')" />
                  <p class="row-desc" v-text="t('settings.discordRpcDesc')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="discordRpc"
                :aria-label="t('settings.discordRpc')"
                :class="['toggle', discordRpc ? 'toggle--on' : '']"
                @click="discordRpc = !discordRpc"
              >
                <span :class="['toggle-thumb', discordRpc ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <Transition name="rpc-fold">
              <div v-if="discordRpc" class="rpc-sub">
                <div class="setting-row">
                  <div class="row-left">
                    <MapPin :size="16" class="row-icon" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.discordRpcServer')" />
                      <p class="row-desc" v-text="t('settings.discordRpcServerDesc')" />
                    </div>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    :aria-checked="discordRpcShowServer"
                    :aria-label="t('settings.discordRpcServer')"
                    :class="['toggle', discordRpcShowServer ? 'toggle--on' : '']"
                    @click="discordRpcShowServer = !discordRpcShowServer"
                  >
                    <span
                      :class="['toggle-thumb', discordRpcShowServer ? 'toggle-thumb--on' : '']"
                    ><Check :size="13" /></span>
                  </button>
                </div>

                <div class="setting-row">
                  <div class="row-left">
                    <Layers :size="16" class="row-icon" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.discordRpcSub')" />
                      <p class="row-desc" v-text="t('settings.discordRpcSubDesc')" />
                    </div>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    :aria-checked="discordRpcShowSub"
                    :aria-label="t('settings.discordRpcSub')"
                    :class="['toggle', discordRpcShowSub ? 'toggle--on' : '']"
                    @click="discordRpcShowSub = !discordRpcShowSub"
                  >
                    <span :class="['toggle-thumb', discordRpcShowSub ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
                  </button>
                </div>

                <div class="setting-row">
                  <div class="row-left">
                    <Globe2 :size="16" class="row-icon" />
                    <div class="row-text">
                      <p class="row-title" v-text="t('settings.discordRpcCountry')" />
                      <p class="row-desc" v-text="t('settings.discordRpcCountryDesc')" />
                    </div>
                  </div>
                  <button
                    type="button"
                    role="switch"
                    :aria-checked="discordRpcShowCountry"
                    :aria-label="t('settings.discordRpcCountry')"
                    :class="['toggle', discordRpcShowCountry ? 'toggle--on' : '']"
                    @click="discordRpcShowCountry = !discordRpcShowCountry"
                  >
                    <span :class="['toggle-thumb', discordRpcShowCountry ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
                  </button>
                </div>
              </div>
            </Transition>
          </div>

          <div v-else-if="activeTab === 'appearance'" class="card">

            <div class="setting-row">
              <div class="row-left">
                <Sparkles :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.uiStyle')" />
                  <p class="row-desc" v-text="t('settings.uiStyleDesc')" />
                </div>
              </div>
              <div class="pill-group">
                <button
                  v-for="style in UI_STYLES"
                  :key="style"
                  type="button"
                  :class="['pill-btn', { 'pill-btn--active': vpnStore.settings.ui_style === style }]"
                  @click="setUiStyle(style)"
                  v-text="t(`settings.uiStyle${style.charAt(0).toUpperCase() + style.slice(1)}`)"
                ></button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <PanelLeft :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.sidebarStyle')" />
                  <p class="row-desc" v-text="sidebarStyleDesc" />
                </div>
              </div>
              <div class="pill-group">
                <button
                  type="button"
                  :disabled="!wawityOnly"
                  :class="['pill-btn', { 'pill-btn--active': vpnStore.settings.sidebar_style === 'basic' }]"
                  @click="setSidebarStyle('basic')"
                  v-text="t('settings.sidebarBasic')"
                ></button>
                <button
                  type="button"
                  :disabled="!wawityOnly"
                  :class="['pill-btn', { 'pill-btn--active': vpnStore.settings.sidebar_style === 'compact' }]"
                  @click="setSidebarStyle('compact')"
                  v-text="t('settings.sidebarCompact')"
                ></button>
                <button
                  type="button"
                  :disabled="!wawityOnly"
                  :class="['pill-btn', { 'pill-btn--active': vpnStore.settings.sidebar_style === 'extra' }]"
                  @click="setSidebarStyle('extra')"
                  v-text="t('settings.sidebarExtra')"
                ></button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <LayoutGrid :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.homeStatsStyle')" />
                  <p class="row-desc" v-text="homeStatsStyleDesc" />
                </div>
              </div>
              <div class="pill-group">
                <button
                  v-for="opt in HOME_STATS_STYLES"
                  :key="opt"
                  type="button"
                  :disabled="!wawityOnly"
                  :class="['pill-btn', { 'pill-btn--active': vpnStore.settings.home_stats_style === opt }]"
                  @click="setHomeStatsStyle(opt)"
                  v-text="t(`settings.homeStats${opt.charAt(0).toUpperCase() + opt.slice(1)}`)"
                ></button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Zap :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.motionLevel')" />
                  <p class="row-desc" v-text="t('settings.motionLevelDesc')" />
                </div>
              </div>
              <div class="pill-group">
                <button
                  type="button"
                  :class="['pill-btn', { 'pill-btn--active': !motionFancy }]"
                  @click="setMotionMode('simple')"
                  v-text="t('settings.motionSimple')"
                ></button>
                <button
                  type="button"
                  :class="['pill-btn', { 'pill-btn--active': motionFancy }]"
                  @click="setMotionMode('fancy')"
                  v-text="t('settings.motionFancy')"
                ></button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <MapIcon :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.serverView')" />
                  <p class="row-desc" v-text="t('settings.serverViewDesc')" />
                </div>
              </div>
              <div class="pill-switch">
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.server_view !== 'globe' }"
                  @click="setServerView('list')"
                  v-text="t('settings.serverViewList')"
                />
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.server_view === 'globe' }"
                  @click="setServerView('globe')"
                  v-text="t('settings.serverViewGlobe')"
                />
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Layers :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.serverGroup')" />
                  <p class="row-desc" v-text="t('settings.serverGroupDesc')" />
                </div>
              </div>
              <div class="pill-switch">
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.server_group !== 'subscription' }"
                  @click="setServerGroup('country')"
                  v-text="t('settings.serverGroupCountry')"
                />
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.server_group === 'subscription' }"
                  @click="setServerGroup('subscription')"
                  v-text="t('settings.serverGroupSubs')"
                />
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <LayoutGrid :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.connectionServers')" />
                  <p class="row-desc" v-text="t('settings.connectionServersDesc')" />
                </div>
              </div>
              <div class="pill-switch">
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': (vpnStore.settings.connection_servers ?? 'off') === 'off' }"
                  @click="setConnServers('off')"
                  v-text="t('settings.connectionServersOff')"
                />
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.connection_servers === 'inline' }"
                  @click="setConnServers('inline')"
                  v-text="t('settings.connectionServersInline')"
                />
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.connection_servers === 'sidebar' }"
                  @click="setConnServers('sidebar')"
                  v-text="t('settings.connectionServersSidebar')"
                />
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <ImageIcon :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title">{{ tr('Фон, кнопка и звуки', 'Background, button and sounds') }}</p>
                  <p class="row-desc">{{ tr('Все параметры главной — в одном окне, доступном и через шестерёнку у подключения', 'All home settings in one window, also available beside the connect button') }}</p>
                </div>
              </div>
              <button type="button" class="look-settings-btn" @click="homeLookOpen = true">
                <GearIcon :size="14" aria-hidden="true" />
                {{ tr('Настроить', 'Configure') }}
              </button>
            </div>
            <div class="setting-row">
              <div class="row-left">
                <Package :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="tr('Шрифты', 'Fonts')" />
                  <p class="row-desc" v-text="tr('Пресет меняет сразу все шрифты приложения', 'A preset swaps every font in the app at once')" />
                </div>
              </div>
              <div class="pill-group look-wrap">
                <button
                  v-for="p in FONT_PRESETS"
                  :key="p.id"
                  type="button"
                  :class="['pill-btn', { 'pill-btn--active': look.state.font === p.id }]"
                  :style="{ fontFamily: p.display }"
                  :title="tr(p.vibe.ru, p.vibe.en)"
                  @click="look.state.font = p.id"
                  v-text="tr(p.ru, p.en)"
                ></button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Sparkles :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="tr('Акцент', 'Accent')" />
                  <p class="row-desc" v-text="tr('Основной цвет кнопок, полосок и подсветки', 'Main color of buttons, bars and glow')" />
                </div>
              </div>
              <div class="look-ctrl">
                <button
                  type="button"
                  :class="['look-gear', { 'look-gear--on': look.state.accentStatus }]"
                  :title="tr('Настройки акцента', 'Accent settings')"
                  :aria-label="tr('Настройки акцента', 'Accent settings')"
                  @click="accentModalOpen = true"
                >
                  <GearIcon :size="15" aria-hidden="true" />
                </button>
                <label class="look-color-btn" :title="tr('Выбрать любой цвет', 'Pick any color')">
                  <span class="look-color-dot" :style="{ background: accentNow }" />
                  <span class="look-color-hex mono" v-text="accentNow.toUpperCase()" />
                  <input type="color" :value="accentNow" :aria-label="tr('Цвет акцента', 'Accent color')" @input="onAccentPick" />
                </label>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Crosshair :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="tr('Параллакс', 'Parallax')" />
                  <p class="row-desc" v-text="tr('Фон немного двигается за курсором', 'Background follows the cursor a little')" />
                </div>
              </div>
              <div class="look-ctrl">
                <button
                  type="button"
                  :class="['look-gear', { 'look-gear--on': look.state.parallax.enabled }]"
                  :title="tr('Сила параллакса', 'Parallax strength')"
                  :aria-label="tr('Сила параллакса', 'Parallax strength')"
                  @click="parallaxModalOpen = true"
                >
                  <GearIcon :size="15" aria-hidden="true" />
                </button>
                <button
                  type="button"
                  role="switch"
                  :aria-checked="look.state.parallax.enabled"
                  :aria-label="tr('Параллакс', 'Parallax')"
                  :class="['toggle', look.state.parallax.enabled ? 'toggle--on' : '']"
                  @click="look.state.parallax.enabled = !look.state.parallax.enabled"
                >
                  <span :class="['toggle-thumb', look.state.parallax.enabled ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
                </button>
              </div>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Wifi :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="tr('Живой статус', 'Live status')" />
                  <p class="row-desc" v-text="tr('Без VPN фон тусклый, при подключении оживает', 'Background is dull without VPN and comes alive when connected')" />
                </div>
              </div>
              <button
                type="button"
                role="switch"
                :aria-checked="look.state.reactive"
                :aria-label="tr('Живой статус', 'Live status')"
                :class="['toggle', look.state.reactive ? 'toggle--on' : '']"
                @click="look.state.reactive = !look.state.reactive"
              >
                <span :class="['toggle-thumb', look.state.reactive ? 'toggle-thumb--on' : '']"><Check :size="13" /></span>
              </button>
            </div>

            <div class="setting-row">
              <div class="row-left">
                <Languages :size="16" class="row-icon" />
                <div class="row-text">
                  <p class="row-title" v-text="t('settings.language')" />
                  <p class="row-desc" v-text="t('settings.languageDesc')" />
                </div>
              </div>
              <div class="pill-switch">
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.language === 'en' }"
                  @click="changeLanguage('en')"
                >
                  English
                </button>
                <button
                  type="button"
                  class="pill-btn"
                  :class="{ 'pill-btn--active': vpnStore.settings.language === 'ru' }"
                  @click="changeLanguage('ru')"
                >
                  Русский
                </button>
              </div>
            </div>
          </div>

          <MaterialSplitPane
            v-else-if="activeTab === 'split' && uiStyle === 'material'"
            :ctx="splitCtx"
          />

          <DeveloperSplitPane
            v-else-if="activeTab === 'split' && uiStyle === 'developer'"
            :ctx="splitCtx"
          />

          <div v-else-if="activeTab === 'split'" class="card split-card">
            <p class="split-desc" v-text="t('settings.splitDesc')" />

            

            <div class="split-mode-block">
              <div class="mode-pill">
                <button
                  v-for="option in SPLIT_MODES"
                  :key="option"
                  type="button"
                  class="mode-pill-btn"
                  :class="{ 'mode-pill-btn--active': vpnStore.settings.split_mode === option }"
                  :title="t(SPLIT_MODE_LABELS[option])"
                  @click="chooseSplitMode(option)"
                >
                  <component :is="SPLIT_MODE_ICONS[option]" :size="15" />
                </button>
              </div>
              <div class="mode-explain">
                <span
                  class="mode-explain-name"
                  v-text="t(SPLIT_MODE_LABELS[vpnStore.settings.split_mode])"
                />
                <span
                  class="mode-explain-desc"
                  v-text="t(SPLIT_MODE_HINTS[vpnStore.settings.split_mode])"
                />
              </div>
            </div>

            <div v-if="vpnStore.splitDirty" class="apply-bar">
              <span class="apply-text" v-text="t('settings.splitPending')" />
              <button
                type="button"
                class="apply-btn"
                :disabled="vpnStore.splitApplying"
                @click="vpnStore.applySplitRules()"
              >
                <Loader2 v-if="vpnStore.splitApplying" :size="13" class="spin" />
                <span
                  v-text="
                    vpnStore.splitApplying ? t('settings.splitApplying') : t('settings.splitApply')
                  "
                />
              </button>
            </div>

            <div v-if="vpnStore.settings.split_mode === 'smart'" class="smart-box">
              <div class="smart-head">
                <p class="smart-desc" v-text="t('settings.smartDesc')" />
                <button
                  type="button"
                  class="smart-btn"
                  :disabled="vpnStore.detectingBlocks"
                  @click="runDetect"
                >
                  <Loader2 v-if="vpnStore.detectingBlocks" :size="13" class="spin" />
                  <Radar v-else :size="13" />
                  <span
                    v-text="
                      vpnStore.detectingBlocks
                        ? t('settings.smartScanning')
                        : t('settings.smartScan')
                    "
                  />
                </button>
              </div>
              <ul v-if="blockReports.length > 0" class="rule-list">
                <li v-for="report in blockReports" :key="report.domain" class="rule-item">
                  <span
                    class="verdict-dot"
                    :class="report.blocked ? 'verdict-dot--blocked' : 'verdict-dot--ok'"
                  />
                  <span class="rule-value" v-text="report.label" />
                  <span class="verdict-tag" v-text="t('settings.verdict_' + report.verdict)" />
                </li>
              </ul>
            </div>

            <template v-if="splitOn">
              <div class="split-templates">
                <span class="split-mode-title" v-text="t('settings.splitTemplates')" />
                <div v-for="tpl in SPLIT_TEMPLATES" :key="tpl.id" class="tpl-row-wrap">
                  <div class="tpl-row" :class="{ 'tpl-row--on': isTemplateOn(tpl.id) }">
                    <button
                      type="button"
                      class="tpl-check"
                      :class="{ 'tpl-check--on': isTemplateOn(tpl.id) }"
                      @click="toggleTemplate(tpl)"
                    >
                      <Check v-if="isTemplateOn(tpl.id)" :size="12" />
                    </button>
                    <span class="tpl-label" @click="toggleTemplate(tpl)" v-text="t(tpl.labelKey)" />
                    <button
                      type="button"
                      class="tpl-help"
                      :class="{ 'tpl-help--on': openTemplate === tpl.id }"
                      :title="t('settings.tplWhatsInside')"
                      @click="toggleTemplateHelp(tpl.id)"
                    >
                      <HelpCircle :size="13" />
                    </button>
                  </div>
                  <div v-if="openTemplate === tpl.id" class="tpl-detail">
                    <p class="tpl-detail-text" v-text="t(tpl.detailKey)" />
                    <p
                      class="tpl-detail-count"
                      v-text="t('settings.tplEntries', { count: templateItems(tpl).length })"
                    />
                    <div class="tpl-chips">
                      <span
                        v-for="item in templateItems(tpl)"
                        :key="item"
                        class="tpl-chip mono"
                        v-text="item"
                      />
                    </div>
                  </div>
                </div>
              </div>

              <div class="split-tabs">
                <button
                  type="button"
                  class="split-tab"
                  :class="{ 'split-tab--active': splitTab === 'file' }"
                  @click="splitTab = 'file'"
                >
                  <FolderOpen :size="13" />
                  <span v-text="t('settings.fromFile')" />
                </button>
                <button
                  type="button"
                  class="split-tab"
                  :class="{ 'split-tab--active': splitTab === 'process' }"
                  @click="switchToProcess"
                >
                  <AppWindow :size="13" />
                  <span v-text="t('settings.runningApps')" />
                </button>
                <button
                  type="button"
                  class="split-tab"
                  :class="{ 'split-tab--active': splitTab === 'games' }"
                  @click="splitTab = 'games'"
                >
                  <Gamepad2 :size="13" />
                  <span v-text="t('settings.detectGames')" />
                </button>
                <button
                  type="button"
                  class="split-tab"
                  :class="{ 'split-tab--active': splitTab === 'domains' }"
                  @click="splitTab = 'domains'"
                >
                  <Globe :size="13" />
                  <span v-text="t('settings.tabDomains')" />
                </button>
                <button
                  type="button"
                  class="split-tab"
                  :class="{ 'split-tab--active': splitTab === 'ips' }"
                  @click="splitTab = 'ips'"
                >
                  <Network :size="13" />
                  <span v-text="t('settings.tabIps')" />
                </button>
              </div>

              <div v-if="splitTab === 'file'" class="split-panel">
                <div class="add-app-row">
                  <input
                    v-model="newApp"
                    type="text"
                    :placeholder="t('settings.appPathPlaceholder')"
                    class="app-input"
                    @keydown.enter="addAppManual"
                  />
                  <button
                    type="button"
                    class="app-browse-btn"
                    :title="t('settings.browseTitle')"
                    @click="browseFile"
                  >
                    <FolderOpen :size="14" />
                  </button>
                  <button
                    type="button"
                    class="app-add-btn"
                    :disabled="!newApp.trim()"
                    @click="addAppManual"
                    v-text="t('settings.addApp')"
                  />
                </div>
              </div>

              <div v-else-if="splitTab === 'process'" class="split-panel">
                <div class="add-app-row">
                  <input
                    v-model="newProcess"
                    type="text"
                    :placeholder="t('settings.processPlaceholder')"
                    class="app-input"
                    @keydown.enter="submitProcess"
                  />
                  <button
                    type="button"
                    class="app-add-btn"
                    :disabled="!newProcess.trim()"
                    @click="submitProcess"
                    v-text="t('settings.addProcess')"
                  />
                </div>
                <ul v-if="vpnStore.settings.split_processes.length > 0" class="rule-list">
                  <li
                    v-for="name in vpnStore.settings.split_processes"
                    :key="name"
                    class="rule-item"
                  >
                    <Cpu :size="13" class="rule-icon" />
                    <span class="rule-value mono" v-text="name" />
                    <button
                      type="button"
                      class="bypass-remove"
                      :title="t('settings.removeTitle')"
                      @click="vpnStore.removeSplitProcess(name)"
                    >
                      <X :size="13" />
                    </button>
                  </li>
                </ul>
                <div class="proc-source-seg" role="tablist">
                  <button
                    type="button"
                    role="tab"
                    class="proc-source-btn"
                    :class="{ 'proc-source-btn--on': procSource === 'installed' }"
                    :aria-selected="procSource === 'installed'"
                    @click="setProcSource('installed')"
                  >
                    <Package :size="13" />
                    <span v-text="t('settings.installedApps')" />
                  </button>
                  <button
                    type="button"
                    role="tab"
                    class="proc-source-btn"
                    :class="{ 'proc-source-btn--on': procSource === 'running' }"
                    :aria-selected="procSource === 'running'"
                    @click="setProcSource('running')"
                  >
                    <Activity :size="13" />
                    <span v-text="t('settings.runningProcesses')" />
                  </button>
                </div>

                <div class="process-search">
                  <Search :size="13" class="proc-search-icon" />
                  <input
                    v-model="procQuery"
                    type="text"
                    :placeholder="
                      procSource === 'running'
                        ? t('settings.searchRunningProcesses')
                        : t('settings.searchRunningApps')
                    "
                    class="proc-search-input"
                  />
                  <button
                    type="button"
                    class="proc-refresh-btn"
                    :disabled="loadingProcs || loadingRunning"
                    :title="t('settings.refreshTitle')"
                    @click="loadProcesses"
                  >
                    <Loader2 v-if="loadingProcs || loadingRunning" :size="13" class="spin" />
                    <RefreshCw v-else :size="13" />
                  </button>
                </div>

                <div v-if="procSource === 'running'" class="proc-list-wrap">
                  <p
                    v-if="loadingRunning && filteredRunning.length === 0"
                    class="proc-hint"
                    v-text="t('settings.loadingProcesses')"
                  />
                  <p
                    v-else-if="filteredRunning.length === 0"
                    class="proc-hint"
                    v-text="t('settings.noRunningProcesses')"
                  />
                  <ul v-else class="proc-list">
                    <li
                      v-for="proc in filteredRunning"
                      :key="proc.path"
                      class="proc-row"
                      :class="{ 'proc-row--added': isBypassed(proc.path) }"
                      @click="toggleProcess(proc.path)"
                    >
                      <span class="proc-ico">
                        <img
                          v-if="appIcons[proc.path]"
                          :src="appIcons[proc.path]"
                          alt=""
                          loading="lazy"
                          decoding="async"
                        />
                        <span
                          v-else
                          class="proc-ico-letter"
                          v-text="proc.name.slice(0, 1).toUpperCase()"
                        />
                      </span>
                      <div class="proc-info">
                        <span class="proc-name" v-text="proc.name" />
                        <span class="proc-path mono" v-text="proc.path" />
                      </div>
                      <span class="proc-pid mono" v-text="proc.pid" />
                      <div class="proc-check" :class="{ 'proc-check--on': isBypassed(proc.path) }">
                        <Check v-if="isBypassed(proc.path)" :size="12" />
                        <Plus v-else :size="12" />
                      </div>
                    </li>
                  </ul>
                </div>

                <div v-else class="proc-list-wrap">
                  <p
                    v-if="loadingProcs && filteredProcs.length === 0"
                    class="proc-hint"
                    v-text="t('settings.loadingProcesses')"
                  />
                  <p
                    v-else-if="filteredProcs.length === 0"
                    class="proc-hint"
                    v-text="t('settings.noProcessesFound')"
                  />
                  <ul v-else class="proc-list">
                    <li
                      v-for="proc in filteredProcs"
                      :key="proc.path"
                      class="proc-row"
                      :class="{ 'proc-row--added': isBypassed(proc.path) }"
                      @click="toggleProcess(proc.path)"
                    >
                      <span class="proc-ico">
                        <img
                          v-if="appIcons[proc.path]"
                          :src="appIcons[proc.path]"
                          alt=""
                          loading="lazy"
                          decoding="async"
                        />
                        <span
                          v-else
                          class="proc-ico-letter"
                          v-text="proc.name.slice(0, 1).toUpperCase()"
                        />
                      </span>
                      <div class="proc-info">
                        <span class="proc-name" v-text="proc.name" />
                        <span class="proc-path mono" v-text="proc.path" />
                      </div>
                      <div class="proc-check" :class="{ 'proc-check--on': isBypassed(proc.path) }">
                        <Check v-if="isBypassed(proc.path)" :size="12" />
                        <Plus v-else :size="12" />
                      </div>
                    </li>
                  </ul>
                </div>
              </div>

              <div v-else-if="splitTab === 'games'" class="split-panel">
                <div class="games-scan-row">
                  <p class="games-scan-desc" v-text="t('settings.gamesScanDesc')" />
                  <button
                    type="button"
                    class="games-scan-btn"
                    :disabled="scanningGames"
                    @click="scanGames"
                  >
                    <Loader2 v-if="scanningGames" :size="14" class="spin" />
                    <Gamepad2 v-else :size="14" />
                    <span
                      v-text="scanningGames ? t('settings.scanning') : t('settings.scanForGames')"
                    />
                  </button>
                </div>

                <div v-if="detectedGames.length > 0" class="games-results">
                  <div class="process-search">
                    <Search :size="13" class="proc-search-icon" />
                    <input
                      v-model="gameQuery"
                      type="text"
                      :placeholder="t('settings.gamesSearch')"
                      class="proc-input"
                    />
                  </div>
                  <div class="games-bulk-row">
                    <button
                      type="button"
                      class="games-bulk-btn"
                      @click="selectAllGames"
                      v-text="t('settings.gamesSelectAll')"
                    />
                    <button
                      type="button"
                      class="games-bulk-btn"
                      @click="selectedGameKeys.clear()"
                      v-text="t('settings.gamesClearSel')"
                    />
                  </div>
                  <p
                    v-if="filteredGames.length === 0"
                    class="split-empty"
                    v-text="t('settings.gamesNothingFound')"
                  />
                  <ul v-else class="games-list">
                    <li
                      v-for="game in filteredGames"
                      :key="game.key"
                      class="game-row"
                      :class="{ 'game-row--selected': selectedGameKeys.has(game.key) }"
                      @click="toggleGameSelection(game.key)"
                    >
                      <div
                        class="game-check"
                        :class="{ 'game-check--on': selectedGameKeys.has(game.key) }"
                      >
                        <Check v-if="selectedGameKeys.has(game.key)" :size="12" />
                      </div>
                      <span class="proc-ico">
                        <img
                          v-if="appIcons[game.exePaths[0]]"
                          :src="appIcons[game.exePaths[0]]"
                          alt=""
                          loading="lazy"
                          decoding="async"
                        />
                        <Gamepad2 v-else :size="13" />
                      </span>
                      <div class="game-info">
                        <span class="game-name" v-text="game.displayName" />
                        <span class="game-count mono">
                          <span class="game-launcher" v-text="game.launcher" />
                          {{ t('settings.executables', { count: game.exePaths.length }) }}
                        </span>
                      </div>
                      <span
                        v-if="game.recommended"
                        class="game-badge"
                        v-text="t('settings.gamesRecommended')"
                      />
                    </li>
                  </ul>
                  <button
                    type="button"
                    class="games-add-btn"
                    :disabled="selectedGameKeys.size === 0"
                    @click="addSelectedGames"
                    v-text="t('settings.addSelectedToBypass')"
                  />
                </div>
              </div>

              <div v-else-if="splitTab === 'domains'" class="split-panel">
                <div class="add-app-row">
                  <input
                    v-model="newDomain"
                    type="text"
                    :placeholder="t('settings.domainPlaceholder')"
                    class="app-input"
                    @keydown.enter="submitDomain"
                  />
                  <button
                    type="button"
                    class="app-add-btn"
                    :disabled="!newDomain.trim()"
                    @click="submitDomain"
                    v-text="t('settings.addDomain')"
                  />
                </div>
                <p
                  v-if="vpnStore.settings.split_domains.length === 0"
                  class="split-empty"
                  v-text="t('settings.noDomains')"
                />
                <ul v-else class="rule-list">
                  <li
                    v-for="domain in vpnStore.settings.split_domains"
                    :key="domain"
                    class="rule-item"
                  >
                    <Globe :size="13" class="rule-icon" />
                    <span class="rule-value mono" v-text="domain" />
                    <button
                      type="button"
                      class="bypass-remove"
                      :title="t('settings.removeTitle')"
                      @click="vpnStore.removeSplitDomain(domain)"
                    >
                      <X :size="13" />
                    </button>
                  </li>
                </ul>
              </div>

              <div v-else-if="splitTab === 'ips'" class="split-panel">
                <div class="add-app-row">
                  <input
                    v-model="newIp"
                    type="text"
                    :placeholder="t('settings.ipPlaceholder')"
                    class="app-input"
                    @keydown.enter="submitIp"
                  />
                  <button
                    type="button"
                    class="app-add-btn"
                    :disabled="!newIp.trim()"
                    @click="submitIp"
                    v-text="t('settings.addIp')"
                  />
                </div>
                <p
                  v-if="vpnStore.settings.split_ips.length === 0"
                  class="split-empty"
                  v-text="t('settings.noIps')"
                />
                <ul v-else class="rule-list">
                  <li v-for="cidr in vpnStore.settings.split_ips" :key="cidr" class="rule-item">
                    <Network :size="13" class="rule-icon" />
                    <span class="rule-value mono" v-text="cidr" />
                    <button
                      type="button"
                      class="bypass-remove"
                      :title="t('settings.removeTitle')"
                      @click="vpnStore.removeSplitIp(cidr)"
                    >
                      <X :size="13" />
                    </button>
                  </li>
                </ul>
              </div>

              <div v-if="vpnStore.settings.bypass_apps.length > 0" class="bypass-list-wrap">
                <p
                  class="bypass-list-title"
                  v-text="
                    t('settings.bypassedApps', { count: vpnStore.settings.bypass_apps.length })
                  "
                />
                <ul class="bypass-list">
                  <li v-for="app in vpnStore.settings.bypass_apps" :key="app" class="bypass-item">
                    <span class="bypass-icon-wrap">
                      <img v-if="appIcons[app]" :src="appIcons[app]" alt="" />
                      <AppWindow v-else :size="13" />
                    </span>
                    <span class="bypass-path mono" v-text="appDisplayName(app)" />
                    <span class="bypass-full-path mono" v-text="app" />
                    <button
                      type="button"
                      class="bypass-remove"
                      :title="t('settings.removeTitle')"
                      @click="removeApp(app)"
                    >
                      <X :size="12" />
                    </button>
                  </li>
                </ul>
              </div>

              <p v-else class="split-empty" v-text="t('settings.noAppsConfigured')" />
            </template>
          </div>

          <div v-else-if="activeTab === 'about'" class="about-stack">
            <button type="button" class="tg-banner" @click="openTelegram">
              <span class="tg-banner__icon">
                <Send :size="17" />
              </span>
              <span class="tg-banner__text">
                <span class="tg-banner__title" v-text="t('settings.tgTitle')" />
                <span class="tg-banner__desc" v-text="t('settings.tgDesc')" />
              </span>
              <span class="tg-banner__side">
                <span class="tg-banner__tag mono">@wawityvpn</span>
                <span class="tg-banner__cta">
                  <span v-text="t('settings.tgCta')" />
                  <ArrowRight :size="13" />
                </span>
              </span>
            </button>

            <div class="card">
              <div class="about-row">
                <span class="about-label" v-text="t('settings.version')" />
                <span class="about-value mono">v0.5.0</span>
              </div>

              <div class="about-row" :title="coreInfo?.path || ''">
                <span class="about-label" v-text="t('settings.coreVersion')" />
                <span
                  class="about-value mono"
                  v-text="coreInfo && coreInfo.found ? 'sing-box ' + coreInfo.version : '—'"
                />
              </div>

              <button
                type="button"
                class="about-row about-row--clickable"
                v-if="coreInfo && coreInfo.found"
                @click="copyCoreHash"
              >
                <span class="about-label" v-text="t('settings.coreHash')" />
                <span
                  class="about-value mono"
                  v-text="copiedHash ? t('settings.copied') : coreShortHash"
                />
              </button>

              <div class="setting-row">
                <div class="row-left">
                  <Wrench :size="16" class="row-icon row-icon--danger" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.emergencyRepair')" />
                    <p class="row-desc" v-text="t('settings.emergencyRepairDesc')" />
                  </div>
                </div>
                <button
                  type="button"
                  class="repair-btn"
                  :disabled="repairing"
                  @click="runRepair"
                >
                  <Loader2 v-if="repairing" :size="13" class="spin" />
                  <span v-text="t('settings.repair')" />
                </button>
              </div>
            </div>

            <div class="card">
              <div class="setting-row">
                <div class="row-left">
                  <Clipboard :size="16" class="row-icon" />
                  <div class="row-text">
                    <p class="row-title" v-text="t('settings.cfgTitle')" />
                    <p class="row-desc" v-text="t('settings.cfgDesc')" />
                  </div>
                </div>
                <div class="games-bulk-row">
                  <button
                    type="button"
                    class="games-bulk-btn"
                    @click="exportConfig"
                    v-text="t('settings.cfgExport')"
                  />
                  <button
                    type="button"
                    class="games-bulk-btn"
                    @click="importConfigFile"
                    v-text="t('settings.cfgImport')"
                  />
                </div>
              </div>

            <div class="setting-row">
              <button type="button" style="flex: 1" class="reset-btn" @click="reset">
                <RotateCcw :size="14" />
                <span v-text="t('settings.resetDefaults')" />
              </button>
            </div>
          </div>
        </div>
      </div>
      </Transition>
        </div>
      </div>
    </div>
            <LookModal
              :open="accentModalOpen"
              :icon="Sparkles"
              :title="tr('Настройки акцента', 'Accent settings')"
              :subtitle="tr('Цвет интерфейса и статуса подключения', 'Interface and connection status color')"
              size="sm"
              @close="accentModalOpen = false"
            >
              <LookRow
                :icon="Activity"
                :title="tr('Цвет акцента при подключении', 'Accent color on connect')"
                :desc="tr('«Подключено» и зелёные метки окрашиваются в акцент', 'Connected label and green marks use the accent')"
              >
                <LookSwitch v-model="look.state.accentStatus" :label="tr('Цвет акцента при подключении', 'Accent color on connect')" />
              </LookRow>
              <LookRow :title="tr('Готовые цвета', 'Presets')" stack>
                <div class="lk-swatches">
                  <button
                    v-for="c in ACCENTS"
                    :key="c.id"
                    type="button"
                    :class="['lk-swatch', { 'lk-swatch--on': look.state.accent === c.id }]"
                    :style="{ '--c': c.hex }"
                    :title="tr(c.ru, c.en)"
                    :aria-label="tr(c.ru, c.en)"
                    @click="look.state.accent = c.id"
                  />
                </div>
              </LookRow>
              <template #footer>
                <button type="button" class="lk-pill" @click="look.state.accent = 'ember'">
                  <RotateCcw :size="13" aria-hidden="true" />
                  <span v-text="tr('Сбросить', 'Reset')" />
                </button>
                <button type="button" class="lk-pill lk-pill--on" @click="accentModalOpen = false">
                  <Check :size="13" aria-hidden="true" />
                  <span v-text="tr('Готово', 'Done')" />
                </button>
              </template>
            </LookModal>

            <LookModal
              :open="parallaxModalOpen"
              :icon="Crosshair"
              :title="tr('Параллакс', 'Parallax')"
              :subtitle="tr('Насколько сильно фон следует за курсором', 'How far the background follows the cursor')"
              size="sm"
              @close="parallaxModalOpen = false"
            >
              <LookRow :title="tr('Включён', 'Enabled')">
                <LookSwitch v-model="look.state.parallax.enabled" :label="tr('Параллакс', 'Parallax')" />
              </LookRow>
              <LookRow :title="tr('Сила', 'Strength')" >
                <LookSlider
                  v-model="look.state.parallax.strength"
                  :min="4"
                  :max="40"
                  :step="1"
                  unit="px"
                  :default-value="14"
                  :label="tr('Сила параллакса', 'Parallax strength')"
                  
                />
              </LookRow>
            </LookModal>

    <ConnectLookModal :open="homeLookOpen" @close="homeLookOpen = false" />
  </div>
</template>

<script setup lang="ts">import { Wand2 } from '../lib/appIcons';
import { ref, computed, onMounted, onUnmounted, nextTick, watch } from 'vue';
import type { Component } from 'vue';
import { useRoute } from 'vue-router';
import {
  Activity,
  ArrowDown,
  ArrowUp,
  ShieldAlert,
  Power,
  Wifi,
  Globe2,
  Bell,
  RotateCcw,
  FolderOpen,
  Search,
  RefreshCw,
  Loader2,
  Check,
  Clipboard,
  Plus,
  X,
  AppWindow,
  Atom,
  Shuffle,
  Lock,
  Rocket,
  Gamepad2,
  Languages,
  Globe,
  Network,
  Orbit,
  Map as MapIcon,
  Info,
  Sparkles,
  MapPin,
  Layers,
  LayoutGrid,
  Keyboard,
  Zap,
  Timer,
  Shield,
  ShieldOff,
  Crosshair,
  Filter,
  Radar,
  HelpCircle,
  Cpu,
  Wrench,
  ImageIcon,
  Upload,
  Moon,
  Droplets,
  Package,
  Server,
  ChevronDown,
  ZoomIn,
  PanelLeft,
  Send,
  ArrowRight,
} from '../lib/appIcons';
import { open as openUrl } from '@tauri-apps/api/shell';
import { open, save } from '@tauri-apps/api/dialog';
import { writeText } from '@tauri-apps/api/clipboard';
import { writeTextFile, readTextFile } from '@tauri-apps/api/fs';
import { invoke } from '@tauri-apps/api/tauri';
import { useVpnStore } from '../stores/vpn';
import type { AppSettings, AutoOffMode, BlockReport, DetectedGame } from '../types/vpn.d';
import { useNotifications } from '../composables/useNotifications';
import { askConfirm } from '../composables/useConfirm';
import { t } from '../i18n';
import { appIcons, fetchAppIcons } from '../lib/appIconCache';
import { gsap } from 'gsap';
import { motionLevelRef, setMotionLevel } from '../lib/motion';
import { useAppearance } from '../appearance/store';
import { ACCENTS, accentHex } from '../appearance/accents';
import { FONT_PRESETS, loadAllPresetFonts } from '../appearance/fonts';
import { tr } from '../appearance/i18n';
import { Settings as GearIcon } from '../lib/appIcons';
import LookModal from '../components/appearance/LookModal.vue';
import LookRow from '../components/appearance/LookRow.vue';
import LookSlider from '../components/appearance/LookSlider.vue';
import LookSwitch from '../components/appearance/LookSwitch.vue';
import ConnectLookModal from '../components/appearance/ConnectLookModal.vue';
import MaterialSettingsTop from '../components/settings/MaterialSettingsTop.vue';
import DeveloperSettingsRail from '../components/settings/DeveloperSettingsRail.vue';
import DeveloperSectionHeader from '../components/settings/DeveloperSectionHeader.vue';
import MaterialSplitPane, { type SplitContext } from '../components/settings/MaterialSplitPane.vue';
import DeveloperSplitPane from '../components/settings/DeveloperSplitPane.vue';
import { useSettingsMeta, type SettingsTabKey } from '../components/settings/useSettingsMeta';

interface InstalledApp {
  name: string;
  path: string;
}

interface RunningProcess {
  pid: number;
  name: string;
  path: string;
}

type BooleanSettingKey = {
  [K in keyof AppSettings]: AppSettings[K] extends boolean ? K : never;
}[keyof AppSettings];

type TabKey = SettingsTabKey;
const UI_STYLES = ['wawity', 'material', 'developer'] as const;
const HOME_STATS_STYLES = ['basic', 'pill', 'oversized', 'signal', 'spectrum'] as const;

const tabs: Array<{ key: TabKey; label: string; icon: Component }> = [
  { key: 'security', label: 'settings.security', icon: ShieldAlert },
  { key: 'connection', label: 'settings.connectionSection', icon: Power },
  { key: 'privacy', label: 'settings.privacy', icon: Globe2 },
  { key: 'appearance', label: 'settings.appearance', icon: Sparkles },
  { key: 'split', label: 'settings.splitTunneling', icon: AppWindow },
  { key: 'about', label: 'settings.about', icon: Info },
];

const activeTab = ref<TabKey>('security');

const vpnStore = useVpnStore();
const uiStyle = computed(() => vpnStore.settings.ui_style || 'wawity');
const route = useRoute();
const { pushToast } = useNotifications();

type SplitModeKey = AppSettings['split_mode'];

interface SplitTemplateDef {
  id: string;
  labelKey: string;
  detailKey: string;
  domains: string[];
  matchNames?: string[];
}

const SPLIT_MODES: SplitModeKey[] = ['off', 'exclude', 'include', 'smart'];
const SPLIT_MODE_LABELS: Record<SplitModeKey, string> = {
  off: 'settings.splitModeOff',
  exclude: 'settings.splitModeExclude',
  include: 'settings.splitModeInclude',
  smart: 'settings.splitModeSmart',
};
const SPLIT_MODE_HINTS: Record<SplitModeKey, string> = {
  off: 'settings.splitModeOffDesc',
  exclude: 'settings.splitModeExcludeDesc',
  include: 'settings.splitModeIncludeDesc',
  smart: 'settings.splitModeSmartDesc',
};
const SPLIT_MODE_ICONS: Record<SplitModeKey, Component> = {
  off: ShieldOff,
  exclude: Filter,
  include: Crosshair,
  smart: Radar,
};

const SPLIT_TEMPLATES: SplitTemplateDef[] = [
  {
    id: 'torrent-direct',
    labelKey: 'settings.tplTorrentDirect',
    detailKey: 'settings.tplTorrentDirectDetail',
    domains: [],
    matchNames: [
      'qbittorrent.exe',
      'utorrent.exe',
      'bittorrent.exe',
      'deluge.exe',
      'transmission.exe',
      'transmission-qt.exe',
      'tixati.exe',
      'biglybt.exe',
      'vuze.exe',
      'webtorrent.exe',
      'folx.exe',
    ],
  },
  {
    id: 'banking-direct',
    labelKey: 'settings.tplBankingDirect',
    detailKey: 'settings.tplBankingDirectDetail',
    domains: [
      'sberbank.ru',
      'sbrf.ru',
      'online.sberbank.ru',
      'tinkoff.ru',
      'tbank.ru',
      'alfabank.ru',
      'vtb.ru',
      'gazprombank.ru',
      'psbank.ru',
      'rencredit.ru',
      'gosuslugi.ru',
      'nalog.gov.ru',
      'nalog.ru',
      'sfr.gov.ru',
      'max.ru',
      'vk.com',
      'vk.ru',
    ],
  },
  {
    id: 'steam-stuck',
    labelKey: 'settings.tplSteamStuck',
    detailKey: 'settings.tplSteamStuckDetail',
    domains: [],
    matchNames: [
      'steam.exe',
      'steamwebhelper.exe',
      'steamservice.exe',
      'steamerrorreporter.exe',
    ],
  },
];

const splitTab = ref<'file' | 'process' | 'games' | 'domains' | 'ips'>('file');
const splitOn = computed(() => vpnStore.settings.split_mode !== 'off');



interface DnsPreset {
  key: string;
  labelKey: string;
}

const DNS_PRESETS: DnsPreset[] = [
  { key: 'cloudflare', labelKey: 'settings.dnsPresetCloudflare' },
  { key: 'google', labelKey: 'settings.dnsPresetGoogle' },
  { key: 'quad9', labelKey: 'settings.dnsPresetQuad9' },
  { key: 'adguard', labelKey: 'settings.dnsPresetAdGuard' },
  { key: 'mullvad', labelKey: 'settings.dnsPresetMullvad' },
  { key: 'dns_sbi', labelKey: 'settings.dnsPresetSbi' },
  { key: 'dns_sby', labelKey: 'settings.dnsPresetSby' },
  { key: 'digitale', labelKey: 'settings.dnsPresetDigitale' },
  { key: 'yandex', labelKey: 'settings.dnsPresetYandex' },
];


const openDnsHelp = ref(false);

function activeDnsKey(): string {
  const s = vpnStore.settings;
  return s.dns_custom_doh && s.dns_custom_doh.trim() ? 'custom' : s.dns_remote ?? 'cloudflare';
}

const activeDnsKeyRef = computed(() => activeDnsKey());

const dnsDdOpen = ref(false);
const dnsDdRef = ref<HTMLElement | null>(null);

const dnsActiveLabel = computed(() => {
  const key = activeDnsKeyRef.value;
  if (key === 'custom') return (vpnStore.settings.dns_custom_doh ?? '').trim() || t('settings.dnsPresetCustom');
  const preset = DNS_PRESETS.find((p) => p.key === key);
  return preset ? t(preset.labelKey) : key;
});

function onDnsDdOutside(e: MouseEvent) {
  if (dnsDdOpen.value && dnsDdRef.value && !dnsDdRef.value.contains(e.target as Node)) {
    dnsDdOpen.value = false;
  }
}

onMounted(() => document.addEventListener('mousedown', onDnsDdOutside));
onUnmounted(() => document.removeEventListener('mousedown', onDnsDdOutside));

function setDnsPreset(key: string) {
  if (key === 'custom') return;
  if (vpnStore.settings.dns_remote === (key as never) && !(vpnStore.settings.dns_custom_doh ?? '').trim())
    return;
  vpnStore.updateSettings({ dns_remote: key as never, dns_custom_doh: '' });
  vpnStore.stageSplitChange();
}

function commitCustomDoh(value: string) {
  const trimmed = value.trim();
  if (!trimmed) {
    vpnStore.updateSettings({ dns_custom_doh: '' });
    vpnStore.stageSplitChange();
    return;
  }
  if (!/^https:\/\//.test(trimmed)) {
    pushToast('error', t('settings.dnsCustomInvalid'), t('settings.dnsCustomHint'), 4500);
    return;
  }
  vpnStore.updateSettings({ dns_custom_doh: trimmed });
  vpnStore.stageSplitChange();
}

function openCustomDns() {
  vpnStore.updateSettings({ dns_custom_doh: '' });
  vpnStore.stageSplitChange();
  requestAnimationFrame(() => {
    (dnsDdRef.value?.querySelector('.dns-custom-input') as HTMLInputElement | null)?.focus();
  });
}

function resetCustomDoh() {
  vpnStore.updateSettings({ dns_custom_doh: '' });
  vpnStore.stageSplitChange();
}

const processes = ref<InstalledApp[]>([]);
const loadingProcs = ref(false);
const procQuery = ref('');
const procSource = ref<'installed' | 'running'>('installed');
const runningProcs = ref<RunningProcess[]>([]);
const loadingRunning = ref(false);
const newApp = ref('');
const newProcess = ref('');
const newDomain = ref('');
const newIp = ref('');

const scanningGames = ref(false);
const detectedGames = ref<DetectedGame[]>([]);
const gameQuery = ref('');
const selectedGameKeys = ref(new Set<string>());

const openTemplate = ref('');
const blockReports = ref<BlockReport[]>([]);

const alwaysOnPending = ref(false);
const killSwitchPending = ref(false);
const startOnBootPending = ref(false);
const repairing = ref(false);

interface CoreInfo {
  found: boolean;
  version: string;
  sha256: string;
  path: string;
}

const coreInfo = ref<CoreInfo | null>(null);
const coreVersionStr = computed(() => (coreInfo.value && coreInfo.value.found ? coreInfo.value.version : null));
const { sections: sectionMeta } = useSettingsMeta(coreVersionStr);
const currentSection = computed(
  () => sectionMeta.value.find((s) => s.key === activeTab.value) ?? sectionMeta.value[0],
);
const copiedHash = ref(false);
let copyHashTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  invoke<CoreInfo>('core_info')
    .then((info) => {
      coreInfo.value = info;
    })
    .catch(() => {});
});

const coreShortHash = computed(() => {
  const hash = coreInfo.value?.sha256 ?? '';
  return hash ? `${hash.slice(0, 16)}…${hash.slice(-8)}` : '';
});

const telemetryDetailsOpen = ref(false);
const telemetryRowRef = ref<HTMLElement | null>(null);
const TM_NEVER = ['settings.tmNo1', 'settings.tmNo2', 'settings.tmNo3'];
const TELEMETRY_SAMPLE = [
  '{',
  '  "event": "connect_clicked",',
  '  "sessionId": "1737750000000-12345",   // random per launch',
  '  "appVersion": "0.5.0",',
  '  "os": "windows",',
  '  "props": {}',
  '}',
].join('\n');

async function copyCoreHash() {
  const hash = coreInfo.value?.sha256;
  if (!hash || copiedHash.value) return;
  try {
    await writeText(hash);
    copiedHash.value = true;
    if (copyHashTimer) clearTimeout(copyHashTimer);
    copyHashTimer = setTimeout(() => {
      copiedHash.value = false;
    }, 1600);
  } catch {}
}

const TELEGRAM_URL = 'https://t.me/wawityvpn';

async function openTelegram() {
  try {
    await openUrl(TELEGRAM_URL);
  } catch {}
}






const CFG_KEYS = ['wawity_settings', 'wawity_roles'] as const;

function buildConfigPayload(): Record<string, unknown> {
  const data: Record<string, unknown> = {
    app: 'wawity',
    schema: 2,
    exportedAt: new Date().toISOString(),
  };
  for (const key of CFG_KEYS) {
    const raw = localStorage.getItem(key);
    if (raw) data[key] = JSON.parse(raw);
  }
  return data;
}

async function exportConfig() {
  const path = await save({
    defaultPath: `wawity-config-${new Date().toISOString().slice(0, 10)}.wawity`,
    filters: [{ name: 'Wawity configuration', extensions: ['wawity'] }],
  });
  if (!path) return;
  try {
    await writeTextFile(path, JSON.stringify(buildConfigPayload(), null, 2));
    pushToast('success', t('settings.cfgSaved'), String(path), 4500);
  } catch (err) {
    pushToast('error', t('settings.cfgInvalid'), String(err), 5000);
  }
}

async function importConfigFile() {
  const selected = await open({
    multiple: false,
    filters: [{ name: 'Wawity configuration', extensions: ['wawity', 'json'] }],
  });
  if (typeof selected !== 'string' || !selected.trim()) return;
  try {
    const text = await readTextFile(selected);
    applyConfigPayload(text);
  } catch (err) {
    pushToast('error', t('settings.cfgInvalid'), String(err), 5000);
  }
}

function applyConfigPayload(text: string) {
  try {
    const data = JSON.parse(text) as Record<string, unknown>;
    if (data.app !== 'wawity') throw new Error('wrong file');
    let restored = false;
    for (const key of CFG_KEYS) {
      if (data[key]) {
        localStorage.setItem(key, JSON.stringify(data[key]));
        restored = true;
      }
    }
    if (!restored) throw new Error('empty config');
    window.location.reload();
  } catch (err) {
    pushToast('error', t('settings.cfgInvalid'), String(err), 5000);
  }
}

const wawityOnly = computed(() => vpnStore.settings.ui_style === 'wawity');

const sidebarStyleDesc = computed(() =>
  wawityOnly.value ? t('settings.sidebarStyleDesc') : t('settings.sidebarStyleLocked'),
);

const homeStatsStyleDesc = computed(() =>
  wawityOnly.value ? t('settings.homeStatsStyleDesc') : t('settings.homeStatsLocked'),
);

function setUiStyle(style: 'wawity' | 'material' | 'developer') {
  if (vpnStore.settings.ui_style === style) return;
  const next: Partial<AppSettings> = { ui_style: style };
  if (style !== 'wawity') {
    next.sidebar_style = 'basic';
    next.home_stats_style = 'basic';
  }
  vpnStore.updateSettings(next);
}

function setHomeStatsStyle(style: 'basic' | 'pill' | 'oversized' | 'signal' | 'spectrum') {
  if (vpnStore.settings.home_stats_style === style) return;
  vpnStore.updateSettings({ home_stats_style: style });
}

function setSidebarStyle(style: 'basic' | 'compact' | 'extra') {
  if (vpnStore.settings.sidebar_style === style) return;
  vpnStore.updateSettings({ sidebar_style: style });
}

const motionFancy = computed(() => motionLevelRef().value === 'fancy');

function setMotionMode(level: 'simple' | 'fancy') {
  if (motionLevelRef().value === level) return;
  setMotionLevel(level);
  vpnStore.updateSettings({ motion_level: level });
}
function boolSetting(key: BooleanSettingKey) {
  return computed<boolean>({
    get: () => vpnStore.settings[key] as boolean,
    set: (value: boolean) => vpnStore.updateSettings({ [key]: value } as Partial<AppSettings>),
  });
}

const AUTO_PING_CHOICES = [5, 15, 30, 60];
const AUTO_OFF_CHOICES = [15, 30, 60, 120];
const AUTO_OFF_MODES: AutoOffMode[] = ['off', 'timer', 'process'];

const autoPingMinutes = computed<number>({
  get: () => vpnStore.settings.auto_ping_minutes ?? 0,
  set: (value: number) => vpnStore.updateSettings({ auto_ping_minutes: value }),
});

const autoOffMode = ref<AutoOffMode>(vpnStore.autoOff.mode);
const autoOffMinutes = ref<number>(vpnStore.settings.auto_off_default_minutes || 30);
const autoOffProcess = ref(vpnStore.autoOff.process || '');

const autoOffStatus = computed(() => {
  if (vpnStore.autoOff.mode === 'timer') {
    return t('autoOff.armedTimer', { left: vpnStore.autoOffLabel });
  }
  if (vpnStore.autoOff.mode === 'process') {
    return t('autoOff.armedProcess', { app: appDisplayName(vpnStore.autoOff.process) });
  }
  return t('autoOff.none');
});

watch(
  () => vpnStore.autoOff.mode,
  (mode) => {
    autoOffMode.value = mode;
    if (mode === 'process') autoOffProcess.value = vpnStore.autoOff.process;
  },
);

const autoConnect = boolSetting('auto_connect');
const lanAccess = boolSetting('lan_access');
const multihopEnabled = boolSetting('multihop_enabled');
const streamerMode = boolSetting('streamer_mode');
const blockTrackers = boolSetting('block_trackers');
const notificationsEnabled = boolSetting('notifications');
const quantumResistant = boolSetting('quantum_resistant');
const liquidGlass = boolSetting('liquid_glass');
const discordRpc = boolSetting('discord_rpc');
const discordRpcShowServer = boolSetting('discord_rpc_show_server');
const discordRpcShowSub = boolSetting('discord_rpc_show_subscription');
const discordRpcShowCountry = boolSetting('discord_rpc_show_country');
const hotkeysEnabled = boolSetting('hotkeys_enabled');
const strictRoute = boolSetting('strict_route');
const dnsLeakGuard = boolSetting('dns_leak_guard');
const tunnelOwnTraffic = boolSetting('tunnel_own_traffic');
const allowInsecureTls = boolSetting('allow_insecure_tls');
const onlineGeo = boolSetting('online_geolocation');
const hwidEnabled = boolSetting('hwid_enabled');
const hwidCopied = ref(false);
let hwidCopyTimer: ReturnType<typeof setTimeout> | null = null;

const hwidValue = computed(() => vpnStore.hwid);
const hwidShort = computed(() =>
  vpnStore.hwid
    ? `${vpnStore.hwid.slice(0, 10)}…${vpnStore.hwid.slice(-8)}`
    : t('settings.deviceIdPending'),
);

async function copyHwid() {
  if (!vpnStore.hwid) return;
  try {
    await writeText(vpnStore.hwid);
    hwidCopied.value = true;
    if (hwidCopyTimer) clearTimeout(hwidCopyTimer);
    hwidCopyTimer = setTimeout(() => {
      hwidCopied.value = false;
    }, 1600);
  } catch {
    hwidCopied.value = false;
  }
}

async function resetHwid() {
  await vpnStore.resetHwid();
}

const bootstrapOptions: Array<AppSettings['bootstrap_dns']> = [
  'cloudflare',
  'quad9',
  'google',
  'mullvad',
  'dns_sbi',
  'dns_sby',
  'digitale',
  'yandex',
];

function setBootstrapDns(value: AppSettings['bootstrap_dns']) {
  vpnStore.updateSettings({ bootstrap_dns: value });
}

const recordingTarget = ref<'toggle' | 'panic' | 'overlay' | null>(null);

const hotkeyLabel = computed(() => {
  const combo = vpnStore.settings.hotkey_toggle;
  if (!combo) return t('settings.hotkeyNotSet');
  return combo.replace('CommandOrControl', 'Ctrl');
});

const panicLabel = computed(() => {
  const combo = vpnStore.settings.hotkey_panic;
  if (!combo) return t('settings.hotkeyNotSet');
  return combo.replace('CommandOrControl', 'Ctrl');
});

const overlayHotkeyLabel = computed(() => {
  const combo = vpnStore.settings.overlay_hotkey;
  if (!combo) return t('settings.hotkeyNotSet');
  return combo.replace('CommandOrControl', 'Ctrl');
});

const overlayEnabled = boolSetting('overlay_enabled');

function setOverlayScope(scope: AppSettings['overlay_scope']) {
  vpnStore.updateSettings({ overlay_scope: scope });
  if (scope === 'process' && runningProcs.value.length === 0) {
    void loadRunningProcesses();
  }
}

function setOverlayProcess(path: string) {
  vpnStore.updateSettings({ overlay_process: path });
}

function startHotkeyCapture(e: MouseEvent, target: 'toggle' | 'panic' | 'overlay') {
  recordingTarget.value = target;
  (e.currentTarget as HTMLElement).focus();
}

function stopHotkeyCapture() {
  recordingTarget.value = null;
}

function normalizeHotkeyCode(code: string): string | null {
  if (code.startsWith('Key')) return code.slice(3);
  if (code.startsWith('Digit')) return code.slice(5);
  if (/^F\d{1,2}$/.test(code)) return code;
  const map: Record<string, string> = {
    Space: 'Space',
    Home: 'Home',
    End: 'End',
    PageUp: 'PageUp',
    PageDown: 'PageDown',
    Insert: 'Insert',
    Delete: 'Delete',
    ArrowUp: 'Up',
    ArrowDown: 'Down',
    ArrowLeft: 'Left',
    ArrowRight: 'Right',
    Backquote: '`',
    Minus: '-',
    Equal: '=',
    BracketLeft: '[',
    BracketRight: ']',
    Backslash: '\\',
    Semicolon: ';',
    Quote: "'",
    Comma: ',',
    Period: '.',
    Slash: '/',
  };
  return map[code] ?? null;
}

function captureHotkey(e: KeyboardEvent) {
  if (!recordingTarget.value) return;
  e.preventDefault();
  e.stopPropagation();
  if (e.key === 'Escape') {
    recordingTarget.value = null;
    (e.currentTarget as HTMLElement).blur();
    return;
  }
  const mainKey = normalizeHotkeyCode(e.code);
  if (!mainKey) return;
  const parts: string[] = [];
  if (e.ctrlKey || e.metaKey) parts.push('CommandOrControl');
  if (e.altKey) parts.push('Alt');
  if (e.shiftKey) parts.push('Shift');
  if (parts.length === 0 && !/^F\d{1,2}$/.test(mainKey)) return;
  parts.push(mainKey);
  if (recordingTarget.value === 'panic') {
    vpnStore.updateSettings({ hotkey_panic: parts.join('+') });
  } else if (recordingTarget.value === 'overlay') {
    vpnStore.updateSettings({ overlay_hotkey: parts.join('+') });
  } else {
    vpnStore.updateSettings({ hotkey_toggle: parts.join('+') });
  }
  recordingTarget.value = null;
  (e.currentTarget as HTMLElement).blur();
}

function setServerView(view: 'list' | 'globe') {
  if (vpnStore.settings.server_view === view) return;
  vpnStore.updateSettings({ server_view: view });
}

function setServerGroup(group: 'country' | 'subscription') {
  if (vpnStore.settings.server_group === group) return;
  vpnStore.updateSettings({ server_group: group });
}

function setConnServers(mode: 'off' | 'inline' | 'sidebar') {
  if (vpnStore.settings.connection_servers === mode) return;
  vpnStore.updateSettings({ connection_servers: mode });
}


watch(
  () => vpnStore.settings.bypass_apps,
  (apps) => {
    fetchAppIcons([...apps]);
  },
  { immediate: true },
);

const killSwitchRowRef = ref<HTMLElement | null>(null);
const multihopRowRef = ref<HTMLElement | null>(null);
const alwaysOnRowRef = ref<HTMLElement | null>(null);
const flashTarget = ref<string | null>(null);
let flashTimer = 0;

onMounted(() => {
  const tabParam = route.query.tab;
  if (typeof tabParam === 'string' && tabs.some((tb) => tb.key === tabParam)) {
    activeTab.value = tabParam as TabKey;
  }
  const highlight = route.query.highlight;
  if (highlight === 'killswitch' || highlight === 'alwayson') {
    activeTab.value = 'security';
  } else if (highlight === 'multihop') {
    activeTab.value = 'connection';
  } else {
    return;
  }
  flashTarget.value = highlight;
  nextTick(() => {
    const el =
      highlight === 'killswitch'
        ? killSwitchRowRef.value
        : highlight === 'alwayson'
          ? alwaysOnRowRef.value
          : multihopRowRef.value;
    el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
  });
  flashTimer = window.setTimeout(() => {
    flashTarget.value = null;
  }, 1800);
});

onUnmounted(() => {
  if (flashTimer) window.clearTimeout(flashTimer);
});

const paneWrapRef = ref<HTMLElement | null>(null);
let paneResetTimer = 0;

function lockPaneHeight() {
  const wrap = paneWrapRef.value;
  if (!wrap) return;
  if (paneResetTimer) {
    window.clearTimeout(paneResetTimer);
    paneResetTimer = 0;
  }
  wrap.style.height = `${wrap.offsetHeight}px`;
  wrap.classList.add('pane-wrap--animating');
}

function growPaneHeight(el: Element) {
  const wrap = paneWrapRef.value;
  if (!wrap) return;
  const from = wrap.offsetHeight;
  const to = (el as HTMLElement).offsetHeight;
  if (to === from) {
    finishPaneResize();
    return;
  }
  wrap.style.height = `${from}px`;
  requestAnimationFrame(() => {
    wrap.style.height = `${to}px`;
    paneResetTimer = window.setTimeout(finishPaneResize, 380);
  });
}

function finishPaneResize() {
  const wrap = paneWrapRef.value;
  if (!wrap) return;
  wrap.style.height = '';
  wrap.classList.remove('pane-wrap--animating');
  paneResetTimer = 0;
}

watch(
  () => route.query.tab,
  (tabParam) => {
    if (typeof tabParam === 'string' && tabs.some((tb) => tb.key === tabParam)) {
      activeTab.value = tabParam as TabKey;
    }
  },
);

watch(
  () => route.query.highlight,
  (highlight) => {
    if (highlight !== 'killswitch' && highlight !== 'alwayson' && highlight !== 'multihop') return;
    activeTab.value = highlight === 'multihop' ? 'connection' : 'security';
    flashTarget.value = highlight;
    nextTick(() => {
      const el =
        highlight === 'killswitch'
          ? killSwitchRowRef.value
          : highlight === 'alwayson'
            ? alwaysOnRowRef.value
            : multihopRowRef.value;
      el?.scrollIntoView({ behavior: 'smooth', block: 'center' });
    });
    if (flashTimer) window.clearTimeout(flashTimer);
    flashTimer = window.setTimeout(() => {
      flashTarget.value = null;
    }, 1800);
  },
);

const filteredProcs = computed(() => {
  const q = procQuery.value.trim().toLowerCase();
  if (!q) return processes.value;
  return processes.value.filter(
    (p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q),
  );
});

const filteredRunning = computed(() => {
  const q = procQuery.value.trim().toLowerCase();
  if (!q) return runningProcs.value;
  return runningProcs.value.filter(
    (p) => p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q),
  );
});

watch(
  [overlayEnabled, () => vpnStore.settings.overlay_scope],
  ([enabled, scope]) => {
    if (enabled && scope === 'process' && runningProcs.value.length === 0) {
      void loadRunningProcesses();
    }
  },
  { immediate: true },
);

const bypassSet = computed(() => new Set(vpnStore.settings.bypass_apps));
function isBypassed(path: string): boolean {
  return bypassSet.value.has(path);
}

const guardPending = ref(false);
const protectQuery = ref('');
const APP_PROTECTION_OPEN_KEY = 'wawity_app_protection_open';
const appProtectionOpen = ref(readStoredFlag(APP_PROTECTION_OPEN_KEY, true));

                                                                             
function readStoredFlag(key: string, fallback: boolean): boolean {
  try {
    const raw = localStorage.getItem(key);
    return raw === null ? fallback : raw === '1';
  } catch {
    return fallback;
  }
}

function persistFlag(key: string, value: boolean) {
  try {
    localStorage.setItem(key, value ? '1' : '0');
  } catch {}
}

watch(appProtectionOpen, (v) => persistFlag(APP_PROTECTION_OPEN_KEY, v));

function toggleAppProtection() {
  appProtectionOpen.value = !appProtectionOpen.value;
                                                                           
  if (appProtectionOpen.value && runningProcs.value.length === 0) {
    void loadRunningProcesses();
  }
}

const blockedSet = computed(() => new Set(vpnStore.settings.blocked_apps));
const blockedAppRows = computed(() =>
  vpnStore.settings.blocked_apps.map((path) => ({
    path,
    name: appDisplayName(path),
  })),
);
const protectCandidates = computed(() => {
  const q = protectQuery.value.trim().toLowerCase();
  return runningProcs.value
    .filter((p) => {
      if (q) return p.name.toLowerCase().includes(q) || p.path.toLowerCase().includes(q);
      return true;
    })
    .slice(0, 200);
});

async function toggleGuard() {
  if (guardPending.value) return;
  const next = !vpnStore.settings.guard_enabled;
  if (next) {
    const ok = await askConfirm({
      title: t('settings.confirmGuardOnTitle'),
      description: t('settings.confirmGuardOnDesc'),
      confirmLabel: t('settings.confirmGuardOnAction'),
      cancelLabel: t('settings.confirmCancel'),
      danger: true,
    });
    if (!ok) return;
  }
  guardPending.value = true;
  const success = await vpnStore.setGuardEnabled(next);
  guardPending.value = false;
  if (success) {
    pushToast(
      next ? 'warning' : 'info',
      next ? t('toast.guardEnabled') : t('toast.guardDisabled'),
      next ? t('toast.guardEnabledDesc') : t('toast.guardDisabledDesc'),
    );
  }
}

async function toggleBlockedApp(path: string) {
  if (blockedSet.value.has(path)) {
    await vpnStore.removeBlockedApp(path);
  } else {
    await vpnStore.addBlockedApp(path);
  }
}

function appDisplayName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

function autoOffPresetLabel(minutes: number): string {
  if (minutes === 15) return t('autoOff.min15');
  if (minutes === 30) return t('autoOff.min30');
  if (minutes === 60) return t('autoOff.min60');
  return t('autoOff.min120');
}

async function chooseAutoOffMode(mode: AutoOffMode) {
  autoOffMode.value = mode;
  if (mode === 'off') {
    await vpnStore.disarmAutoOff();
    return;
  }
  if (vpnStore.autoOffArmed && vpnStore.autoOff.mode !== mode) {
    await vpnStore.disarmAutoOff();
  }
  if (mode === 'process' && processes.value.length === 0) {
    await loadProcesses();
  }
}

function armAutoOffMinutes(minutes: number) {
  const safe = Math.max(1, Math.min(10080, Math.round(Number(minutes) || 0)));
  autoOffMinutes.value = safe;
  vpnStore.updateSettings({ auto_off_default_minutes: safe });
  vpnStore.armAutoOffTimer(safe);
}

function armCustomAutoOff() {
  const raw = Number(autoOffMinutes.value);
  if (!Number.isFinite(raw) || raw < 1) return;
  armAutoOffMinutes(raw);
}

async function armProcessAutoOff() {
  const target = autoOffProcess.value.trim();
  if (!target) return;
  await vpnStore.armAutoOffProcess(target);
}

async function disableAutoOff() {
  await vpnStore.disarmAutoOff();
  autoOffMode.value = 'off';
}

async function browseFile() {
  try {
    const selected = await open({
      multiple: false,
      filters: [{ name: 'Executable', extensions: ['exe'] }],
    });
    if (typeof selected === 'string' && selected.trim()) {
      await vpnStore.addBypassApp(selected.trim());
    }
  } catch {}
}

async function addAppManual() {
  const path = newApp.value.trim();
  if (!path) return;
  await vpnStore.addBypassApp(path);
  newApp.value = '';
}

async function removeApp(path: string) {
  await vpnStore.removeBypassApp(path);
}

async function toggleProcess(path: string) {
  if (bypassSet.value.has(path)) {
    await vpnStore.removeBypassApp(path);
  } else {
    await vpnStore.addBypassApp(path);
  }
}

async function loadProcesses() {
  if (procSource.value === 'running') {
    await loadRunningProcesses();
    return;
  }
  loadingProcs.value = true;
  try {
    const found = await invoke<InstalledApp[]>('list_installed_apps');
    processes.value = found;
    fetchAppIcons(found.map((app) => app.path));
  } catch {
    processes.value = [];
  } finally {
    loadingProcs.value = false;
  }
}

async function loadRunningProcesses() {
  loadingRunning.value = true;
  try {
    const found = await invoke<RunningProcess[]>('list_processes');
                                                                           
                                 
    runningProcs.value = found.filter(
      (p) => !/wawity|sing-box/i.test(p.name),
    );
    fetchAppIcons(runningProcs.value.map((p) => p.path));
  } catch {
    runningProcs.value = [];
  } finally {
    loadingRunning.value = false;
  }
}

async function setProcSource(source: 'installed' | 'running') {
  procSource.value = source;
  procQuery.value = '';
  await loadProcesses();
}

async function switchToProcess() {
  splitTab.value = 'process';
  if (procSource.value === 'running') {
    if (runningProcs.value.length === 0) {
      await loadRunningProcesses();
    }
    return;
  }
  if (processes.value.length === 0) {
    await loadProcesses();
  }
}

async function scanGames() {
  if (scanningGames.value) return;
  scanningGames.value = true;
  try {
    const games = await invoke<DetectedGame[]>('scan_installed_games');
    detectedGames.value = games;
    fetchAppIcons(games.map((g) => g.exePaths[0]).filter(Boolean));
    selectedGameKeys.value.clear();
    for (const g of games) {
      if (g.recommended) selectedGameKeys.value.add(g.key);
    }
    if (games.length === 0) {
      pushToast('info', t('toast.noGamesFound'), t('toast.noGamesFoundDesc'));
    } else {
      pushToast(
        'success',
        t('toast.scanComplete'),
        t('toast.scanCompleteDesc', { count: games.length }),
      );
    }
  } catch (e) {
    pushToast('error', t('toast.scanFailed'), String(e), 6000);
  } finally {
    scanningGames.value = false;
  }
}

function toggleGameSelection(key: string) {
  if (selectedGameKeys.value.has(key)) {
    selectedGameKeys.value.delete(key);
  } else {
    selectedGameKeys.value.add(key);
  }
}

const filteredGames = computed(() => {
  const q = gameQuery.value.trim().toLowerCase();
  if (!q) return detectedGames.value;
  return detectedGames.value.filter(
    (game) =>
      game.displayName.toLowerCase().includes(q) ||
      game.launcher.toLowerCase().includes(q) ||
      game.exePaths.some((path) => path.toLowerCase().includes(q)),
  );
});

function selectAllGames() {
  for (const game of filteredGames.value) {
    selectedGameKeys.value.add(game.key);
  }
}

function chooseSplitMode(mode: SplitModeKey) {
  vpnStore.setSplitMode(mode);
}

function isTemplateOn(id: string) {
  return vpnStore.settings.split_templates.includes(id);
}

function templateItems(tpl: SplitTemplateDef) {
  return tpl.matchNames ?? tpl.domains;
}

function toggleTemplateHelp(id: string) {
  openTemplate.value = openTemplate.value === id ? '' : id;
}

async function runDetect() {
  const reports = await vpnStore.detectBlockedServices();
  if (!reports) return;
  blockReports.value = reports;
  const blocked = reports.filter((report) => report.blocked).map((report) => report.domain);
  vpnStore.applySmartDetectedDomains(blocked);
  if (blocked.length === 0) {
    pushToast('info', t('settings.smartClean'), t('settings.smartCleanDesc'));
    return;
  }
  pushToast(
    'success',
    t('settings.smartFound'),
    t('settings.smartFoundDesc', { count: blocked.length }),
  );
}

function submitProcess() {
  const raw = newProcess.value;
  if (!raw.trim()) return;
  if (vpnStore.addSplitProcess(raw)) {
    newProcess.value = '';
    return;
  }
  pushToast('error', t('settings.invalidProcess'), t('settings.invalidProcessDesc'));
}

async function submitDomain() {
  const raw = newDomain.value;
  if (!raw.trim()) return;
  const ok = await vpnStore.addSplitDomain(raw);
  if (ok) {
    newDomain.value = '';
  } else {
    pushToast('error', t('settings.invalidDomain'), raw, 4000);
  }
}

async function submitIp() {
  const raw = newIp.value;
  if (!raw.trim()) return;
  const ok = await vpnStore.addSplitIp(raw);
  if (ok) {
    newIp.value = '';
  } else {
    pushToast('error', t('settings.invalidIp'), raw, 4000);
  }
}

async function addMatchingApps(names: string[]) {
  if (processes.value.length === 0) {
    await loadProcesses();
  }
  const wanted = new Set(names.map((name) => name.toLowerCase()));
  const paths = processes.value
    .filter((app) => wanted.has(appDisplayName(app.path).toLowerCase()))
    .map((app) => app.path);
  if (paths.length > 0) {
    await vpnStore.addBypassApps(paths);
  }
  return paths.length;
}

async function dropMatchingApps(names: string[]) {
  const wanted = new Set(names.map((name) => name.toLowerCase()));
  const doomed = vpnStore.settings.bypass_apps.filter((path) =>
    wanted.has(appDisplayName(path).toLowerCase()),
  );
  for (const path of doomed) {
    await removeApp(path);
  }
}

async function toggleTemplate(tpl: SplitTemplateDef) {
  if (isTemplateOn(tpl.id)) {
    vpnStore.disableSplitTemplate(tpl.id, tpl.domains);
    if (tpl.matchNames) {
      await dropMatchingApps(tpl.matchNames);
    }
    return;
  }
  vpnStore.enableSplitTemplate(tpl.id, tpl.domains);
  if (tpl.matchNames) {
    const added = await addMatchingApps(tpl.matchNames);
    if (added === 0) {
      pushToast('info', t('settings.tplNoClients'), t('settings.tplNoClientsDesc'));
    }
  }
}

async function addSelectedGames() {
  const paths: string[] = [];
  for (const game of detectedGames.value) {
    if (!selectedGameKeys.value.has(game.key)) continue;
    paths.push(...game.exePaths);
  }

  const addedCount = await vpnStore.addBypassApps(paths);
  if (addedCount > 0) {
    pushToast('success', t('toast.appsAdded'), t('toast.appsAddedDesc', { count: addedCount }));
  } else {
    pushToast('info', t('toast.nothingToAdd'), t('toast.nothingToAddDesc'));
  }

  detectedGames.value = [];
  selectedGameKeys.value.clear();
}

async function toggleKillSwitch() {
  if (killSwitchPending.value) return;
  const turningOff = vpnStore.settings.kill_switch;
  if (turningOff) {
    const ok = await askConfirm({
      title: t('settings.confirmKillSwitchOffTitle'),
      description: t('settings.confirmKillSwitchOffDesc'),
      confirmLabel: t('settings.confirmKillSwitchOffAction'),
      cancelLabel: t('settings.confirmCancel'),
      danger: true,
    });
    if (!ok) return;
  }

  killSwitchPending.value = true;
  const success = await vpnStore.setKillSwitch(!turningOff);
  killSwitchPending.value = false;
  if (!success) {
                                                                    
    await vpnStore.refreshStatus();
  }
}

async function toggleAlwaysOn() {
  if (alwaysOnPending.value) return;
  const next = !vpnStore.settings.always_on;

  const ok = await askConfirm({
    title: next
      ? t('settings.confirmAlwaysOnEnableTitle')
      : t('settings.confirmAlwaysOnDisableTitle'),
    description: next
      ? t('settings.confirmAlwaysOnEnableDesc')
      : t('settings.confirmAlwaysOnDisableDesc'),
    confirmLabel: next
      ? t('settings.confirmAlwaysOnEnableAction')
      : t('settings.confirmAlwaysOnDisableAction'),
    cancelLabel: t('settings.confirmCancel'),
    danger: true,
  });
  if (!ok) return;

  alwaysOnPending.value = true;
  const success = await vpnStore.setAlwaysOn(next);
  alwaysOnPending.value = false;

  if (success) {
    pushToast(
      next ? 'warning' : 'info',
      next ? t('toast.alwaysOnEnabled') : t('toast.alwaysOnDisabled'),
      next ? t('toast.alwaysOnEnabledDesc') : t('toast.alwaysOnDisabledDesc'),
    );
  }
}

async function runRepair() {
  if (repairing.value) return;

  const ok = await askConfirm({
    title: t('settings.confirmRepairTitle'),
    description: t('settings.confirmRepairDesc'),
    confirmLabel: t('settings.confirmRepairAction'),
    cancelLabel: t('settings.confirmCancel'),
    danger: true,
  });
  if (!ok) return;

  repairing.value = true;
  try {
    await invoke('repair_network');
    await vpnStore.refreshStatus();
  } finally {
    repairing.value = false;
  }
}

async function toggleStartOnBoot() {
  if (startOnBootPending.value) return;
  const nextValue = !vpnStore.settings.start_on_boot;
  startOnBootPending.value = true;
  const ok = await vpnStore.setStartOnBoot(nextValue);
  startOnBootPending.value = false;

  if (ok) {
    pushToast(
      nextValue ? 'success' : 'info',
      nextValue ? t('toast.startupEnabled') : t('toast.startupDisabled'),
      nextValue ? t('toast.startupEnabledDesc') : t('toast.startupDisabledDesc'),
    );
  }
}

function changeLanguage(lang: 'en' | 'ru') {
  if (vpnStore.settings.language === lang) return;
  vpnStore.updateSettings({ language: lang });
}

async function reset() {
  const ok = await askConfirm({
    title: t('settings.confirmResetTitle'),
    description: t('settings.confirmResetDesc'),
    confirmLabel: t('settings.confirmResetAction'),
    cancelLabel: t('settings.confirmCancel'),
    danger: true,
  });
  if (!ok) return;

  if (vpnStore.settings.start_on_boot) {
    await vpnStore.setStartOnBoot(false);
  }
  vpnStore.resetSettings();
}

const DPI_MODES = ['off', 'soft', 'medium', 'hard'];

const dpiHint = computed(() => {
  const mode = vpnStore.settings.dpi_profile || 'off';
  return t('settings.dpiHint' + mode.charAt(0).toUpperCase() + mode.slice(1));
});

function dpiLabel(mode: string) {
  return t('settings.dpi' + mode.charAt(0).toUpperCase() + mode.slice(1));
}

function setDpi(mode: string) {
  vpnStore.updateSettings({ dpi_profile: mode as never });
}

function onRetries(event: Event) {
  const raw = Number((event.target as HTMLInputElement).value);
  const safe = Number.isFinite(raw) ? Math.max(0, Math.min(5, Math.round(raw))) : 2;
  vpnStore.updateSettings({ failover_retries: safe });
}

const look = useAppearance();
const homeLookOpen = ref(false);
const accentModalOpen = ref(false);
const parallaxModalOpen = ref(false);
const accentNow = computed(() => accentHex(look.state.accent, look.state.accentCustom));

function onAccentPick(e: Event) {
  look.state.accentCustom = (e.target as HTMLInputElement).value;
  look.state.accent = 'custom';
}

const splitCtx: SplitContext = {
  SPLIT_TEMPLATES,
  splitTab,
  openTemplate,
  blockReports,
  newApp,
  newProcess,
  newDomain,
  newIp,
  procSource,
  procQuery,
  loadingProcs,
  loadingRunning,
  filteredProcs,
  filteredRunning,
  scanningGames,
  detectedGames,
  filteredGames,
  selectedGameKeys,
  gameQuery,
  appIcons,
  chooseSplitMode,
  runDetect,
  isTemplateOn,
  templateItems,
  toggleTemplate,
  toggleTemplateHelp,
  switchToProcess,
  browseFile,
  addAppManual,
  removeApp,
  submitProcess,
  setProcSource,
  loadProcesses,
  isBypassed,
  toggleProcess,
  scanGames,
  selectAllGames,
  toggleGameSelection,
  addSelectedGames,
  submitDomain,
  submitIp,
  appDisplayName,
};

onMounted(() => loadAllPresetFonts());
</script>

<style scoped>.page {
  display: flex;
  flex-direction: column;
  gap: 16px;
  max-width: 760px;
  margin: 0 auto;
}

.settings-shell {
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}

.settings-shell--dev {
  container-type: inline-size;
  gap: 0;
}

.settings-main {
  display: flex;
  flex-direction: column;
  gap: 12px;
  min-width: 0;
}


.page-header {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.page-title {
  font-size: 22px;
  font-weight: 600;
  letter-spacing: -0.02em;
}
.page-sub {
  font-size: 13px;
  color: rgba(235, 238, 250, 0.55);
}
.seg {
  display: flex;
  gap: 4px;
  
  padding: 0 0 12px;
  border-radius: 0;
  align-self: center;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  box-shadow: none;
}

.seg--wrap {
  flex-wrap: wrap;
  justify-content: flex-end;
  max-width: 320px;
  row-gap: 4px;
  border-radius: 16px;
}

.seg--wrap .seg-btn {
  flex: 1 1 0;
  justify-content: center;
  min-width: 0;
}


.hwid-panel {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 10px;
  padding: 14px 16px;
  border-radius: 12px;
  border: 1px solid var(--border);
  background: transparent;
}

.hwid-label {
  font-family: var(--font-label);
  font-size: 9px;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--muted-foreground);
}

.hwid-line {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px 12px;
  flex-wrap: wrap;
}


.hwid-value {
  flex: 1 1 190px;
  min-width: 0;
  font-family: var(--font-mono);
  font-size: 13px;
  letter-spacing: -0.01em;
  color: var(--paper);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  user-select: all;
}

.hwid-actions {
  display: flex;
  gap: 8px;
  flex-shrink: 0;
  flex-wrap: wrap;
  justify-content: flex-end;
}

.hwid-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 30px;
  padding: 0 12px;
  border-radius: 8px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background 200ms ease,
    color 200ms ease,
    border-color 200ms ease;
}

.hwid-btn:hover:not(:disabled) {
  background: color-mix(in oklch, var(--paper) 6%, transparent);
  border-color: var(--input);
  color: var(--paper);
}

.hwid-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.seg-btn {
  display: flex;
  align-items: center;
  gap: 0;
  height: 36px;
  
  padding: 0 12px;
  border-radius: 9999px;
  
  border: 0;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background 260ms ease,
    color 260ms ease,
    box-shadow 260ms ease,
    gap 340ms cubic-bezier(0.34, 1.2, 0.64, 1),
    padding 340ms cubic-bezier(0.34, 1.2, 0.64, 1);
}

.seg-btn svg {
  flex-shrink: 0;
}

.seg-btn:hover {
  color: var(--foreground);
  background: color-mix(in oklch, var(--foreground) 6%, transparent);
}


.seg-btn--active {
  padding: 0 14px;
  
  gap: 10px;
  background: var(--foreground);
  color: var(--background);
  box-shadow: none;
}



.seg-label-wrap {
  display: grid;
  grid-template-columns: 0fr;
  min-width: 0;
  max-width: 0;
  overflow: hidden;
  transition:
    grid-template-columns 340ms cubic-bezier(0.34, 1.2, 0.64, 1),
    max-width 340ms cubic-bezier(0.34, 1.2, 0.64, 1);
}

.seg-btn--active .seg-label-wrap {
  grid-template-columns: 1fr;
  max-width: 22ch;
}

.seg-label {
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  padding-left: 7px;
  opacity: 0;
  transform: translateX(-6px);
  transition:
    opacity 220ms ease,
    transform 340ms cubic-bezier(0.34, 1.2, 0.64, 1);
}

.seg-btn--active .seg-label {
  opacity: 1;
  transform: translateX(0);
}
.pane-wrap {
  transition: height 320ms cubic-bezier(0.22, 1, 0.36, 1);
}

.pane-wrap--animating {
  overflow: hidden;
}

@media (prefers-reduced-motion: reduce) {
  .pane-wrap {
    transition: none;
  }
}

.pane-enter-active {
  animation: paneInFancy 240ms cubic-bezier(0.34, 1.3, 0.64, 1) both;
}

.pane-leave-active {
  animation: paneOutFancy 110ms ease both;
}

@keyframes paneInFancy {
  from { opacity: 0; transform: translateY(12px) scale(0.99); }
  to { opacity: 1; transform: none; }
}

@keyframes paneOutFancy {
  from { opacity: 1; }
  to { opacity: 0; transform: translateY(-6px) scale(0.995); }
}

html.motion-fancy .pane-enter-active {
  animation-name: paneInBlur;
}

html.motion-fancy .pane-leave-active {
  animation-duration: 130ms;
}

@keyframes paneInBlur {
  from { opacity: 0; transform: translateY(14px); filter: blur(5px); }
  60% { filter: blur(2px); }
  to { opacity: 1; transform: none; filter: blur(0); }
}

.card {
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
  backdrop-filter: none;
  box-shadow: none;
  overflow: visible;
}

.about-stack {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.tg-banner {
  display: flex;
  align-items: center;
  gap: 13px;
  width: 100%;
  padding: 13px 16px;
  font-family: inherit;
  text-align: left;
  cursor: pointer;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  border-radius: 0;
  background: transparent;
  transition: background 0.18s ease;
}

.tg-banner:hover,
.tg-banner:focus-visible {
  background: color-mix(in srgb, var(--ember) 5.5%, transparent);
}

.tg-banner__icon {
  flex: none;
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: 10px;
  color: var(--paper);
  background: linear-gradient(145deg, var(--ember) 0%, var(--ember-deep) 100%);
  box-shadow: 0 2px 12px color-mix(in srgb, var(--ember) 30%, transparent);
}

.tg-banner__text {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tg-banner__title {
  font-family: var(--font-display);
  font-size: 14.5px;
  font-weight: 400;
  letter-spacing: -0.015em;
  color: var(--foreground);
}

.tg-banner__desc {
  font-size: 12px;
  line-height: 1.45;
  color: var(--muted-foreground);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.tg-banner__side {
  flex: none;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 5px;
}

.tg-banner__tag {
  font-family: var(--font-mono);
  font-size: 10.5px;
  padding: 2px 8px;
  border-radius: 999px;
  color: var(--ember-soft);
  border: 1px solid color-mix(in srgb, var(--ember) 32%, transparent);
  background: color-mix(in srgb, var(--ember) 7%, transparent);
}

.tg-banner__cta {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 11px;
  color: var(--ember-soft);
  transition: transform 0.18s ease, color 0.18s ease;
}

.tg-banner:hover .tg-banner__cta {
  transform: translateX(2px);
  color: var(--ember);
}

.about-link {
  font-size: 11.5px;
  color: #ff7a5c;
  text-decoration: none;
}

.about-link:hover {
  text-decoration: underline;
}
.about-row--clickable {
  width: 100%;
  background: none;
  border: none;
  text-align: left;
  font-family: inherit;
  cursor: pointer;
}
.about-row--clickable:hover .about-value {
  color: #ffb09c;
}

.tl-badge {
  display: inline-block;
  margin-left: 8px;
  padding: 1px 7px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: rgba(0, 0, 0, 0.25);
  color: rgba(235, 238, 250, 0.45);
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  vertical-align: middle;
}

.tl-badge--on {
  border-color: rgba(255, 176, 90, 0.4);
  background: rgba(255, 176, 90, 0.12);
  color: #ffc07a;
}


.tl-badge--ember {
  border-color: color-mix(in oklch, var(--ember) 45%, transparent);
  background: color-mix(in oklch, var(--ember) 12%, transparent);
  color: var(--ember-soft);
}

.row-icon--on {
  color: var(--ember-soft);
}

.telemetry-details-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 9px 18px;
  border: none;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  background: rgba(0, 0, 0, 0.16);
  color: rgba(235, 238, 250, 0.5);
  font-size: 11px;
  font-family: inherit;
  cursor: pointer;
  transition:
    color 160ms,
    background 160ms;
}

.telemetry-details-btn:hover {
  color: #ffb09c;
  background: rgba(0, 0, 0, 0.26);
}

.telemetry-details {
  display: flex;
  flex-direction: column;
  gap: 10px;
  align-items: stretch;
  justify-content: flex-start;
  padding: 14px 18px;
}

.tm-list {
  margin: 0;
  padding: 0 0 0 16px;
  font-size: 11px;
  line-height: 1.55;
  color: rgba(235, 238, 250, 0.62);
}

.tm-list--never {
  color: rgba(235, 238, 250, 0.38);
}

.tm-payload {
  margin: 0;
  padding: 10px 12px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.07);
  background: rgba(0, 0, 0, 0.3);
  color: rgba(206, 190, 255, 0.75);
  font-size: 10.5px;
  line-height: 1.5;
  overflow-x: auto;
  white-space: pre;
}

.tm-note {
  font-size: 10.5px;
}
.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 17px 0;
  border-bottom: 1px solid var(--border);
  transition: background 180ms ease;
  content-visibility: auto;
  contain-intrinsic-size: auto 58px;
}

.setting-row:last-child {
  border-bottom: none;
}

.setting-row--flash {
  animation: settingFlash 1.8s ease;
}

@keyframes settingFlash {
  0%,
  100% {
    background: transparent;
  }
  20%,
  60% {
    background: color-mix(in srgb, var(--ember) 14%, transparent);
  }
}

.nested-setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 12px 18px 12px 38px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  background: rgba(0, 0, 0, 0.14);
}

.nested-reveal-enter-active {
  transition: all 220ms ease;
}
.nested-reveal-leave-active {
  transition: all 150ms ease;
}
.nested-reveal-enter-from,
.nested-reveal-leave-to {
  opacity: 0;
  transform: translateY(-6px);
}


html.motion-simple .nested-reveal-enter-active,
html.motion-simple .nested-reveal-leave-active {
  transition: none;
}
html.motion-simple .nested-reveal-enter-from,
html.motion-simple .nested-reveal-leave-to {
  opacity: 1;
  transform: none;
}
@media (prefers-reduced-motion: reduce) {
  .nested-reveal-enter-active,
  .nested-reveal-leave-active {
    transition: none;
  }
}

.row-left {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  min-width: 0;
}
.row-icon {
  color: rgba(235, 238, 250, 0.55);
  flex-shrink: 0;
  margin-top: 2px;
}
.row-icon--danger {
  color: var(--ember-soft);
}
.row-icon--nested {
  color: rgba(235, 238, 250, 0.4);
}
.row-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.row-title {
  font-family: var(--font-display);
  font-size: 14.5px;
  font-weight: 400;
  letter-spacing: -0.015em;
}
.row-desc {
  font-size: 12px;
  line-height: 1.5;
  color: var(--muted-foreground);
  max-width: 52ch;
}
.row-select {
  flex-shrink: 0;
  min-width: 132px;
  padding: 7px 10px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.04);
  color: rgba(235, 238, 250, 0.9);
  font-size: 12.5px;
  font-family: inherit;
  outline: none;
  cursor: pointer;
  transition:
    border-color 0.16s ease,
    background 0.16s ease;
}
.row-select:hover {
  background: rgba(255, 255, 255, 0.07);
}
.row-select:focus-visible {
  border-color: color-mix(in srgb, var(--ember) 55%, transparent);
}
.row-select option {
  background: #14161f;
  color: rgba(235, 238, 250, 0.9);
}

.autooff-modes {
  display: flex;
  flex-shrink: 0;
  gap: 3px;
  padding: 3px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.04);
}

.autooff-mode-btn {
  height: 28px;
  padding: 0 9px;
  border-radius: 7px;
  border: none;
  background: transparent;
  color: rgba(235, 238, 250, 0.48);
  font: inherit;
  font-size: 11px;
  font-weight: 500;
  white-space: nowrap;
  cursor: pointer;
  transition:
    color 150ms,
    background 150ms;
}

.autooff-mode-btn:hover {
  color: rgba(235, 238, 250, 0.85);
}

.autooff-mode-btn--active {
  color: var(--foreground);
  background: rgba(255, 255, 255, 0.1);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.09);
}

.autooff-panel {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding: 12px 18px 12px 46px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  background: rgba(0, 0, 0, 0.14);
}

.autooff-presets {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 5px;
}

.autooff-preset {
  height: 30px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.035);
  color: rgba(235, 238, 250, 0.62);
  font: inherit;
  font-size: 11.5px;
  cursor: pointer;
  transition:
    color 150ms,
    background 150ms,
    border-color 150ms;
}

.autooff-preset:hover,
.autooff-preset--active {
  color: #ffc0af;
  border-color: color-mix(in srgb, var(--ember) 35%, transparent);
  background: color-mix(in srgb, var(--ember) 12%, transparent);
}

.autooff-line {
  display: flex;
  align-items: center;
  gap: 6px;
}

.autooff-input {
  flex: 1;
  min-width: 0;
  height: 32px;
  padding: 0 10px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.04);
  color: var(--foreground);
  font: inherit;
  font-size: 12px;
  outline: none;
}

.autooff-input:focus {
  border-color: color-mix(in srgb, var(--ember) 50%, transparent);
}

.autooff-app-select {
  flex: 1;
  min-width: 0;
}

.autooff-apply,
.autooff-refresh,
.autooff-cancel {
  flex-shrink: 0;
  height: 32px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.055);
  color: rgba(235, 238, 250, 0.78);
  font: inherit;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
  transition:
    color 150ms,
    background 150ms,
    border-color 150ms;
}

.autooff-apply {
  padding: 0 13px;
  border-color: color-mix(in srgb, var(--ember) 30%, transparent);
  background: color-mix(in srgb, var(--ember) 12%, transparent);
  color: #ffc0af;
}

.autooff-refresh {
  display: grid;
  place-items: center;
  width: 32px;
}

.autooff-apply:hover,
.autooff-refresh:hover {
  background: rgba(255, 255, 255, 0.1);
}

.autooff-apply:disabled,
.autooff-refresh:disabled {
  opacity: 0.45;
  cursor: default;
}

.autooff-active {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 9px 18px 9px 46px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  background: rgba(94, 230, 154, 0.045);
}

.autooff-active-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #5ee69a;
  box-shadow: 0 0 10px rgba(94, 230, 154, 0.55);
}

.autooff-active-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 11.5px;
  color: rgba(235, 238, 250, 0.7);
}

.autooff-cancel {
  height: 27px;
  padding: 0 9px;
  color: #ff9da5;
  border-color: rgba(255, 138, 146, 0.22);
  background: rgba(255, 138, 146, 0.06);
}

.autooff-cancel:hover {
  background: rgba(255, 138, 146, 0.12);
}


.toggle {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 50%;
  border: 1px solid var(--input);
  background: transparent;
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background 200ms ease,
    border-color 200ms ease,
    transform 160ms ease;
}


.toggle:hover:not(:disabled) {
  border-color: var(--foreground);
  background: color-mix(in oklch, var(--foreground) 18%, transparent);
}


.toggle--on:hover:not(:disabled) {
  background: color-mix(in oklch, var(--foreground) 84%, transparent);
  border-color: transparent;
}

.toggle--accent:hover:not(:disabled) {
  background: color-mix(in oklch, var(--ember) 84%, transparent);
  border-color: transparent;
}

.toggle:active:not(:disabled) {
  transform: scale(0.92);
}

.toggle:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.toggle--on {
  background: var(--foreground);
  border-color: var(--foreground);
}

.toggle--accent {
  background: var(--ember);
  border-color: var(--ember);
}


.toggle-thumb {
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--background);
  transform: scale(0.5);
  opacity: 0;
  transition:
    transform 220ms cubic-bezier(0.34, 1.5, 0.64, 1),
    opacity 160ms ease;
}

.toggle-thumb--on {
  transform: scale(1);
  opacity: 1;
}

.toggle--accent .toggle-thumb {
  color: #fff;
}


.toggle-thumb svg path {
  stroke-dasharray: 22;
  stroke-dashoffset: 22;
  transition: stroke-dashoffset 300ms cubic-bezier(0.22, 1, 0.36, 1);
}
.toggle-thumb--on svg path {
  stroke-dashoffset: 0;
  transition: stroke-dashoffset 340ms cubic-bezier(0.19, 1, 0.22, 1);
}


html.motion-simple .toggle-thumb,
html.motion-simple .toggle-thumb--on {
  transform: none;
  opacity: 0;
  transition: opacity 120ms linear;
}
html.motion-simple .toggle-thumb--on {
  opacity: 1;
}
html.motion-simple .toggle-thumb svg path {
  stroke-dasharray: none;
  stroke-dashoffset: 0;
  transition: none;
}

.pill-switch {
  display: flex;
  gap: 3px;
  padding: 3px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(0, 0, 0, 0.2);
  flex-shrink: 0;
}

.pill-group {
  display: flex;
  gap: 4px;
  flex-shrink: 0;
}

.pill-group .pill-btn {
  min-width: 92px;
  justify-content: center;
  text-align: center;
}

.row-title,
.row-desc {
  overflow-wrap: anywhere;
}

.pill-btn {
  display: inline-flex;
  align-items: center;
  height: 26px;
  padding: 0 12px;
  border-radius: 999px;
  border: none;
  background: transparent;
  color: rgba(235, 238, 250, 0.5);
  font-size: 11.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background 180ms,
    color 180ms;
}

.pill-btn--active {
  background: rgba(255, 255, 255, 0.12);
  color: #fff;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12);
}

.pill-btn:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.bg-url-group {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}

.bg-url-input {
  width: 250px;
  height: 32px;
  padding: 0 12px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(0, 0, 0, 0.25);
  color: var(--foreground);
  font-size: 11px;
  outline: none;
  transition: border-color 160ms ease;
}

.bg-url-input:focus {
  border-color: color-mix(in srgb, var(--ember) 55%, transparent);
}

.bg-mini-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 32px;
  border-radius: 9px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(255, 255, 255, 0.05);
  color: rgba(235, 238, 250, 0.65);
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background 150ms ease,
    color 150ms ease,
    transform 150ms ease;
}

.bg-mini-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.1);
  color: #fff;
}

.bg-mini-btn:active:not(:disabled) {
  transform: scale(0.93);
}

.bg-mini-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.bg-remove-btn {
  color: #ff8a92;
}

.bg-slider-wrap {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-shrink: 0;
}

.bg-slider-val {
  font-size: 11px;
  min-width: 38px;
  text-align: right;
  color: rgba(235, 238, 250, 0.6);
}

.bg-range {
  -webkit-appearance: none;
  appearance: none;
  width: 160px;
  height: 18px;
  background: transparent;
  outline: none;
  cursor: pointer;
}

.bg-range::-webkit-slider-runnable-track {
  height: 2px;
  border-radius: 0;
  background: linear-gradient(
    90deg,
    var(--ember) 0 var(--fill, 0%),
    rgba(255, 255, 255, 0.14) var(--fill, 0%) 100%
  );
}

.bg-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 4px;
  height: 14px;
  margin-top: -6px;
  border: 0;
  border-radius: 1px;
  background: var(--ember);
  box-shadow: 0 0 10px color-mix(in srgb, var(--ember) 55%, transparent);
  cursor: pointer;
  transition: height 140ms ease, margin-top 140ms ease;
}

.bg-range:hover::-webkit-slider-thumb,
.bg-range:active::-webkit-slider-thumb {
  height: 18px;
  margin-top: -8px;
}

.bg-range:focus-visible::-webkit-slider-thumb {
  outline: 1px solid var(--paper, #f7f5f3);
  outline-offset: 2px;
}

.bg-preview-wrap {
  position: relative;
  margin: 2px 0 6px;
  border-radius: 12px;
  overflow: hidden;
  border: 1px solid rgba(255, 255, 255, 0.1);
  height: 84px;
}

.bg-preview {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.bg-preview-label {
  position: absolute;
  right: 8px;
  bottom: 6px;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(5, 6, 10, 0.6);
  backdrop-filter: blur(6px);
  font-size: 10px;
  color: rgba(235, 238, 250, 0.7);
}


.bg-sub-block {
  margin: 2px 0 6px;
  padding: 14px 0;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.bg-sub-head {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  padding: 0 0 10px;
  border: 0;
  border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  background: transparent;
  color: rgba(235, 238, 250, 0.75);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.01em;
  text-align: left;
  cursor: pointer;
  transition: color 0.16s ease;
}
.bg-sub-head:hover {
  color: #fff;
}
.bg-sub-head:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--ember) 70%, transparent);
  outline-offset: 3px;
  border-radius: 6px;
}
.bg-sub-head--closed {
  border-bottom-color: transparent;
  padding-bottom: 0;
}
.bg-sub-caret {
  flex-shrink: 0;
  color: rgba(235, 238, 250, 0.45);
  transition: transform 0.2s ease;
}
.bg-sub-head--closed .bg-sub-caret {
  transform: rotate(-90deg);
}
.bg-sub-title {
  flex: 1;
}
.bg-sub-body {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding-top: 8px;
}
.bg-sub-body .setting-row {
  padding: 11px 0;
}

.split-card {
  padding: 18px 0;
  display: flex;
  flex-direction: column;
  gap: 20px;
}
.split-desc {
  font-size: 12.5px;
  line-height: 1.6;
  color: var(--muted-foreground);
  max-width: 58ch;
}



.block-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.app-protection-block {
  display: flex;
  flex-direction: column;
  gap: 10px;
  margin: 4px 0 8px;
  padding: 16px 0;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
}
.app-protection-block .proc-list-wrap {
  max-height: 220px;
}

.block-head--toggle {
  width: 100%;
  padding: 0;
  border: 0;
  background: transparent;
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
  border-radius: 8px;
  transition: opacity 0.16s ease;
}
.block-head--toggle:hover {
  opacity: 0.78;
}
.block-head--toggle:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--ember) 70%, transparent);
  outline-offset: 4px;
}
.row-right {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}
.block-caret {
  color: rgba(235, 238, 250, 0.4);
  transition: transform 0.2s ease;
}
.block-head--closed .block-caret {
  transform: rotate(-90deg);
}
.block-body {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding-top: 12px;
  border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.block-count {
  min-width: 24px;
  padding: 2px 8px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.07);
  color: rgba(235, 238, 250, 0.6);
  font-size: 11px;
  font-weight: 600;
  text-align: center;
}


.guard-note {
  margin: -8px 0 0;
  padding: 0 2px 12px;
  font-size: 11.5px;
  line-height: 1.5;
  color: var(--muted-foreground);
  opacity: 0.8;
}

.sg-help {
  margin: -2px 0 0;
}

.sg-help-flow {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 9px;
  padding: 8px 11px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--ember) 25%, transparent);
  background: color-mix(in srgb, var(--ember-deep) 8%, transparent);
  font-size: 10px;
  color: rgba(206, 190, 255, 0.85);
}

.sg-help-flow > span {
  white-space: nowrap;
}

.sg-help-arrow {
  color: rgba(235, 238, 250, 0.35);
}

.sg-help-node {
  padding: 2px 8px;
  border-radius: 999px;
  border: 1px solid color-mix(in oklab, var(--success) 40%, transparent);
  background: color-mix(in oklab, var(--success) 12%, transparent);
  color: var(--success);
}

.dns-block .block-head {
  margin-bottom: 4px;
}


.sg-block {
  display: flex;
  flex-direction: column;
}

.sg-sub {
  margin: -4px 0 0;
}

.sg-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.sg-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  max-width: 100%;
  padding: 7px 12px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.11);
  background: rgba(255, 255, 255, 0.05);
  color: var(--muted-foreground);
  cursor: pointer;
  overflow: hidden;
  transition:
    border-color 200ms ease,
    color 200ms ease,
    background 220ms ease,
    transform 160ms cubic-bezier(0.34, 1.56, 0.64, 1);
}

.sg-chip:hover {
  transform: translateY(-1px);
  border-color: rgba(255, 255, 255, 0.22);
  color: var(--foreground);
}

.sg-chip--on {
  border-color: color-mix(in oklab, var(--success) 45%, transparent);
  background: linear-gradient(
    180deg,
    color-mix(in oklab, var(--success) 16%, transparent),
    color-mix(in oklab, var(--success) 5%, transparent)
  );
  color: var(--success);
}

.sg-chip--missing {
  opacity: 0.55;
}

.sg-chip-name {
  font-weight: 600;
  white-space: nowrap;
}

.sg-chip-target {
  font-size: 10px;
  opacity: 0.75;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 110px;
}

.sg-empty {
  margin: 2px 0 0;
}

.sg-rows {
  margin: 0;
}

.sg-row {
  gap: 8px;
}

.sg-row-server {
  flex: 1;
  min-width: 0;
  text-align: right;
  font-size: 10.5px;
  color: rgba(235, 238, 250, 0.45);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.sg-name-input {
  width: 150px;
  height: 28px;
  padding: 0 10px;
  border-radius: 9px;
  border: 1px solid color-mix(in srgb, var(--ember) 40%, transparent);
  background: rgba(0, 0, 0, 0.3);
  color: var(--foreground);
  font-size: 11.5px;
  outline: none;
}

.sg-select {
  flex: 1;
  min-width: 0;
  height: 28px;
}

.sg-add {
  align-self: flex-start;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}



.dns-block {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0 -18px;
  padding: 14px 18px 4px;
  border-top: 1px solid rgba(255, 255, 255, 0.07);
  border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  background: rgba(0, 0, 0, 0.16);
}

.dns-block > .split-mode-title {
  margin-bottom: 6px;
}

.dns-row {
  border-bottom: none;
  padding: 9px 0;
}

.boot-seg {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: 4px;
  row-gap: 4px;
  max-width: 340px;
  padding: 4px;
  border-radius: 16px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(255, 255, 255, 0.045);
}

.boot-pill-btn {
  height: 28px;
  padding: 0 10px;
  font-size: 11.5px;
  border-radius: 999px;
}

.dns-custom-input {
  width: 240px;
  height: 32px;
  padding: 0 12px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(0, 0, 0, 0.25);
  color: var(--foreground);
  font-size: 11px;
  outline: none;
  transition: border-color 160ms ease;
}

.dns-custom-input:focus {
  border-color: color-mix(in srgb, var(--ember) 55%, transparent);
}

.dns-dd {
  position: relative;
  flex-shrink: 0;
}

.dns-dd-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 34px;
  min-width: 220px;
  max-width: 300px;
  padding: 0 10px 0 12px;
  border-radius: 10px;
  border: 1px solid var(--border);
  background: rgba(0, 0, 0, 0.25);
  color: var(--paper);
  font-family: var(--font-mono);
  font-size: 12px;
  letter-spacing: 0.01em;
  cursor: pointer;
  text-align: left;
  transition:
    border-color 160ms ease,
    background 160ms ease,
    box-shadow 160ms ease;
}

.dns-dd-btn:hover {
  border-color: color-mix(in oklch, var(--foreground) 30%, transparent);
  background: rgba(0, 0, 0, 0.35);
}

.dns-dd-btn:focus-visible {
  outline: 2px solid color-mix(in srgb, var(--ember) 60%, transparent);
  outline-offset: 1px;
}

.dns-dd-dot {
  flex: none;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: color-mix(in oklch, var(--foreground) 35%, transparent);
  box-shadow: 0 0 6px color-mix(in oklch, var(--foreground) 20%, transparent);
}

.dns-dd-dot--custom {
  background: var(--ember);
  box-shadow: 0 0 8px color-mix(in srgb, var(--ember) 60%, transparent);
}

.dns-dd-label {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.dns-dd-caret {
  flex: none;
  color: var(--muted-foreground);
  transition: transform 180ms ease;
}

.dns-dd-btn[aria-expanded='true'] .dns-dd-caret {
  transform: rotate(180deg);
}

.setting-row--dns {
  content-visibility: visible !important;
  overflow: visible !important;
  position: relative;
}

.setting-row--menu-open {
  z-index: 40;
}

.dns-dd-menu {
  position: absolute;
  bottom: calc(100% + 8px);
  top: auto;
  right: 0;
  z-index: 80;
  width: 264px;
  max-height: min(360px, 60vh);
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 5px;
  border-radius: 12px;
  border: 1px solid var(--border);
  background: color-mix(in oklch, var(--background) 92%, black);
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.5);
  backdrop-filter: blur(14px);
}

.dns-dd-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 32px;
  padding: 0 9px;
  border: 0;
  border-radius: 8px;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-mono);
  font-size: 12px;
  cursor: pointer;
  text-align: left;
  transition: background 140ms ease, color 140ms ease;
}

.dns-dd-item-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dns-dd-item:hover {
  background: color-mix(in oklch, var(--foreground) 7%, transparent);
  color: var(--paper);
}

.dns-dd-item--active {
  color: var(--paper);
}

.dns-dd-check {
  flex: none;
  width: 14px;
  height: 14px;
  border-radius: 4px;
  border: 1px solid color-mix(in oklch, var(--foreground) 30%, transparent);
}

.dns-dd-check.on {
  background: var(--ember);
  border-color: var(--ember);
  box-shadow: 0 0 8px color-mix(in srgb, var(--ember) 45%, transparent);
}

.dns-dd-custom {
  display: flex;
  flex-direction: column;
  gap: 1px;
  margin-top: 4px;
  padding-top: 5px;
  border-top: 1px solid color-mix(in oklch, var(--foreground) 10%, transparent);
}

.dns-dd-field {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 5px 7px 7px;
}

.dns-dd-field .dns-custom-input {
  flex: 1;
  width: auto;
  min-width: 0;
}

.dns-reset-btn {
  flex: none;
  display: grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition: background 140ms ease, color 140ms ease, border-color 140ms ease;
}

.dns-reset-btn:hover {
  background: color-mix(in oklch, var(--foreground) 8%, transparent);
  color: var(--paper);
  border-color: color-mix(in oklch, var(--foreground) 30%, transparent);
}

.dns-dd-enter-active,
.dns-dd-leave-active {
  transition: opacity 140ms ease, transform 140ms ease;
}

.dns-dd-enter-from,
.dns-dd-leave-to {
  opacity: 0;
  transform: translateY(5px);
}

.dns-apply-hint {
  margin: 2px 0 10px;
  font-size: 11px;
  color: #ffc07a;
}

.split-tabs {
  display: flex;
  flex-wrap: wrap;
  gap: 0;
  border-bottom: 1px solid var(--border);
}

.split-tab {
  display: flex;
  align-items: center;
  gap: 7px;
  height: 34px;
  padding: 0 13px;
  border-radius: 0;
  border: 0;
  border-bottom: 1px solid transparent;
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-sans);
  font-size: 12.5px;
  font-weight: 500;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background 180ms,
    color 180ms;
}

.split-tab--active {
  background: rgba(255, 255, 255, 0.12);
  color: #fff;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12);
}

.split-panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.add-app-row {
  display: flex;
  gap: 6px;
}

.app-input {
  flex: 1;
  padding: 10px 2px;
  border-radius: 0;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
  color: var(--foreground);
  font-size: 13px;
  font-family: var(--font-mono, monospace);
  outline: none;
  transition: border-color 200ms;
}

.app-input:focus {
  border-color: color-mix(in oklch, var(--foreground) 40%, transparent);
  background: transparent;
}
.app-input::placeholder {
  color: var(--muted-foreground);
  opacity: 0.6;
}

.app-browse-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 34px;
  border-radius: 9999px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    background 160ms,
    color 160ms;
}

.app-browse-btn:hover {
  background: rgba(255, 255, 255, 0.1);
  color: #fff;
}

.app-add-btn {
  padding: 0 16px;
  border-radius: 11px;
  border: 1px solid color-mix(in srgb, var(--ember) 45%, transparent);
  background: linear-gradient(180deg, color-mix(in srgb, var(--ember) 35%, transparent), color-mix(in srgb, var(--ember-deep) 25%, transparent));
  color: #ffe0d6;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
  transition: opacity 160ms;
}

.app-add-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.process-search {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0 10px;
  height: 34px;
  border-radius: 11px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(0, 0, 0, 0.18);
}

.proc-search-icon {
  color: rgba(235, 238, 250, 0.4);
  flex-shrink: 0;
}

.proc-search-input {
  flex: 1;
  border: none;
  background: transparent;
  outline: none;
  color: #eef1fb;
  font-size: 12px;
  font-family: var(--font-sans);
}

.proc-search-input::placeholder {
  color: rgba(235, 238, 250, 0.3);
}

.proc-refresh-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: rgba(235, 238, 250, 0.5);
  cursor: pointer;
  transition: color 160ms;
}

.proc-refresh-btn:hover:not(:disabled) {
  color: #fff;
}
.proc-refresh-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.proc-source-seg {
  display: flex;
  gap: 4px;
  padding: 4px;
  border-radius: 12px;
  background: rgba(0, 0, 0, 0.2);
  border: 1px solid rgba(255, 255, 255, 0.06);
}
.proc-source-btn {
  flex: 1;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 9px 12px;
  border: 0;
  border-radius: 9px;
  background: transparent;
  color: rgba(235, 238, 250, 0.55);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  transition: background 0.16s ease, color 0.16s ease;
}
.proc-source-btn:hover {
  color: rgba(235, 238, 250, 0.85);
}
.proc-source-btn--on {
  background: rgba(255, 255, 255, 0.09);
  color: #fff;
}

.proc-list-wrap {
  max-height: 240px;
  overflow-y: auto;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.proc-hint {
  padding: 20px;
  text-align: center;
  font-size: 12px;
  color: rgba(235, 238, 250, 0.4);
}
.proc-list {
  list-style: none;
}

.proc-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 11px 2px;
  cursor: pointer;
  border-bottom: 1px solid var(--border);
  transition: background 180ms ease;
  content-visibility: auto;
  contain-intrinsic-size: auto 43px;
}

.proc-row:last-child {
  border-bottom: none;
}
.proc-row:hover {
  background: rgba(255, 255, 255, 0.05);
}
.proc-row--added {
  background: color-mix(in srgb, var(--ember) 8%, transparent);
}
.proc-pid {
  font-size: 10px;
  color: rgba(235, 238, 250, 0.3);
  flex-shrink: 0;
  padding: 2px 6px;
  border-radius: 5px;
  background: rgba(255, 255, 255, 0.05);
}

.proc-info {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
  flex: 1;
}
.proc-name {
  font-size: 12px;
  font-weight: 500;
}
.proc-path {
  font-size: 10px;
  color: rgba(235, 238, 250, 0.35);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.proc-check {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 1px solid rgba(255, 255, 255, 0.15);
  color: rgba(235, 238, 250, 0.5);
  flex-shrink: 0;
  transition: all 160ms;
}

.proc-check--on {
  border-color: rgba(94, 230, 154, 0.5);
  background: rgba(94, 230, 154, 0.14);
  color: #5ee69a;
}

.games-scan-row {
  display: flex;
  flex-direction: column;
  gap: 10px;
}
.games-scan-desc {
  font-size: 11.5px;
  line-height: 1.5;
  color: rgba(235, 238, 250, 0.45);
}

.games-scan-btn {
  border-color: var(--border) !important;
  background: transparent !important;
  color: var(--muted-foreground) !important;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 10px 0;
  border-radius: 12px;
  border: 1px solid color-mix(in srgb, var(--ember) 45%, transparent);
  background: linear-gradient(180deg, color-mix(in srgb, var(--ember) 35%, transparent), color-mix(in srgb, var(--ember-deep) 25%, transparent));
  color: #ffe0d6;
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
  transition: opacity 160ms;
}

.games-scan-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.games-results {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.games-list {
  list-style: none;
  max-height: 220px;
  overflow-y: auto;
  border-radius: 12px;
  border: 1px solid rgba(255, 255, 255, 0.07);
  background: rgba(0, 0, 0, 0.14);
}

.game-row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 9px 12px;
  cursor: pointer;
  border-bottom: 1px solid rgba(255, 255, 255, 0.05);
  transition: background 140ms;
  content-visibility: auto;
  contain-intrinsic-size: auto 43px;
}

.game-row:last-child {
  border-bottom: none;
}
.game-row:hover {
  background: rgba(255, 255, 255, 0.05);
}
.game-row--selected {
  background: color-mix(in srgb, var(--ember) 8%, transparent);
}

.game-check {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  border-radius: 6px;
  border: 1px solid rgba(255, 255, 255, 0.2);
  color: transparent;
  flex-shrink: 0;
  transition: all 160ms;
}

.game-check--on {
  border-color: color-mix(in srgb, var(--ember) 60%, transparent);
  background: color-mix(in srgb, var(--ember) 30%, transparent);
  color: #fff;
}

.game-info {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}
.game-name {
  font-size: 12px;
  font-weight: 500;
}
.game-count {
  font-size: 10px;
  color: rgba(235, 238, 250, 0.35);
}

.games-add-btn {
  padding: 10px 0;
  border-radius: 12px;
  border: 1px solid rgba(94, 230, 154, 0.4);
  background: rgba(94, 230, 154, 0.12);
  color: #5ee69a;
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    opacity 160ms,
    background 160ms;
}

.games-add-btn:hover:not(:disabled) {
  background: rgba(94, 230, 154, 0.18);
}
.games-add-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.bypass-list-wrap {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.bypass-list-title {
  font-family: var(--font-label);
  font-size: 9px;
  font-weight: 400;
  letter-spacing: 0.14em;
  text-transform: uppercase;
  color: var(--muted-foreground);
  opacity: 0.75;
  text-transform: uppercase;
  letter-spacing: 0.07em;
  color: rgba(235, 238, 250, 0.4);
}

.bypass-list {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 4px;
}


.bypass-item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 11px 2px;
  border-radius: 0;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
  font-size: 11px;
  transition: background 180ms ease;
}
.bypass-item:hover {
  background: color-mix(in oklch, var(--foreground) 4%, transparent);
}

.bypass-icon-wrap {
  display: flex;
  color: var(--muted-foreground);
  flex-shrink: 0;
}
.bypass-path {
  font-family: var(--font-display);
  font-size: 13.5px;
  font-weight: 400;
  letter-spacing: -0.015em;
  color: var(--foreground);
  flex-shrink: 0;
}
.bypass-full-path {
  flex: 1;
  color: rgba(235, 238, 250, 0.3);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 10px;
}

.bypass-remove {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  border-radius: 9999px;
  border: 1px solid transparent;
  background: transparent;
  color: rgba(235, 238, 250, 0.4);
  cursor: pointer;
  flex-shrink: 0;
  transition:
    color 140ms,
    background 140ms;
}

.bypass-remove:hover {
  color: var(--destructive);
  border-color: color-mix(in oklch, var(--destructive) 35%, transparent);
  background: color-mix(in oklch, var(--destructive) 10%, transparent);
}

.split-empty {
  font-size: 12px;
  color: var(--muted-foreground);
  opacity: 0.7;
  text-align: center;
  padding: 4px 0;
}

.split-mode-block {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.mode-pill {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 1px;
  padding: 1px;
  border: 1px solid var(--border);
  
  background: var(--border);
}

.mode-pill-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 36px;
  border-radius: 0;
  border: 0;
  
  background: transparent;
  color: var(--muted-foreground);
  cursor: pointer;
  transition:
    background 180ms,
    color 180ms;
}

.mode-pill-btn:hover {
  color: var(--foreground);
  background: color-mix(in oklch, var(--foreground) 4%, var(--background));
}

.mode-pill-btn--active {
  background: var(--foreground);
  color: var(--background);
  box-shadow: none;
}

.mode-explain {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 0 2px;
}

.mode-explain-name {
  font-family: var(--font-display);
  font-size: 14.5px;
  font-weight: 400;
  letter-spacing: -0.015em;
  color: var(--foreground);
}
.mode-explain-desc {
  font-size: 12px;
  line-height: 1.55;
  color: var(--muted-foreground);
  max-width: 56ch;
}

.apply-bar {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 13px 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.apply-text {
  flex: 1;
  font-size: 12px;
  line-height: 1.5;
  color: var(--muted-foreground);
}

.apply-btn {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 8px 18px;
  border-radius: 9999px;
  border: 1px solid var(--foreground);
  background: var(--foreground);
  color: var(--background);
  font-family: var(--font-sans);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
}

.apply-btn:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.smart-box {
  display: flex;
  flex-direction: column;
  gap: 9px;
  padding: 14px 0;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.smart-head {
  display: flex;
  align-items: center;
  gap: 10px;
}
.smart-desc {
  flex: 1;
  font-size: 11px;
  line-height: 1.5;
  color: rgba(235, 238, 250, 0.45);
}

.smart-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 7px 13px;
  border-radius: 10px;
  border: 1px solid color-mix(in srgb, var(--ember) 45%, transparent);
  background: linear-gradient(180deg, color-mix(in srgb, var(--ember) 35%, transparent), color-mix(in srgb, var(--ember-deep) 25%, transparent));
  color: #ffe0d6;
  font-size: 11.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.16);
}

.smart-btn:disabled {
  opacity: 0.55;
  cursor: not-allowed;
}

.verdict-dot {
  width: 7px;
  height: 7px;
  border-radius: 50%;
  flex-shrink: 0;
}

.verdict-dot--blocked {
  background: #ff8a92;
  box-shadow: 0 0 7px rgba(255, 138, 146, 0.6);
}
.verdict-dot--ok {
  background: #6ee7a8;
  box-shadow: 0 0 7px rgba(110, 231, 168, 0.5);
}

.verdict-tag {
  flex-shrink: 0;
  font-size: 9.5px;
  font-weight: 500;
  color: rgba(235, 238, 250, 0.4);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.split-templates {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.split-mode-title {
  font-family: var(--font-label);
  font-size: 9px;
  font-weight: 400;
  text-transform: uppercase;
  letter-spacing: 0.14em;
  color: var(--muted-foreground);
  opacity: 0.75;
}

.tpl-row-wrap {
  display: flex;
  flex-direction: column;
}

.tpl-row {
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 12px 2px;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
  transition: background 180ms ease;
}

.tpl-row--on {
  background: color-mix(in oklch, var(--foreground) 4%, transparent);
}

.tpl-check {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  border: 1px solid var(--input);
  background: transparent;
  color: transparent;
  cursor: pointer;
  flex-shrink: 0;
  transition: all 160ms;
}

.tpl-check--on {
  border-color: var(--foreground);
  background: var(--foreground);
  color: var(--background);
}

.tpl-label {
  flex: 1;
  font-family: var(--font-display);
  font-size: 14px;
  font-weight: 400;
  letter-spacing: -0.015em;
  color: var(--foreground);
  cursor: pointer;
}

.tpl-help {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  border-radius: 7px;
  border: none;
  background: transparent;
  color: rgba(235, 238, 250, 0.35);
  cursor: pointer;
  flex-shrink: 0;
  transition:
    color 140ms,
    background 140ms;
}

.tpl-help:hover {
  color: #fff;
  background: rgba(255, 255, 255, 0.08);
}
.tpl-help--on {
  color: rgb(196, 181, 253);
  background: color-mix(in srgb, var(--ember) 16%, transparent);
}

.tpl-detail {
  display: flex;
  flex-direction: column;
  gap: 9px;
  margin: 0 0 6px;
  padding: 14px 0 16px 29px;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.tpl-detail-text {
  font-size: 12px;
  line-height: 1.55;
  color: var(--muted-foreground);
  max-width: 60ch;
}

.tpl-detail-count {
  font-family: var(--font-label);
  font-size: 8.5px;
  font-weight: 400;
  text-transform: uppercase;
  letter-spacing: 0.12em;
  color: var(--muted-foreground);
  opacity: 0.7;
}

.tpl-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  max-height: 148px;
  overflow-y: auto;
}

.tpl-chip {
  padding: 3px 9px;
  border-radius: 9999px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--muted-foreground);
  font-family: var(--font-mono);
  font-size: 9.5px;
  white-space: nowrap;
}

.rule-list {
  list-style: none;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.rule-item {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 9px 2px;
  border-radius: 0;
  border: 0;
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.rule-icon {
  color: rgba(235, 238, 250, 0.4);
  flex-shrink: 0;
}

.rule-value {
  flex: 1;
  font-size: 11px;
  color: rgba(235, 238, 250, 0.75);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.games-bulk-row {
  display: flex;
  gap: 6px;
}

.games-bulk-btn {
  padding: 6px 12px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.09);
  background: rgba(0, 0, 0, 0.2);
  color: rgba(235, 238, 250, 0.55);
  font-size: 11px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background 160ms,
    color 160ms;
}

.games-bulk-btn:hover {
  background: rgba(255, 255, 255, 0.08);
  color: #fff;
}

.game-launcher {
  display: inline-block;
  margin-right: 6px;
  padding: 1px 6px;
  border-radius: 5px;
  background: rgba(255, 255, 255, 0.07);
  color: rgba(235, 238, 250, 0.5);
  font-size: 9.5px;
  font-weight: 500;
}

.game-badge {
  margin-left: auto;
  flex-shrink: 0;
  padding: 2px 8px;
  border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--ember) 30%, transparent);
  background: color-mix(in srgb, var(--ember) 12%, transparent);
  color: rgba(206, 190, 255, 0.9);
  font-size: 9.5px;
  font-weight: 500;
  white-space: nowrap;
}

.about-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}

.about-label {
  font-size: 12.5px;
  color: rgba(235, 238, 250, 0.55);
}
.about-value {
  font-size: 12px;
  color: rgba(235, 238, 250, 0.75);
}

.repair-btn {
  border-color: var(--border) !important;
  background: transparent !important;
  color: var(--muted-foreground) !important;
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 82px;
  padding: 9px 16px;
  border-radius: 11px;
  border: 1px solid rgba(255, 138, 146, 0.4);
  background: rgba(255, 138, 146, 0.1);
  color: #ff8a92;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  flex-shrink: 0;
  transition:
    background 160ms,
    opacity 160ms;
}

.repair-btn:hover:not(:disabled) {
  background: rgba(255, 138, 146, 0.16);
}
.repair-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.reset-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 11px 0;
  border-radius: 14px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(255, 255, 255, 0.04);
  backdrop-filter: blur(10px);
  color: rgba(235, 238, 250, 0.6);
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  transition:
    color 160ms,
    background 160ms;
}

.reset-btn:hover {
  color: #ff8a92;
  background: rgba(255, 138, 146, 0.06);
}

.spin {
  animation: rotate 0.8s linear infinite;
}
@keyframes rotate {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

.hotkey-btn {
  min-width: 132px;
  padding: 8px 14px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(0, 0, 0, 0.2);
  color: #eef1fb;
  font-size: 12px;
  cursor: pointer;
  flex-shrink: 0;
  text-align: center;
  transition:
    border-color 160ms,
    background 160ms,
    color 160ms;
}

.hotkey-btn:hover {
  border-color: rgba(255, 255, 255, 0.22);
}

.hotkey-btn--recording {
  border-color: color-mix(in srgb, var(--ember) 65%, transparent);
  background: color-mix(in srgb, var(--ember) 12%, transparent);
  color: #ffb09c;
  animation: hotkeyPulse 1.1s ease infinite;
}

.overlay-setting-row {
  margin-top: 6px;
  border-top: 1px solid var(--border);
}

.overlay-settings {
  margin: 0 -18px;
  border-top: 1px solid rgba(255, 255, 255, 0.04);
}

.overlay-scope-options {
  display: flex;
  gap: 4px;
  padding: 3px;
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.18);
  flex-shrink: 0;
}

.overlay-scope-btn {
  padding: 7px 10px;
  border: 0;
  border-radius: 7px;
  background: transparent;
  color: rgba(235, 238, 250, 0.52);
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
  transition: background 160ms ease, color 160ms ease;
}

.overlay-scope-btn:hover {
  color: rgba(235, 238, 250, 0.86);
}

.overlay-scope-btn--active {
  background: rgba(255, 255, 255, 0.1);
  color: #fff;
}

.overlay-process-control {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 220px;
  max-width: 42%;
}

.overlay-process-select {
  min-width: 0;
  width: 100%;
}

@media (max-width: 720px) {
  .overlay-scope-row,
  .overlay-process-row,
  .overlay-hotkey-row {
    align-items: flex-start;
    flex-direction: column;
  }

  .overlay-scope-options,
  .overlay-process-control,
  .overlay-hotkey-row .hotkey-btn {
    width: 100%;
    max-width: none;
  }
}

@keyframes hotkeyPulse {
  50% {
    border-color: color-mix(in srgb, var(--ember) 25%, transparent);
  }
}

.rpc-sub {
  display: flex;
  flex-direction: column;
  margin-left: 26px;
  padding-left: 6px;
  border-left: 1px solid rgba(255, 255, 255, 0.08);
}

.rpc-fold-enter-active,
.rpc-fold-leave-active {
  transition:
    max-height 280ms cubic-bezier(0.4, 0, 0.2, 1),
    opacity 200ms ease,
    transform 280ms cubic-bezier(0.4, 0, 0.2, 1);
  overflow: hidden;
}
.rpc-fold-enter-from,
.rpc-fold-leave-to {
  max-height: 0;
  opacity: 0;
  transform: translateY(-10px);
}
.rpc-fold-enter-to,
.rpc-fold-leave-from {
  max-height: 240px;
  opacity: 1;
  transform: translateY(0);
}
.proc-ico {
  width: 26px;
  height: 26px;
  border-radius: 7px;
  overflow: hidden;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  background: rgba(255, 255, 255, 0.06);
}

.proc-ico img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.proc-ico-letter {
  font-size: 12px;
  font-weight: 700;
  color: rgba(235, 238, 250, 0.55);
}

.bypass-icon-wrap img {
  width: 16px;
  height: 16px;
  border-radius: 4px;
  object-fit: cover;
}
.chain-box {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 16px 0;
  margin: 2px 0 6px;
  border-radius: 0;
  border: 0;
  border-top: 1px solid var(--border);
  border-bottom: 1px solid var(--border);
  background: transparent;
}

.chain-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.chain-cal {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  height: 30px;
  padding: 0 12px;
  border-radius: 9px;
  border: 1px solid color-mix(in srgb, var(--ember) 35%, transparent);
  background: color-mix(in srgb, var(--ember) 14%, transparent);
  color: #ffc0af;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.chain-cal:disabled {
  opacity: 0.6;
  cursor: default;
}

.chain-retry {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 11.5px;
  color: rgba(235, 238, 250, 0.55);
}

.chain-retry input {
  width: 54px;
  height: 28px;
  padding: 0 8px;
  border-radius: 8px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(0, 0, 0, 0.25);
  color: inherit;
  font-size: 12px;
  outline: none;
}

.chain-empty {
  margin: 0;
  font-size: 11.5px;
  color: rgba(235, 238, 250, 0.45);
}

.chain-row {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.04);
}

.chain-idx {
  font-size: 9.5px;
  font-weight: 800;
  letter-spacing: 0.07em;
  text-transform: uppercase;
  color: #ff7a5c;
  flex-shrink: 0;
}

.chain-name {
  flex: 1;
  min-width: 0;
  font-size: 12.5px;
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.chain-btn {
  width: 24px;
  height: 24px;
  border-radius: 7px;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: transparent;
  color: rgba(235, 238, 250, 0.6);
  font-size: 13px;
  line-height: 1;
  cursor: pointer;
  flex-shrink: 0;
}

.chain-btn:hover {
  color: #ffc0af;
  border-color: color-mix(in srgb, var(--ember) 50%, transparent);
}

.chain-btn--kill:hover {
  color: #ff8a92;
  border-color: rgba(255, 138, 146, 0.5);
}
</style>

<style scoped>
.look-wrap { flex-wrap: wrap; justify-content: flex-end; max-width: 440px; }
.look-ctrl { display: flex; align-items: center; gap: 12px; flex-shrink: 0; }
.look-gear { display: grid; place-items: center; width: 30px; height: 30px; padding: 0; border: 0; border-radius: 50%; background: transparent; color: var(--muted-foreground); cursor: pointer; transition: background 180ms, color 180ms; }
.look-gear:hover { color: var(--foreground); background: color-mix(in oklch, var(--foreground) 8%, transparent); }
.look-gear--on { color: var(--foreground); }
.look-gear:focus-visible { outline: 2px solid var(--foreground); outline-offset: 3px; }
.look-color-btn { position: relative; display: inline-flex; align-items: center; gap: 8px; min-height: 30px; padding: 0 10px; border: 1px solid var(--border); border-radius: var(--r-pill, 9999px); color: var(--foreground); cursor: pointer; }
.look-color-btn:hover, .look-color-btn:focus-within { border-color: var(--foreground); }
.look-color-dot { width: 16px; height: 16px; border: 1px solid color-mix(in oklch, var(--foreground) 20%, transparent); border-radius: 50%; }
.look-color-hex { font-size: 11px; }
.look-color-btn input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; border: 0; padding: 0; }
.look-settings-btn { display: inline-flex; align-items: center; justify-content: center; gap: 7px; padding: 7px 12px; flex-shrink: 0; border: 1px solid var(--border); border-radius: var(--r-pill, 9999px); background: transparent; color: var(--muted-foreground); font: inherit; font-size: 11.5px; cursor: pointer; }
.look-settings-btn:hover { border-color: var(--foreground); color: var(--foreground); }
</style>
