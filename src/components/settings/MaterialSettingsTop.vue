<template>
  <div class="ms-top" :style="shapes" data-no-press>
    <header class="ms-hero" :class="[`ms-mood--${current.mood}`, { 'ms-hero--alert': current.alert }]">
      <span
        class="ms-hero-blob"
        :style="{ clipPath: `var(--sh-${current.shape})` }"
        aria-hidden="true"
      />

      <div class="ms-hero-row">
        <span
          class="ms-hero-badge"
          :style="{ clipPath: `var(--sh-${current.shape})` }"
          aria-hidden="true"
        >
          <Transition name="ms-icon" mode="out-in">
            <component :is="current.icon" :key="current.key" :size="26" />
          </Transition>
        </span>

        <div class="ms-hero-copy">
          <Transition name="ms-title" mode="out-in">
            <div :key="current.key" class="ms-hero-head">
              <h1 class="ms-hero-title" v-text="current.label" />
              <p class="ms-hero-hint" v-text="current.hint" />
            </div>
          </Transition>

          <div class="ms-chips">
            <span
              v-for="(chip, i) in current.chips"
              :key="`${current.key}-${i}-${chip.text}`"
              class="ms-chip"
              :class="chip.tone ? `ms-chip--${chip.tone}` : ''"
              v-text="chip.text"
            />
          </div>
        </div>

        <button
          v-ripple
          type="button"
          class="ms-quilt-toggle"
          :class="{ 'is-open': quiltOpen }"
          :aria-expanded="quiltOpen"
          :title="quiltOpen ? t('settings.stCloseOverview') : t('settings.stAllSections')"
          @click="quiltOpen = !quiltOpen"
        >
          <LayoutGrid :size="17" aria-hidden="true" />
          <span v-text="quiltOpen ? t('settings.stCloseOverview') : t('settings.stAllSections')" />
        </button>
      </div>
    </header>

    <div class="ms-quilt-wrap" :class="{ 'is-open': quiltOpen }">
      <div class="ms-quilt-clip">
        <div class="ms-quilt" role="navigation" :aria-label="t('settings.title')">
          <button
            v-for="sec in sections"
            :key="sec.key"
            v-ripple
            type="button"
            class="ms-tile"
            :class="[
              `ms-mood--${sec.mood}`,
              { 'is-on': sec.key === modelValue, 'is-alert': sec.alert },
            ]"
            :aria-current="sec.key === modelValue ? 'page' : undefined"
            @click="pick(sec.key)"
          >
            <span
              class="ms-tile-badge"
              :style="{ '--sh-tile': `var(--sh-${sec.shape})` }"
              aria-hidden="true"
            >
              <component :is="sec.icon" :size="19" />
            </span>
            <span class="ms-tile-body">
              <span class="ms-tile-name" v-text="sec.dockLabel" />
              <span class="ms-tile-stat" v-text="sec.tileStat" />
            </span>
            <i v-if="sec.alert" class="ms-tile-dot" aria-hidden="true" />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { LayoutGrid } from '../../lib/appIcons';
import { t } from '../../i18n';
import { vRipple } from '../../lib/ripple';
import { shapeVars } from '../../lib/shapes';
import type { SettingsSectionMeta, SettingsTabKey } from './useSettingsMeta';

const props = defineProps<{
  modelValue: SettingsTabKey;
  sections: SettingsSectionMeta[];
}>();

const emit = defineEmits<{
  'update:modelValue': [value: SettingsTabKey];
}>();

const shapes = shapeVars();
const quiltOpen = ref(false);

const current = computed(
  () => props.sections.find((s) => s.key === props.modelValue) ?? props.sections[0],
);

function pick(key: SettingsTabKey) {
  emit('update:modelValue', key);
  quiltOpen.value = false;
}
</script>

<style scoped>.ms-top {
  --ms-ease: cubic-bezier(0.2, 0, 0, 1);
  --ms-spring: cubic-bezier(0.34, 1.56, 0.64, 1);
  display: flex;
  flex-direction: column;
  gap: 10px;
  container-type: inline-size;
}

.ms-mood--shield {
  --m-bg: #3b2d66;
  --m-fg: #ebe0ff;
  --m-badge: #d0bcff;
  --m-badge-fg: #311a68;
}
.ms-mood--shield.ms-hero--alert,
.ms-mood--shield.is-alert {
  --m-bg: #5a2430;
  --m-fg: #ffdad9;
  --m-badge: #ffb3b5;
  --m-badge-fg: #54101b;
}
.ms-mood--flow {
  --m-bg: #25385c;
  --m-fg: #d7e3ff;
  --m-badge: #adc7ff;
  --m-badge-fg: #0b2b5c;
}
.ms-mood--cloak {
  --m-bg: #1c3f34;
  --m-fg: #c2f0df;
  --m-badge: #8bd5a2;
  --m-badge-fg: #003824;
}
.ms-mood--canvas {
  --m-bg: #583446;
  --m-fg: #ffd8e8;
  --m-badge: #efb8c8;
  --m-badge-fg: #4a2335;
}
.ms-mood--split {
  --m-bg: #48381d;
  --m-fg: #ffe1ad;
  --m-badge: #f2c374;
  --m-badge-fg: #422d04;
}
.ms-mood--info {
  --m-bg: #353045;
  --m-fg: #e7dff5;
  --m-badge: #ccc2dc;
  --m-badge-fg: #2f293c;
}

.ms-hero {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  padding: 20px 22px 20px 24px;
  border-radius: 30px;
  background: var(--m-bg);
  color: var(--m-fg);
  transition:
    background 0.45s var(--ms-ease),
    color 0.45s var(--ms-ease);
}

.ms-hero-blob {
  position: absolute;
  z-index: -1;
  top: -76px;
  right: -54px;
  width: 240px;
  aspect-ratio: 1;
  background: currentColor;
  opacity: 0.08;
  transition: clip-path 0.85s var(--ms-spring);
}

.ms-hero-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 18px;
}

.ms-hero-badge {
  display: grid;
  place-items: center;
  width: 58px;
  height: 58px;
  flex: none;
  background: var(--m-badge);
  color: var(--m-badge-fg);
  transition:
    clip-path 0.72s var(--ms-spring),
    background 0.4s var(--ms-ease),
    color 0.4s var(--ms-ease);
}

.ms-hero-copy {
  display: flex;
  flex-direction: column;
  gap: 10px;
  min-width: 0;
}

.ms-hero-head {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.ms-hero-title {
  font-family: var(--font-display);
  font-size: 26px;
  font-weight: 500;
  line-height: 1.12;
  letter-spacing: -0.025em;
  color: inherit;
  margin: 0;
}

.ms-hero-hint {
  font-size: 13px;
  line-height: 1.35;
  opacity: 0.78;
  margin: 0;
}

.ms-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.ms-chip {
  display: inline-flex;
  align-items: center;
  height: 24px;
  padding: 0 11px;
  border-radius: 999px;
  background: color-mix(in srgb, currentColor 13%, transparent);
  font-size: 11.5px;
  font-weight: 500;
  letter-spacing: 0.01em;
  white-space: nowrap;
}

.ms-chip--accent {
  background: color-mix(in srgb, var(--m-badge) 28%, transparent);
}

.ms-chip--warn {
  background: rgba(255, 180, 171, 0.24);
  color: #ffdad6;
}

.ms-chip--ok {
  background: rgba(139, 213, 162, 0.22);
  color: #b9f3cb;
}

.ms-quilt-toggle {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  height: 42px;
  padding: 0 16px;
  border: 0;
  border-radius: 16px;
  background: color-mix(in srgb, currentColor 14%, transparent);
  color: inherit;
  font-family: var(--font-sans);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  align-self: start;
  transition:
    background 0.2s var(--ms-ease),
    border-radius 0.45s var(--ms-spring),
    transform 0.35s var(--ms-spring);
}

.ms-quilt-toggle:hover {
  background: color-mix(in srgb, currentColor 22%, transparent);
}

.ms-quilt-toggle.is-open {
  border-radius: 999px;
  background: var(--m-badge);
  color: var(--m-badge-fg);
}

.ms-quilt-wrap {
  display: grid;
  grid-template-rows: 0fr;
  opacity: 0;
  transition:
    grid-template-rows 0.42s var(--ms-ease),
    opacity 0.26s ease;
}

.ms-quilt-wrap.is-open {
  grid-template-rows: 1fr;
  opacity: 1;
}

.ms-quilt-clip {
  min-height: 0;
  overflow: hidden;
}

.ms-quilt {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  padding: 2px 0 4px;
}

.ms-tile {
  position: relative;
  overflow: hidden;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 13px 14px;
  border: 0;
  border-radius: 22px;
  background: var(--surface-container);
  color: var(--foreground);
  text-align: left;
  cursor: pointer;
  transition:
    background 0.28s var(--ms-ease),
    color 0.28s var(--ms-ease),
    border-radius 0.45s var(--ms-spring),
    transform 0.35s var(--ms-spring);
}

.ms-tile:hover {
  background: var(--surface-container-high);
}

.ms-tile:active {
  transform: scale(0.975);
}

.ms-tile.is-on {
  border-radius: 28px;
  background: var(--m-bg);
  color: var(--m-fg);
}

.ms-tile-badge {
  flex: none;
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  background: var(--surface-container-highest);
  color: var(--m-badge);
  clip-path: var(--sh-circle);
  transition:
    clip-path 0.55s var(--ms-spring),
    transform 0.55s var(--ms-spring),
    background 0.25s ease,
    color 0.25s ease;
}

.ms-tile:hover .ms-tile-badge {
  clip-path: var(--sh-tile);
  transform: rotate(7deg);
}

.ms-tile.is-on .ms-tile-badge {
  clip-path: var(--sh-tile);
  background: var(--m-badge);
  color: var(--m-badge-fg);
}

.ms-tile-body {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.ms-tile-name {
  font-family: var(--font-display);
  font-size: 13.5px;
  font-weight: 500;
  line-height: 1.2;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ms-tile-stat {
  font-size: 11.5px;
  opacity: 0.72;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.ms-tile-dot {
  position: absolute;
  top: 10px;
  right: 10px;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  background: #ffb4ab;
}

.ms-title-enter-active,
.ms-icon-enter-active {
  transition: opacity 0.24s var(--ms-ease), transform 0.34s var(--ms-spring);
}
.ms-title-leave-active,
.ms-icon-leave-active {
  transition: opacity 0.12s ease, transform 0.12s ease;
}
.ms-title-enter-from { opacity: 0; transform: translateY(8px); }
.ms-title-leave-to { opacity: 0; transform: translateY(-5px); }
.ms-icon-enter-from { opacity: 0; transform: scale(0.65) rotate(-18deg); }
.ms-icon-leave-to { opacity: 0; transform: scale(0.7) rotate(14deg); }

@container (max-width: 600px) {
  .ms-hero { padding: 18px; border-radius: 26px; }
  .ms-hero-row { grid-template-columns: auto minmax(0, 1fr); }
  .ms-quilt-toggle { grid-column: 1 / -1; justify-self: start; }
  .ms-quilt { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}

@media (prefers-reduced-motion: reduce) {
  .ms-top *,
  .ms-top *::before,
  .ms-top *::after {
    animation: none !important;
    transition-duration: 0.01ms !important;
  }
}
</style>
