<template>
  <div class="inline-flex p-1 rounded-full bg-base-200" role="radiogroup" :aria-label="t('preview.format')">
    <button
        v-for="option in options"
        :key="option.value"
        type="button"
        role="radio"
        class="flex items-center gap-1.5 h-8 px-3.5 rounded-full text-sm transition-colors"
        :class="mode === option.value ? 'bg-base-100 text-base-content shadow-[0_1px_2px_rgba(0,0,0,0.08)]' : 'text-base-content/55 hover:text-base-content'"
        :aria-checked="mode === option.value"
        @click="mode = option.value"
    >
      <component :is="option.icon" class="w-4 h-4"/>
      {{ option.label }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { FilmIcon, MusicalNoteIcon } from '@heroicons/vue/24/outline';
import { DownloadMode } from '../../stores/quality';

const mode = defineModel<DownloadMode>({ required: true });
const { t } = useI18n();

const options = computed(() => [
  { value: 'video' as const, label: t('preview.video'), icon: FilmIcon },
  { value: 'audio' as const, label: t('preview.audio'), icon: MusicalNoteIcon },
]);
</script>
