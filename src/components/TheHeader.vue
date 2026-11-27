<template>
  <header class="relative z-20 h-14 shrink-0 flex items-center justify-between px-4" :class="{ 'pl-[84px]': isMac }" data-tauri-drag-region>
    <router-link :to="{ name: 'home' }" class="flex items-center gap-2 font-semibold tracking-[-0.02em] text-[15px] px-2" :aria-label="BRAND.name">
      <app-mark class="w-5 h-5"/>
      {{ BRAND.name }}
    </router-link>
    <router-link
        v-if="route.name === 'home'"
        :to="{ name: 'settings' }"
        class="w-9 h-9 grid place-items-center rounded-full text-base-content/55 hover:text-base-content hover:bg-base-100 transition-colors"
        :title="t('settings.title')"
    >
      <span class="sr-only">{{ t('settings.title') }}</span>
      <cog6-tooth-icon class="w-5 h-5"/>
    </router-link>
    <router-link
        v-else
        :to="{ name: 'home' }"
        class="h-9 px-4 grid place-items-center rounded-full text-sm font-medium bg-base-content text-base-100 hover:bg-base-content/85 transition-colors"
    >
      {{ t('common.done') }}
    </router-link>
  </header>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { useRoute } from 'vue-router';
import { Cog6ToothIcon } from '@heroicons/vue/24/outline';
import AppMark from './AppMark.vue';
import { BRAND } from '../brand';

const { t } = useI18n();
const route = useRoute();
// macOS draws the traffic lights inside the header (overlay title bar).
const isMac = navigator.userAgent.includes('Mac');
</script>
