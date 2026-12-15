import { useVpnStore } from '../stores/vpn';

export function tr(ru: string, en: string): string {
  try {
    const lang = String(useVpnStore().settings.language || 'en');
    return lang.toLowerCase().startsWith('ru') ? ru : en;
  } catch {
    return en;
  }
}
