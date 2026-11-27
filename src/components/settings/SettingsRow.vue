<template>
  <div class="flex items-center justify-between gap-4 min-h-14 px-5 py-3">
    <div class="min-w-0">
      <p class="text-[15px]">{{ label }}</p>
      <!-- Paths cut from the left so the folder name stays visible. -->
      <p v-if="hint" class="text-xs text-base-content/50 truncate [direction:rtl] text-left" :title="hint"><bdi>{{ hint }}</bdi></p>
    </div>
    <div class="shrink-0 flex items-center gap-2">
      <slot/>
    </div>
  </div>
</template>

<script setup lang="ts">
defineProps<{ label: string; hint?: string }>();
</script>
