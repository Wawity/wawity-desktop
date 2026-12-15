import { delAudio, getAudio, putAudio } from './idb';

export const SOUND_MAX_SECONDS = 3;
export const SOUND_FADE_SECONDS = 0.12;

export type AudioEvent = 'connect' | 'disconnect' | 'error' | 'click' | 'toggle' | 'tick';

export const AUDIO_EVENTS: AudioEvent[] = [
  'connect',
  'disconnect',
  'error',
  'click',
  'toggle',
  'tick',
];

export const EVENT_LABEL: Record<AudioEvent, [string, string]> = {
  connect: ['Подключение', 'Connect'],
  disconnect: ['Отключение', 'Disconnect'],
  error: ['Ошибка', 'Error'],
  click: ['Клик', 'Click'],
  toggle: ['Переключатель', 'Toggle'],
  tick: ['Отметка', 'Tick'],
};

export function trimToLimit(buf: AudioBuffer, ctx: BaseAudioContext): AudioBuffer {
  if (buf.duration <= SOUND_MAX_SECONDS + 0.001) return buf;

  const rate = buf.sampleRate;
  const keep = Math.floor(SOUND_MAX_SECONDS * rate);
  const fadeN = Math.min(Math.floor(SOUND_FADE_SECONDS * rate), keep);
  const out = ctx.createBuffer(buf.numberOfChannels, keep, rate);

  for (let ch = 0; ch < buf.numberOfChannels; ch++) {
    const src = buf.getChannelData(ch);
    const dst = out.getChannelData(ch);
    dst.set(src.subarray(0, keep));
    const denom = Math.max(1, fadeN - 1);
    for (let i = 0; i < fadeN; i++) {
      const idx = keep - fadeN + i;
      dst[idx] *= i >= denom ? 0 : (denom - i) / denom;
    }
  }
  return out;
}

export async function decodeTrimmed(
  bytes: ArrayBuffer,
  ctx: BaseAudioContext,
): Promise<{ buffer: AudioBuffer; trimmed: boolean }> {
  const decoded = await ctx.decodeAudioData(bytes.slice(0));
  if (decoded.duration <= SOUND_MAX_SECONDS + 0.001) {
    return { buffer: decoded, trimmed: false };
  }
  return { buffer: trimToLimit(decoded, ctx), trimmed: true };
}

const cache = new Map<AudioEvent, AudioBuffer>();
let hydration: Promise<void> | null = null;

export function customBuffer(ev: AudioEvent): AudioBuffer | undefined {
  return cache.get(ev);
}

export function hasCustom(ev: AudioEvent): boolean {
  return cache.has(ev);
}

export function loadedEvents(): AudioEvent[] {
  return AUDIO_EVENTS.filter((e) => cache.has(e));
}

export function hydrateAudio(ctx: BaseAudioContext): Promise<void> {
  if (hydration) return hydration;
  hydration = Promise.all(
    AUDIO_EVENTS.map(async (ev) => {
      try {
        const blob = await getAudio(ev);
        if (!blob) return;
        const { buffer } = await decodeTrimmed(await blob.arrayBuffer(), ctx);
        cache.set(ev, buffer);
      } catch {
      }
    }),
  ).then(() => undefined);
  return hydration;
}

export async function setCustom(
  ev: AudioEvent,
  file: File,
  ctx: BaseAudioContext,
): Promise<{ trimmed: boolean; duration: number }> {
  const { buffer, trimmed } = await decodeTrimmed(await file.arrayBuffer(), ctx);
  await putAudio(ev, file);
  cache.set(ev, buffer);
  return { trimmed, duration: buffer.duration };
}

export async function clearCustom(ev: AudioEvent): Promise<void> {
  cache.delete(ev);
  await delAudio(ev);
}