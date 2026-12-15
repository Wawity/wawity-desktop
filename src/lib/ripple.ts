import type { Directive } from 'vue';


const TAG = '__wawityRipple';
const enabled = new WeakMap<HTMLElement, boolean>();

function motionOff(): boolean {
  return (
    window.matchMedia('(prefers-reduced-motion: reduce)').matches ||
    document.documentElement.classList.contains('motion-simple')
  );
}

function spawn(event: PointerEvent) {
  const host = event.currentTarget as HTMLElement | null;
  if (!host || event.button !== 0) return;
  const tagged = event as unknown as Record<string, boolean>;
  if (tagged[TAG]) return;
  tagged[TAG] = true;
  if (enabled.get(host) === false || motionOff()) return;

  const rect = host.getBoundingClientRect();
  const x = event.clientX - rect.left;
  const y = event.clientY - rect.top;
  const reach = Math.hypot(Math.max(x, rect.width - x), Math.max(y, rect.height - y));
  const size = reach * 2;

  const wave = document.createElement('span');
  wave.className = 'mp-wave';
  wave.style.width = `${size}px`;
  wave.style.height = `${size}px`;
  wave.style.left = `${x - reach}px`;
  wave.style.top = `${y - reach}px`;
  host.appendChild(wave);
  const drop = () => wave.remove();
  wave.addEventListener('animationend', drop, { once: true });
  window.setTimeout(drop, 900);
}

export const vRipple: Directive<HTMLElement, boolean | undefined> = {
  mounted(el, binding) {
    enabled.set(el, binding.value !== false);
    el.addEventListener('pointerdown', spawn, { passive: true });
  },
  updated(el, binding) {
    enabled.set(el, binding.value !== false);
  },
  unmounted(el) {
    el.removeEventListener('pointerdown', spawn);
    enabled.delete(el);
  },
};
