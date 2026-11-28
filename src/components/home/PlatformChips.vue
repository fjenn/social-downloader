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
    <li>
      <button
          type="button"
          class="flex items-center gap-1 h-8 pl-2.5 pr-3 rounded-full text-[13px] border transition-colors"
          :class="isOther
            ? 'bg-base-content text-base-100 border-base-content'
            : 'bg-transparent border-base-300 text-base-content/60 hover:text-base-content hover:border-base-content/30'"
          aria-haspopup="dialog"
          @click="emit('more')"
      >
        <plus-icon class="w-3.5 h-3.5"/>
        {{ t('home.moreSites', { n: moreCount.toLocaleString(locale) }) }}
      </button>
    </li>
  </ul>
</template>

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { PlusIcon } from '@heroicons/vue/20/solid';
import PlatformIcon from './PlatformIcon.vue';
import { MainPlatform, platforms, sites } from '../../helpers/platforms';

const props = defineProps<{ active?: string }>();
const emit = defineEmits<{ select: [platform: MainPlatform]; more: [] }>();
const { t, locale } = useI18n();

/** The sheet lists non-adult sites by default; the chip promises exactly that many. */
const moreCount = sites.filter(site => !site.adult).length;
const isOther = computed(() => !!props.active?.startsWith('site:'));
</script>
