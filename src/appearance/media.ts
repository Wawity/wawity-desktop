export const VIDEO_MAX_BYTES = 220 * 1024 * 1024;

export const VIDEO_EXT = ['mp4', 'webm', 'ogv', 'mov'];

export const VIDEO_MIME = 'video/mp4,video/webm,video/ogg,video/quicktime';

export function pickVideoFile(): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = VIDEO_MIME;
    input.onchange = () => resolve(input.files?.[0] ?? null);
    input.addEventListener('cancel', () => resolve(null));
    input.click();
  });
}

export function checkVideo(file: File): string | null {
  if (!file.type.startsWith('video/')) return 'not-a-video';
  if (file.size > VIDEO_MAX_BYTES) return 'too-big';
  return null;
}