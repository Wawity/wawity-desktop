<template>
  <header class="mast">
    <div class="heading">
      <h1 :key="section.key">{{ section.dockLabel }}</h1>
      <p>{{ section.hint }}</p>
    </div>
    <svg class="wave" viewBox="0 0 240 80" aria-hidden="true">
      <defs>
        <pattern id="cfg-dots" width="4" height="4" patternUnits="userSpaceOnUse">
          <circle cx="2" cy="2" r="1.3" fill="currentColor" />
        </pattern>
      </defs>
      <path :d="wave" fill="url(#cfg-dots)" />
    </svg>
    <div class="value"><strong>{{ section.metric }}</strong>{{ section.metricUnit }}</div>
  </header>
</template>

<script setup lang="ts">import { computed } from 'vue';
import type { SettingsSectionMeta } from './useSettingsMeta';
const props = defineProps<{ section: SettingsSectionMeta }>();

const wave = computed(() => {
  const { bits, hotkey } = props.section;
  const top: string[] = [], bottom: string[] = [];
  for (let x = 0; x <= 240; x += 2) {
    const a = x * Math.PI / 240;
    const y = 40 + 15 * Math.sin(a * (3 + hotkey / 2) + hotkey);
    const bit = bits[Math.floor(x * bits.length / 240)];
    const width = Math.sin(a) * (13 + 5 * Math.cos(a * 7) + (bit?.on ? 6 : 0));
    top.push(`${x},${y - width}`);
    bottom.push(`${x},${y + width}`);
  }
  return `M${top.join(' ')} ${bottom.reverse().join(' ')}Z`;
});
</script>

<style scoped>
.mast { display: flex; align-items: center; gap: 20px; padding: 21px 2px 10px; }
.heading { margin-right: auto; min-width: 0; flex-shrink: 0; max-width: calc(100% - 110px); }
.mast h1 {
  font-family: var(--font-poster) !important;
  font-size: clamp(30px, 7.8cqi, 72px);
  font-weight: 900;
  line-height: 1;
  text-transform: uppercase;
  letter-spacing: -.018em;
  overflow-wrap: break-word;
}
p { margin-top: 6px; font-size: 13px; color: #aaa8b2; }
.wave { width: 31%; flex-shrink: 3; min-width: 0; color: var(--primary); }
.value { display: grid; gap: 4px; text-align: right; color: #aaa8b2; font: 12px var(--font-mono); }
strong { color: var(--primary); font: 500 25px/1 var(--font-mono); letter-spacing: -.05em; }
@container (max-width: 570px) {
  .wave { display: none; }
  .mast { padding-top: 15px; gap: 8px; }
  .heading { max-width: calc(100% - 72px); }
  strong { font-size: 19px; }
}
</style>
