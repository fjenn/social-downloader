<template>
  <ul class="flex flex-wrap justify-center gap-2" :aria-label="t('home.platforms')">
    <li v-for="platform in platforms" :key="platform.id">
      <button
          type="button"
          class="flex items-center gap-1.5 h-8 pl-2.5 pr-3 rounded-full text-[13px] border transition-colors"
          :class="platform.id === active
            ? 'bg-base-content text-base-100 border-base-content'
            : 'bg-transparent border-base-300 text-base-content/60 hover:text-base-content hover:border-base-content/30'"
          :aria-pressed="platform.id === active"
          @click="emit('select', platform)"
      >
        <platform-icon :platform="platform" class="w-3.5 h-3.5"/>
        {{ platform.name }}
      </button>
    </li>
  </ul>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import PlatformIcon from './PlatformIcon.vue';
import { Platform, PlatformId, platforms } from '../../helpers/platforms';

defineProps<{ active?: PlatformId }>();
const emit = defineEmits<{ select: [platform: Platform] }>();
const { t } = useI18n();
</script>
