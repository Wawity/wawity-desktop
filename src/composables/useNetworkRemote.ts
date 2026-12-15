import { onMounted, onUnmounted, ref } from 'vue';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import { t } from '../i18n';

export type RemoteAction = {
  action: 'connect' | 'disconnect' | 'toggle' | 'reconnect' | 'repair' | 'cancel' | 'sync';
  serverId?: string;
};
export type RemoteState = {
  busy: boolean;
  connected: boolean;
  serverId: string | null;
  error: string | null;
};

export function useNetworkRemote(update: (state: RemoteState) => void) {
  const pending = ref(false);
  const error = ref('');
  let unlisten: UnlistenFn | undefined;
  let disposed = false;
  let timeout = 0;
  function failed() {
    pending.value = false;
    error.value = t('toast.connectionFailed');
  }
  function send(action: RemoteAction['action'], serverId?: string) {
    if (pending.value && action !== 'cancel' && action !== 'sync') return;
    if (action !== 'sync') {
      pending.value = true;
      error.value = '';
      clearTimeout(timeout);
      timeout = window.setTimeout(failed, 5000);
    }
    void emit('wawity-network-action', { action, serverId }).catch(failed);
  }
  onMounted(async () => {
    unlisten = await listen<RemoteState>('wawity-network-state', ({ payload }) => {
      clearTimeout(timeout);
      pending.value = payload.busy;
      error.value = payload.error || '';
      update(payload);
    });
    if (disposed) unlisten();
    else send('sync');
  });
  onUnmounted(() => {
    disposed = true;
    clearTimeout(timeout);
    unlisten?.();
  });
  return { pending, error, send };
}
