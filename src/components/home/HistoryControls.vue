<template>
  <div class="flex items-center gap-1">
    <button type="button" :class="control" @click="historyStore.toggleSort()">
      <arrows-up-down-icon class="w-3.5 h-3.5"/>
      {{ historyStore.sort === 'newest' ? t('downloads.newest') : t('downloads.oldest') }}
    </button>
    <div ref="menuRoot" class="relative" @keydown.esc="open = false">
      <button type="button" :class="control" aria-haspopup="listbox" :aria-expanded="open" @click="open = !open">
        <platform-icon v-if="selected" :platform="selected" class="w-3.5 h-3.5"/>
        {{ selected?.name ?? t('downloads.allPlatforms') }}
        <chevron-down-icon class="w-3.5 h-3.5 opacity-60"/>
      </button>
      <ul
          v-if="open"
          role="listbox"
          class="absolute right-0 top-full mt-1 z-20 min-w-44 max-h-72 overflow-y-auto p-1 rounded-2xl bg-base-100 border border-base-300 shadow-lg"
      >
        <li v-for="option in options" :key="option.id">
          <button
              type="button"
              role="option"
              class="w-full flex items-center gap-2 h-8 px-3 rounded-xl text-sm text-left hover:bg-base-200 transition-colors"
              :aria-selected="option.id === (selected?.id ?? '')"
              @click="choose(option.id)"
          >
            <platform-icon v-if="option.platform" :platform="option.platform" class="w-3.5 h-3.5 shrink-0"/>
            <span class="flex-1 truncate">{{ option.name }}</span>
            <check-icon v-if="option.id === (selected?.id ?? '')" class="w-3.5 h-3.5"/>
          </button>
        </li>
      </ul>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { ArrowsUpDownIcon, CheckIcon, ChevronDownIcon } from '@heroicons/vue/24/outline';
import PlatformIcon from './PlatformIcon.vue';
import { Platform } from '../../helpers/platforms';
import { useHistoryStore } from '../../stores/history';

const props = defineProps<{ platforms: Platform[] }>();
const filter = defineModel<string>({ required: true });

const { t } = useI18n();
const historyStore = useHistoryStore();
const open = ref(false);
const menuRoot = ref<HTMLElement | null>(null);

const control = 'flex items-center gap-1.5 text-sm px-3 h-8 rounded-full text-base-content/60 hover:text-base-content hover:bg-base-100 transition-colors';

const selected = computed(() => props.platforms.find(p => p.id === filter.value));
const options = computed(() => [
  { id: '', name: t('downloads.allPlatforms'), platform: undefined as Platform | undefined },
  ...props.platforms.map(p => ({ id: p.id, name: p.name, platform: p })),
]);

function choose(id: string) {
  filter.value = id;
  open.value = false;
}

// WebKit doesn't focus buttons on click, so outside clicks are caught on the document.
function onPointerDown(event: PointerEvent) {
  if (!menuRoot.value?.contains(event.target as Node)) open.value = false;
}

watch(open, (isOpen) => {
  if (isOpen) document.addEventListener('pointerdown', onPointerDown);
  else document.removeEventListener('pointerdown', onPointerDown);
});

onBeforeUnmount(() => document.removeEventListener('pointerdown', onPointerDown));
</script>
