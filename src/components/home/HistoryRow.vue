<template>
  <li
      class="group/row flex items-center gap-3 py-2.5 px-2 rounded-2xl hover:bg-base-100 transition-colors"
      :class="missing ? 'opacity-50' : 'cursor-pointer'"
      :title="missing ? undefined : t('downloads.open')"
      @click="open"
  >
    <figure class="relative w-16 shrink-0 aspect-video rounded-lg overflow-hidden bg-base-300/60">
      <img
          v-if="entry.thumbnail && !thumbFailed"
          :src="entry.thumbnail"
          alt=""
          class="w-full h-full object-cover"
          @error="thumbFailed = true"
      />
      <platform-icon v-else-if="platform" :platform="platform" class="absolute inset-0 m-auto w-4 h-4 opacity-30"/>
    </figure>

    <div class="flex-1 min-w-0">
      <p class="text-sm font-medium truncate" :title="title">{{ title }}</p>
      <div class="mt-1 flex items-center gap-1.5 text-xs text-base-content/55 tabular-nums">
        <span v-if="missing">{{ t('downloads.missing') }}</span>
        <template v-else>
          <platform-icon v-if="platform" :platform="platform" class="w-3 h-3 shrink-0"/>
          <span class="truncate">{{ meta }}</span>
        </template>
      </div>
    </div>

    <div class="flex items-center gap-1 shrink-0">
      <button v-if="!missing && entry.path" type="button" :class="pill" @click.stop="reveal">
        {{ t('downloads.showInFolder') }}
      </button>
      <button
          type="button"
          class="w-8 h-8 grid place-items-center rounded-full text-base-content/40 hover:text-base-content hover:bg-base-200 transition-colors"
          :aria-label="t('downloads.remove')"
          :title="t('downloads.remove')"
          @click.stop="historyStore.remove(entry.id)"
      >
        <x-mark-icon class="w-4 h-4"/>
      </button>
    </div>
  </li>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { XMarkIcon } from '@heroicons/vue/24/outline';
import PlatformIcon from './PlatformIcon.vue';
import { detectPlatform } from '../../helpers/platforms';
import { cleanTitle } from '../../helpers/title';
import { HistoryEntry, useHistoryStore } from '../../stores/history';
import { useOpener } from '../../composables/useOpener';

const props = defineProps<{ entry: HistoryEntry }>();

const { t, locale } = useI18n();
const historyStore = useHistoryStore();
const { openPath, revealPath } = useOpener();
const thumbFailed = ref(false);

const pill = 'btn btn-sm h-8 min-h-0 px-3.5 rounded-full border-0 gap-1.5 font-medium bg-base-content text-base-100 hover:bg-base-content/85';

const platform = computed(() => detectPlatform(props.entry.url));
const title = computed(() => cleanTitle(props.entry.title, platform.value?.name) || props.entry.url);
const missing = computed(() => historyStore.missing.has(props.entry.id));

const meta = computed(() => {
  const when = new Date(props.entry.finishedAt).toLocaleString(locale.value, { dateStyle: 'medium', timeStyle: 'short' });
  return [platform.value?.name, when, props.entry.format.toUpperCase()].filter(Boolean).join(' · ');
});

async function open() {
  if (missing.value || !props.entry.path) return;
  try {
    await openPath(props.entry.path);
  } catch {
    void historyStore.checkFiles();
  }
}

async function reveal() {
  try {
    await revealPath(props.entry.path);
  } catch {
    void historyStore.checkFiles();
  }
}
</script>
