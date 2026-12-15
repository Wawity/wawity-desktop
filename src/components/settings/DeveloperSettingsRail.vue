<template>
  <nav ref="strip" class="strip" :aria-label="t('settings.title')" data-no-press>
    <button v-for="sec in sections" :key="sec.key" type="button"
      :aria-current="sec.key === modelValue ? 'page' : undefined"
      :aria-keyshortcuts="String(sec.hotkey)" :title="`${sec.label} · ${sec.hotkey}`"
      @click="select(sec.key)">
      <span class="symbol"><component :is="sec.icon" :size="17" aria-hidden="true" />
        <kbd>{{ sec.hotkey }}</kbd>
      </span>
      {{ sec.dockLabel }}
    </button>
  </nav>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount, watch } from 'vue';
import { t } from '../../i18n';
import { syncDitherRest } from '../../appearance/dither';
import type { SettingsSectionMeta, SettingsTabKey } from './useSettingsMeta';

const props = defineProps<{ modelValue: SettingsTabKey; sections: SettingsSectionMeta[] }>();
const emit = defineEmits<{ 'update:modelValue': [value: SettingsTabKey] }>();
const strip = ref<HTMLElement>();

function select(key: SettingsTabKey) {
  const scroller = strip.value?.closest('.main-content');
  if (scroller) scroller.scrollTop = 0;
  emit('update:modelValue', key);
}

function onKeydown(e: KeyboardEvent) {
  if (e.ctrlKey || e.metaKey || e.altKey || e.defaultPrevented || e.repeat || e.isComposing) return;
  if (e.target instanceof HTMLElement && (e.target.isContentEditable ||
    e.target.closest('input, textarea, select, .hotkey-btn--recording, [role="dialog"]'))) return;
  const sec = props.sections.find(s => String(s.hotkey) === e.key);
  if (sec) {
    e.preventDefault();
    select(sec.key);
  }
}

onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
watch(() => props.modelValue, () => syncDitherRest(), { flush: 'post' });
</script>

<style scoped>
.strip {
  display: grid;
  grid-template-columns: repeat(6, minmax(0, 1fr));
  position: sticky;
  top: 0;
  z-index: 8;
  background: #101013;
  border: 1px solid #ffffff1c;
  border-radius: 7px;
  overflow: hidden;
  box-shadow: 0 6px 15px #0003;
}
button {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  gap: 8px;
  padding: 10px 9px 11px;
  border: none;
  background: transparent;
  color: #afadb8;
  font: 500 12px/1.25 var(--font-sans);
  text-align: left;
  overflow-wrap: anywhere;
  transition: background-color .12s steps(3), color .12s;
}
button + button { border-left: 1px solid #ffffff16; }
button:hover { background: #222126; color: white; }
button[aria-current] { background: var(--primary); color: #1b1324; font-weight: 650; }
button:focus-visible { outline: 2px solid white; outline-offset: -3px; }
.symbol { display: flex; align-items: center; justify-content: space-between; }
kbd { font: 11px var(--font-mono); opacity: .8; }
@container (max-width: 660px) {
  .strip { grid-template-columns: repeat(3,minmax(0,1fr)); }
  button { flex-direction: row; align-items: center; gap: 6px; padding: 9px 7px; }
  button:nth-child(n+4) { border-top: 1px solid #ffffff16; }
  kbd { display: none; }
}
@container (max-width: 405px) {
  .strip { grid-template-columns: repeat(2,minmax(0,1fr)); }
}
</style>
