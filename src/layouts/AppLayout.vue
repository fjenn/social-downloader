<template>
  <the-header/>
  <main class="flex-grow min-w-0 overflow-y-auto overflow-x-hidden h-full relative bg-base-200">
    <router-view/>
  </main>
</template>
<script setup lang="ts">
import TheHeader from '../components/TheHeader.vue';
</script>
<style>
#app {
  @apply flex;
  @apply h-screen;
  @apply flex-col;
}
</style>
