<template>
  <MaterialPicker v-if="style === 'material'" :query="query" :compact="compact" />
  <DeveloperPicker v-else-if="style === 'developer'" :query="query" :compact="compact" />
  <ServerColumns v-else :query="query" />
</template>

<script setup lang="ts">import { computed } from 'vue';
import { useVpnStore } from '../../stores/vpn';
import ServerColumns from '../ServerColumns.vue';
import MaterialPicker from './MaterialPicker.vue';
import DeveloperPicker from './DeveloperPicker.vue';

withDefaults(defineProps<{ query?: string; compact?: boolean }>(), {
  query: '',
  compact: false,
});

const vpn = useVpnStore();
const style = computed(() => vpn.settings.ui_style);
</script>
