<template>
  <canvas
    ref="cv"
    class="pixel-icon"
    :class="{ 'pixel-icon--lit': lit }"
    :style="{ width: `${size}px`, height: `${size}px` }"
    aria-hidden="true"
  />
</template>

<script setup lang="ts">import { createApp, h, onBeforeUnmount, onMounted, ref, watch, type Component } from 'vue';
import { bayer8 } from '../appearance/dither';

const props = withDefaults(
  defineProps<{ icon: Component; size?: number; lit?: boolean; stroke?: number }>(),
  { size: 18, lit: false, stroke: 2.4 },
);

const cv = ref<HTMLCanvasElement | null>(null);
const cache = new WeakMap<Component, Map<string, Promise<Float32Array>>>();

function coverage(icon: Component, n: number, stroke: number): Promise<Float32Array> {
  let perIcon = cache.get(icon);
  if (!perIcon) cache.set(icon, (perIcon = new Map()));
  const key = `${n}:${stroke}`;
  const hit = perIcon.get(key);
  if (hit) return hit;
  const job = new Promise<Float32Array>((resolve) => {
    const host = document.createElement('div');
    const app = createApp({ render: () => h(icon, { size: 96, color: '#fff', 'stroke-width': stroke }) });
    app.mount(host);
    let markup = host.innerHTML;
    if (!/xmlns=/.test(markup)) markup = markup.replace('<svg', '<svg xmlns="http://www.w3.org/2000/svg"');
    app.unmount();
    const img = new Image();
    const out = new Float32Array(n * n);
    img.onload = () => {
      const s = document.createElement('canvas');
      s.width = n;
      s.height = n;
      const ctx = s.getContext('2d', { willReadFrequently: true });
      if (!ctx) return resolve(out);
      ctx.imageSmoothingEnabled = true;
      ctx.imageSmoothingQuality = 'high';
      ctx.drawImage(img, 0, 0, n, n);
      const data = ctx.getImageData(0, 0, n, n).data;
      for (let i = 0; i < n * n; i++) out[i] = data[i * 4 + 3] / 255;
      resolve(out);
    };
    img.onerror = () => resolve(out);
    img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(markup)}`;
  });
  perIcon.set(key, job);
  return job;
}

let cov: Float32Array | null = null;
let grid = 0;
let dotCov: Float32Array | null = null;
let dotGrid = 0;
let frame = 0;
let t0 = 0;
let hovered = false;
let hostEl: HTMLElement | null = null;
let classWatch: MutationObserver | null = null;
const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

function ink(): string {
  return cv.value ? getComputedStyle(cv.value).color : '#caaaeb';
}

function paint(now = 0) {
  const c = cv.value;
  if (!c || !cov || !dotCov) return;
  const ratio = Math.min(window.devicePixelRatio || 1, 2);
  const px = Math.max(1, Math.round(props.size * ratio));
  if (c.width !== px) {
    c.width = px;
    c.height = px;
  }
  const ctx = c.getContext('2d');
  if (!ctx) return;
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, px, px);
  ctx.fillStyle = ink();
  const animate = (hovered || props.lit) && !reduce;
  const g = animate ? dotGrid : grid;
  const map = animate ? dotCov : cov;
  const cell = px / g;
  const t = (now - t0) / 1000;
  for (let y = 0; y < g; y++) {
    for (let x = 0; x < g; x++) {
      const a = map[y * g + x];
      if (a < 0.06) continue;
      if (animate) {
        const st = Math.floor(t * 18) / 18;
        const wave = 0.5 + 0.5 * Math.sin(st * 7 - (x + y) * 0.55);
        const r = cell * (0.2 + 0.32 * Math.min(1, a * 1.4) * (0.5 + 0.5 * wave));
        ctx.globalAlpha = 0.6 + 0.4 * wave;
        ctx.beginPath();
        ctx.arc((x + 0.5) * cell, (y + 0.5) * cell, r, 0, Math.PI * 2);
        ctx.fill();
      } else {
        const th = bayer8(x, y) + 0.5;
        if (a > 0.62) ctx.globalAlpha = 1;
        else if (a > th * 0.62) ctx.globalAlpha = 0.55;
        else continue;
        ctx.fillRect(Math.floor(x * cell), Math.floor(y * cell), Math.ceil(cell), Math.ceil(cell));
      }
    }
  }
  ctx.globalAlpha = 1;
}

function loop(now: number) {
  paint(now);
  frame = (hovered || props.lit) && !reduce ? requestAnimationFrame(loop) : 0;
}

function kick() {
  if (frame) return;
  if ((hovered || props.lit) && !reduce) {
    t0 = performance.now();
    frame = requestAnimationFrame(loop);
  } else {
    requestAnimationFrame(() => paint());
  }
}

const onEnter = () => { hovered = true; kick(); };
const onLeave = () => { hovered = false; kick(); };

async function load() {
  grid = props.size <= 24 ? props.size : Math.round(props.size / 2);
  dotGrid = Math.max(8, Math.round(props.size / (props.size <= 24 ? 2 : 3)));
  [cov, dotCov] = await Promise.all([
    coverage(props.icon, grid, props.stroke),
    coverage(props.icon, dotGrid, props.stroke + 0.6),
  ]);
  kick();
}

onMounted(() => {
  hostEl = cv.value?.closest('a, button') as HTMLElement | null;
  hostEl?.addEventListener('pointerenter', onEnter);
  hostEl?.addEventListener('pointerleave', onLeave);
  if (hostEl) {
    classWatch = new MutationObserver(() => window.setTimeout(() => paint(), 180));
    classWatch.observe(hostEl, { attributes: true, attributeFilter: ['class'] });
  }
  void load();
});
watch(() => [props.icon, props.size], load);
watch(() => props.lit, kick);
onBeforeUnmount(() => {
  cancelAnimationFrame(frame);
  classWatch?.disconnect();
  hostEl?.removeEventListener('pointerenter', onEnter);
  hostEl?.removeEventListener('pointerleave', onLeave);
});
</script>

<style scoped>
.pixel-icon {
  display: block;
  flex: none;
  image-rendering: pixelated;
}
</style>
