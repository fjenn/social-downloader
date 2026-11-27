<template>
  <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false">
    <path :d="platform.icon" :fill-rule="platform.evenOdd ? 'evenodd' : undefined"/>
  </svg>
</template>

<script setup lang="ts">
import { Platform } from '../../helpers/platforms';

defineProps<{ platform: Platform }>();
</script>
