<template>
  <svg v-if="platform.icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false">
    <path :d="platform.icon" :fill-rule="platform.evenOdd ? 'evenodd' : undefined"/>
  </svg>
  <globe-alt-icon v-else aria-hidden="true"/>
</template>

<script setup lang="ts">
import { GlobeAltIcon } from '@heroicons/vue/24/outline';
import { Platform } from '../../helpers/platforms';

defineProps<{ platform: Platform }>();
</script>
