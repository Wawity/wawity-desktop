const BAYER8 = [
  0, 32, 8, 40, 2, 34, 10, 42,
  48, 16, 56, 24, 50, 18, 58, 26,
  12, 44, 4, 36, 14, 46, 6, 38,
  60, 28, 52, 20, 62, 30, 54, 22,
  3, 35, 11, 43, 1, 33, 9, 41,
  51, 19, 59, 27, 49, 17, 57, 25,
  15, 47, 7, 39, 13, 45, 5, 37,
  63, 31, 55, 23, 61, 29, 53, 21,
];
export const bayer8 = (x: number, y: number) => (BAYER8[(y & 7) * 8 + (x & 7)] || 0) / 64 - 0.5;
const hash2 = (x: number, y: number) => {
  const n = Math.sin(x * 127.1 + y * 311.7) * 43758.5453;
  return n - Math.floor(n);
};
const smooth = (t: number) => t * t * (3 - 2 * t);
const noise2 = (x: number, y: number) => {
  const ix = Math.floor(x);
  const iy = Math.floor(y);
  const fx = smooth(x - ix);
  const fy = smooth(y - iy);
  const a = hash2(ix, iy) + (hash2(ix + 1, iy) - hash2(ix, iy)) * fx;
  const b = hash2(ix, iy + 1) + (hash2(ix + 1, iy + 1) - hash2(ix, iy + 1)) * fx;
  return a + (b - a) * fy;
};
const damp = (cur: number, target: number, dt: number, tau: number) =>
  target + (cur - target) * Math.exp(-dt / tau);

type Tone = 'lighten' | 'darken' | 'accent' | 'card';
const TONES: Record<Exclude<Tone, 'card'>, string> = {
  darken: 'rgb(20 16 28 / 0.22)',
  lighten: 'rgb(255 255 255 / 0.11)',
  accent: 'rgb(202 170 235 / 0.30)',
};
const PRESS = 1.45;
const IDLE_FPS = 30;

interface Opts {
  tone?: Tone;
  rest?: number;
  restX?: number;
  radius?: number;
  cell?: number;
}

interface Ctrl {
  setRest(rest: number, restX?: number): void;
  destroy(): void;
}

const reduceMotion = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

function attach(host: HTMLElement, opts: Opts = {}): Ctrl {
  const cfg = {
    tone: opts.tone ?? 'lighten',
    rest: opts.rest ?? 0,
    restX: opts.restX ?? 0.5,
    radius: opts.radius ?? 0,
    cell: Math.max(2, Math.round(opts.cell ?? 2)),
    still: reduceMotion(),
  };
  const canvas = document.createElement('canvas');
  canvas.className = 'dither-canvas';
  canvas.setAttribute('aria-hidden', 'true');
  host.insertBefore(canvas, host.firstChild);
  host.classList.add('has-dither');
  const madeRelative = getComputedStyle(host).position === 'static';
  if (madeRelative) host.style.position = 'relative';

  const st = {
    intensity: 0,
    target: cfg.rest,
    x: cfg.restX,
    y: 0.5,
    px: cfg.restX,
    py: 0.5,
    frame: 0,
    last: 0,
    time: 0,
    hovered: false,
  };
  const settled = () =>
    Math.abs(st.intensity - st.target) < 0.004 && Math.abs(st.x - st.px) < 0.002 && Math.abs(st.y - st.py) < 0.002;

  const stop = () => {
    if (st.frame) cancelAnimationFrame(st.frame);
    st.frame = 0;
    st.last = 0;
  };

  const draw = (now: number) => {
    const ctx = canvas.getContext('2d');
    const w = canvas.offsetWidth;
    const h = canvas.offsetHeight;
    if (!ctx || document.hidden || w === 0 || h === 0) {
      stop();
      return;
    }
    if (!cfg.still && settled() && st.last && now - st.last < 1000 / IDLE_FPS) {
      st.frame = requestAnimationFrame(draw);
      return;
    }
    const dt = st.last ? Math.min(0.05, (now - st.last) / 1000) : 1 / 60;
    st.last = now;
    if (cfg.still) {
      st.intensity = st.target;
      st.x = st.px;
      st.y = st.py;
    } else {
      st.time += dt;
      st.intensity = damp(st.intensity, st.target, dt, st.target > st.intensity ? 0.08 : 0.14);
      st.x = damp(st.x, st.px, dt, 0.07);
      st.y = damp(st.y, st.py, dt, 0.07);
    }

    const ratio = Math.min(window.devicePixelRatio || 1, 2);
    const cw = Math.max(1, Math.round(w * ratio));
    const ch = Math.max(1, Math.round(h * ratio));
    if (canvas.width !== cw || canvas.height !== ch) {
      canvas.width = cw;
      canvas.height = ch;
    }
    const cell = cfg.cell;
    const cols = Math.ceil(w / cell);
    const rows = Math.ceil(h / cell);
    ctx.setTransform(ratio, 0, 0, ratio, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const anim = cfg.still ? 0 : 1;
    const b = cfg.radius || Math.max(h * 1.3, 48);
    const cx = st.x * w;
    const cy = st.y * h;

    if (cfg.tone === 'card') {
      const coreB = b * 0.52;
      for (let r = 0; r < rows; r++) {
        const py = r * cell;
        for (let c = 0; c < cols; c++) {
          const px = c * cell;
          const d = Math.hypot(px - cx, py - cy);
          const n = anim * (noise2(px * 0.045 + st.time * 0.85, py * 0.045 - st.time * 0.38) - 0.5);
          const th = bayer8(c, r);
          const uc = d / coreB;
          if (st.intensity * (Math.exp(-uc * uc * 2.4) + n * 0.25) + th > 0.52) {
            ctx.fillStyle = 'rgb(237 237 239 / 0.12)';
            ctx.fillRect(px, py, cell, cell);
            continue;
          }
          const uh = d / b;
          if (st.intensity * (Math.exp(-uh * uh * 1.9) * 1.05 + n * 0.32 + 0.04) + th > 0.5) {
            ctx.fillStyle = 'rgb(202 170 235 / 0.15)';
            ctx.fillRect(px, py, cell, cell);
          }
        }
      }
    } else {
      ctx.fillStyle = TONES[cfg.tone];
      for (let r = 0; r < rows; r++) {
        const py = r * cell;
        for (let c = 0; c < cols; c++) {
          const px = c * cell;
          const dist = Math.hypot(px - cx, py - cy) / b;
          const n = anim * (noise2(px * 0.06 + st.time * 0.9, py * 0.06 - st.time * 0.4) - 0.5);
          const val = st.intensity * (Math.exp(-dist * dist * 2.2) * 1.1 + n * 0.35 + 0.08);
          if (val + bayer8(c, r) > 0.5) ctx.fillRect(px, py, cell, cell);
        }
      }
    }

    if (cfg.still || (settled() && st.target === cfg.rest && !st.hovered)) {
      if (st.target === 0) ctx.clearRect(0, 0, w, h);
      st.frame = 0;
      st.last = 0;
      return;
    }
    st.frame = requestAnimationFrame(draw);
  };
  const kick = () => {
    if (!st.frame) st.frame = requestAnimationFrame(draw);
  };

  const disabled = () => (host as HTMLButtonElement).disabled === true;
  const point = (e: PointerEvent) => {
    const rect = host.getBoundingClientRect();
    if (rect.width > 0 && rect.height > 0) {
      st.px = (e.clientX - rect.left) / rect.width;
      st.py = (e.clientY - rect.top) / rect.height;
    }
  };
  const onEnter = (e: PointerEvent) => {
    if (disabled()) return;
    point(e);
    if (!st.hovered) {
      st.x = st.px;
      st.y = st.py;
    }
    st.hovered = true;
    st.target = 1;
    kick();
  };
  const onMove = (e: PointerEvent) => {
    if (disabled()) return;
    point(e);
    if (!st.hovered) {
      st.x = st.px;
      st.y = st.py;
      st.hovered = true;
      st.target = 1;
    }
    kick();
  };
  const onLeave = () => {
    st.hovered = false;
    st.target = cfg.rest;
    st.px = cfg.restX;
    st.py = 0.5;
    kick();
  };
  const onDown = () => {
    if (disabled()) return;
    st.target = PRESS;
    kick();
  };
  const onUp = () => {
    st.target = st.hovered ? 1 : cfg.rest;
    kick();
  };
  host.addEventListener('pointerenter', onEnter);
  host.addEventListener('pointermove', onMove);
  host.addEventListener('pointerleave', onLeave);
  host.addEventListener('pointerdown', onDown);
  host.addEventListener('pointerup', onUp);
  host.addEventListener('pointercancel', onUp);
  if (cfg.rest > 0) kick();

  return {
    setRest(rest, restX = cfg.restX) {
      cfg.rest = rest;
      cfg.restX = restX;
      if (!st.hovered) {
        st.px = restX;
        st.py = 0.5;
        st.target = rest;
        kick();
      }
    },
    destroy() {
      stop();
      host.removeEventListener('pointerenter', onEnter);
      host.removeEventListener('pointermove', onMove);
      host.removeEventListener('pointerleave', onLeave);
      host.removeEventListener('pointerdown', onDown);
      host.removeEventListener('pointerup', onUp);
      host.removeEventListener('pointercancel', onUp);
      canvas.remove();
      host.classList.remove('has-dither');
      if (madeRelative) host.style.removeProperty('position');
    },
  };
}

const RULES: Array<{ sel: string; opts: (el: HTMLElement) => Opts }> = [
  {
    sel: '.nav-link, .extra-btn',
    opts: (el) => ({
      tone: 'lighten',
      rest: el.matches('.nav-link--active, .extra-btn--active') ? 0.35 : 0,
      restX: -0.08,
    }),
  },
  {
    sel: '.power-btn',
    opts: (el) => ({ tone: 'accent', rest: el.matches('.power-btn--on') ? 0.42 : 0.16, radius: 96 }),
  },
  {
    sel: '.dc-power',
    opts: (el) => ({
      tone: 'accent',
      rest: el.matches('.is-on') ? 0.28 : 0.12,
      restX: 0.16,
      radius: 150,
    }),
  },
  { sel: '.server-card, .conn-card, .role-card, .vs-col', opts: () => ({ tone: 'card', radius: 132 }) },
  {
    sel: '.dv-bb-main',
    opts: (el) => ({
      tone: 'accent',
      rest: el.closest('.dv-bb--live') ? 0.2 : 0,
      restX: 0.28,
      radius: 300,
      cell: 5,
    }),
  },
  {
    sel: '.dv-rbtn',
    opts: (el) => ({
      tone: 'lighten',
      rest: el.matches('.dv-rbtn--on') ? 0.26 : 0,
      restX: 0.08,
      radius: 135,
    }),
  },
  {
    sel: '.dv-item',
    opts: (el) => ({
      tone: 'lighten',
      rest: el.matches('.dv-item--live') ? 0.38 : el.matches('.dv-item--on') ? 0.24 : 0,
      restX: 0.06,
      radius: 150,
    }),
  },
  {
    sel: [
      '.tool-action--primary', '.btn-light', '.fetch-btn', '.add-sub-btn', '.confirm-btn-ok',
      '.split-tab--active', '.mode-pill-btn--active',
    ].join(', '),
    opts: () => ({ tone: 'darken' }),
  },
  {
    sel: [
      '.tool-action', '.pill-btn', '.feature-pill', '.tool-btn', '.nav-back', '.games-bulk-btn',
      '.smart-btn', '.confirm-btn-cancel', '.split-tab', '.mode-pill-btn', '.chain-cal',
      '.flyout-item', '.tb-result', '.conn-server', '.ip-pill', '.add-toggle-btn', '.sub-chip',
      '.dv-pill', '.dv-act',
    ].join(', '),
    opts: () => ({ tone: 'lighten' }),
  },
];
const ALL = RULES.map((r) => r.sel).join(', ');

const live = new Map<HTMLElement, Ctrl>();
let installed = false;
let on = false;

function wire(el: HTMLElement) {
  if (live.has(el)) return live.get(el)!;
  const rule = RULES.find((r) => el.matches(r.sel));
  if (!rule) return null;
  const ctrl = attach(el, rule.opts(el));
  live.set(el, ctrl);
  return ctrl;
}

function sweep() {
  for (const [el, ctrl] of live) {
    if (!el.isConnected) {
      ctrl.destroy();
      live.delete(el);
    }
  }
}

const RESTING = '.nav-link, .extra-btn, .power-btn, .dc-power, .dv-item--on, .dv-bb--live .dv-bb-main, .dv-rbtn--on';

export function syncDitherRest() {
  if (!on) return;
  sweep();
  const resting = new Set<HTMLElement>();
  document.querySelectorAll<HTMLElement>(RESTING).forEach((el) => {
    resting.add(el);
    const rule = RULES.find((r) => el.matches(r.sel));
    if (!rule) return;
    const o = rule.opts(el);
    const ctrl = live.get(el) ?? ((o.rest ?? 0) > 0 ? wire(el) : null);
    ctrl?.setRest(o.rest ?? 0, o.restX);
  });
  for (const [el, ctrl] of live) {
    if (resting.has(el) || !el.matches('.dv-item, .dv-bb-main, .dv-rbtn, .dc-power')) continue;
    const rule = RULES.find((r) => el.matches(r.sel));
    if (!rule) continue;
    const o = rule.opts(el);
    ctrl.setRest(o.rest ?? 0, o.restX);
  }
}

function setOn(next: boolean) {
  if (next === on) return;
  on = next;
  if (!on) {
    for (const ctrl of live.values()) ctrl.destroy();
    live.clear();
    return;
  }
  requestAnimationFrame(syncDitherRest);
}

export function installDither() {
  if (installed) return;
  installed = true;
  const root = document.documentElement;
  setOn(root.classList.contains('theme-developer'));
  new MutationObserver(() => setOn(root.classList.contains('theme-developer'))).observe(root, {
    attributes: true,
    attributeFilter: ['class'],
  });
  document.addEventListener(
    'pointerover',
    (e) => {
      if (!on) return;
      const el = (e.target as Element | null)?.closest?.(ALL) as HTMLElement | null;
      if (!el || live.has(el)) return;
      if (live.size > 160) sweep();
      wire(el);
      el.dispatchEvent(new PointerEvent('pointerenter', { clientX: e.clientX, clientY: e.clientY }));
    },
    { passive: true },
  );
}
