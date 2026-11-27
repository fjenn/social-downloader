<template>
  <div class="max-w-xl mx-auto px-6 pt-10 pb-12 flex flex-col items-center text-center">
    <app-mark class="w-16 h-16 mb-5"/>
    <h1 class="text-2xl font-semibold tracking-[-0.03em]">{{ BRAND.name }}</h1>
    <p class="text-base-content/55 mt-1">{{ t('about.tagline') }}</p>
    <p v-if="appVersion" class="text-sm text-base-content/40 mt-1 tabular-nums">{{ t('about.version', { version: appVersion }) }}</p>

    <div class="w-full mt-8 rounded-box bg-base-100 border border-base-300 p-5 text-sm text-left leading-relaxed text-base-content/70">
      <i18n-t keypath="about.credit" tag="p" scope="global">
        <template #project>
          <a :href="BRAND.upstream.url" class="underline underline-offset-2 text-base-content" target="_blank" rel="noopener">{{ BRAND.upstream.name }}</a>
        </template>
        <template #author>{{ BRAND.upstream.author }}</template>
      </i18n-t>
      <p class="mt-2">{{ t('about.license', { license: BRAND.license }) }}</p>
      <p class="mt-2">{{ t('about.poweredBy') }}</p>
    </div>

    <div class="flex gap-2 mt-6">
      <a :href="BRAND.website" target="_blank" rel="noopener" :class="pill">{{ t('about.website') }}</a>
      <button type="button" :class="pill" @click="openLicenses">{{ t('about.licenses') }}</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import AppMark from '../../components/AppMark.vue';
import { useOpener } from '../../composables/useOpener';
import { BRAND } from '../../brand';

const { t } = useI18n();
const { openInternalPath } = useOpener();
const appVersion = typeof __APP_VERSION__ === 'undefined' ? '' : __APP_VERSION__;

const pill = 'btn btn-sm h-9 min-h-0 px-4 rounded-full border border-base-300 bg-base-100 font-medium hover:bg-base-200';

async function openLicenses() {
  try {
    await openInternalPath('licenses/3rdpartylicenses.txt');
  } catch (e) {
    console.error(e);
  }
}
</script>
