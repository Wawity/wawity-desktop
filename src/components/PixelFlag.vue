<template>
  <canvas
    ref="cv"
    class="px-flag"
    :width="w"
    :height="h"
    :style="{ width: `${w * scale}px`, height: `${h * scale}px` }"
    aria-hidden="true"
  />
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from 'vue';
import { pixelFlag } from '../lib/pixelFlag';

const props = withDefaults(
  defineProps<{ code?: string | null; w?: number; h?: number; scale?: number }>(),
  { code: 'UN', w: 16, h: 11, scale: 2 },
);

const cv = ref<HTMLCanvasElement | null>(null);
let paintId = 0;

async function paint() {
  const id = ++paintId;
  const data = await pixelFlag(props.code, props.w, props.h);
  const ctx = cv.value?.getContext('2d');
  if (!ctx || id !== paintId) return;
  ctx.putImageData(data, 0, 0);
}

onMounted(paint);
watch(() => [props.code, props.w, props.h], paint);
</script>

<style scoped>
.px-flag {
  display: block;
  flex: none;
  image-rendering: pixelated;
}
</style>
