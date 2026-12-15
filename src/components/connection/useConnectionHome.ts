import { computed, onUnmounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { writeText } from '@tauri-apps/api/clipboard';
import { useVpnStore } from '../../stores/vpn';
import { showCopyHint } from '../../composables/useCopyHint';
import { t } from '../../i18n';

export function useConnectionHome() {
  const vpn = useVpnStore();
  const router = useRouter();

  const showServerList = ref(false);
  const serverCopied = ref(false);
  let copyTimer = 0;

  const isInlineMode = computed(() => vpn.settings.connection_servers === 'inline');
  const isSidebarMode = computed(() => vpn.settings.connection_servers === 'sidebar');
  const connected = computed(() => vpn.status.connected);
  const loading = computed(() => vpn.loading);
  const selected = computed(() => vpn.selectedServer);
  const entry = computed(() => (vpn.settings.multihop_enabled ? vpn.entryServer : null));

  const stageLabel = computed(() => vpn.operationLabel);

  const ipStatusLabel = computed(() => {
    if (loading.value) return stageLabel.value;
    if (connected.value) return t('connection.ipHidden');
    return t('connection.ipExposed');
  });

  const powerLabel = computed(() => {
    if (vpn.cancelling || vpn.operation === 'disconnect' || vpn.operation === 'repair') return vpn.operationLabel;
    if (loading.value) return t('connection.cancel');
    if (connected.value) return t('connection.disconnect');
    return t('connection.connect');
  });

  const hopRoute = computed(() => {
    const en = vpn.status.entry_server_name || entry.value?.name;
    const ex = vpn.status.server_name || selected.value?.name;
    if (!vpn.settings.multihop_enabled && !vpn.status.multihop) return '';
    if (!en || !ex) return '';
    return `${en} → ${ex}`;
  });

  const serverName = computed(() => selected.value?.name ?? t('connection.noServerSelected'));
  const serverSub = computed(() => {
    const s = selected.value;
    if (!s) return t('connection.goToServers');
    return `${s.protocol} · ${s.server}`;
  });

  const pingTierClass = computed(() => {
    const ms = vpn.currentPingMs;
    if (ms === null || ms === undefined) return '';
    if (ms < 80) return 'ping-good';
    if (ms < 200) return 'ping-ok';
    if (ms < 500) return 'ping-slow';
    return 'ping-bad';
  });

  async function copyServerAddress() {
    const host = selected.value?.server;
    if (!host) return;
    try {
      await writeText(host);
      serverCopied.value = true;
      showCopyHint(t('connection.ipCopied'));
      if (copyTimer) window.clearTimeout(copyTimer);
      copyTimer = window.setTimeout(() => {
        serverCopied.value = false;
      }, 1600);
    } catch {}
  }

  function goToSetting(key: string) {
    void router.push({ path: '/settings', query: { highlight: key } });
  }

  function goServers() {
    void router.push('/servers');
  }

  async function toggle() {
    if (vpn.loading) {
      await vpn.cancelCurrentOperation(true);
      return;
    }
    if (vpn.status.connected) {
      await vpn.disconnect();
      return;
    }
    vpn.clearDisconnectIntent();
    if (!vpn.selectedServerId) {
      vpn.connectError = t('connection.selectServerFirst');
      return;
    }
    await vpn.connectWithChain();
  }

  onUnmounted(() => {
    if (copyTimer) window.clearTimeout(copyTimer);
  });

  return {
    vpn,
    showServerList,
    serverCopied,
    isInlineMode,
    isSidebarMode,
    connected,
    loading,
    selected,
    entry,
    stageLabel,
    ipStatusLabel,
    powerLabel,
    hopRoute,
    serverName,
    serverSub,
    pingTierClass,
    copyServerAddress,
    goToSetting,
    goServers,
    toggle,
  };
}
