<template>
  <Teleport to="body">
    <div class="fixed inset-0 z-50 grid place-items-center p-4 bg-black/30 backdrop-blur-[2px]" @click.self="emit('close')">
      <section
          role="dialog"
          aria-modal="true"
          aria-labelledby="sites-title"
          class="w-full max-w-md h-[min(640px,85vh)] flex flex-col rounded-box bg-base-100 border border-base-300 shadow-xl overflow-hidden"
          @keydown.esc.stop="emit('close')"
      >
        <header class="flex items-start justify-between gap-3 px-5 pt-5">
          <div>
            <h2 id="sites-title" class="text-lg font-semibold tracking-tight">{{ t('sites.title') }}</h2>
            <p class="text-sm text-base-content/50">{{ t('sites.count', { n: format(visible.length) }) }}</p>
          </div>
          <button
              type="button"
              class="h-8 w-8 -mr-1.5 grid place-items-center rounded-full text-base-content/50 hover:text-base-content hover:bg-base-200 transition-colors"
              :aria-label="t('sites.close')"
              @click="emit('close')"
          >
            <x-mark-icon class="w-5 h-5"/>
          </button>
        </header>

        <div class="px-5 pt-4 pb-3">
          <label class="flex items-center gap-2 h-10 px-4 rounded-full border border-base-300 focus-within:border-base-content/50 transition-colors">
            <magnifying-glass-icon class="w-4 h-4 opacity-40 shrink-0"/>
            <span class="sr-only">{{ t('sites.search') }}</span>
            <input
                ref="search"
                v-model="query"
                type="search"
                class="flex-1 min-w-0 bg-transparent outline-none text-sm placeholder:text-base-content/35"
                :placeholder="t('sites.search')"
                autocorrect="off"
                autocapitalize="off"
                spellcheck="false"
            />
          </label>
        </div>

        <div class="flex-1 overflow-y-auto px-3 pb-2" data-testid="sites-list">
          <template v-for="section in sections" :key="section.letter">
            <h3 class="sticky top-0 z-10 px-2 py-1 bg-base-100 text-xs font-medium text-base-content/40">{{ section.letter }}</h3>
            <ul>
              <li
                  v-for="site in section.sites"
                  :key="site.id"
                  class="flex items-center gap-3 h-9 px-2 rounded-lg hover:bg-base-200"
              >
                <platform-icon :platform="site" class="w-4 h-4 shrink-0 text-base-content/70"/>
                <span class="text-sm truncate">{{ site.name }}</span>
                <span class="ml-auto pl-2 text-xs text-base-content/40 truncate">{{ site.domains[0] }}</span>
              </li>
            </ul>
          </template>
          <p v-if="sections.length === 0" class="px-2 py-10 text-sm text-center text-base-content/50">
            {{ t('sites.empty') }}
          </p>
        </div>

        <footer class="flex items-center justify-between gap-3 px-5 h-12 border-t border-base-300">
          <span class="text-xs text-base-content/40">{{ t('sites.poweredBy') }}</span>
          <label class="flex items-center gap-2 text-xs text-base-content/60 cursor-pointer select-none">
            {{ t('sites.showAdult') }}
            <input v-model="showAdult" type="checkbox" class="toggle toggle-xs"/>
          </label>
        </footer>
      </section>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { MagnifyingGlassIcon, XMarkIcon } from '@heroicons/vue/24/outline';
import PlatformIcon from './PlatformIcon.vue';
import { Site, sites } from '../../helpers/platforms';

const emit = defineEmits<{ close: [] }>();
const { t, locale } = useI18n();

const query = ref('');
const showAdult = ref(false);
const search = ref<HTMLInputElement | null>(null);

const fold = (value: string) => value.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const format = (value: number) => value.toLocaleString(locale.value);

const visible = computed(() => {
  const needle = fold(query.value.trim());
  return sites.filter(site => (showAdult.value || !site.adult)
    && (!needle || fold(site.name).includes(needle) || site.domains.some(domain => domain.includes(needle))));
});

const sections = computed(() => {
  const out: { letter: string; sites: Site[] }[] = [];
  for (const site of visible.value) {
    const first = fold(site.name).charAt(0).toUpperCase();
    const letter = /[A-Z]/.test(first) ? first : '#';
    let section = out.find(item => item.letter === letter);
    if (!section) {
      section = { letter, sites: [] };
      out.push(section);
    }
    section.sites.push(site);
  }
  return out.sort((a, b) => (a.letter === '#' ? -1 : b.letter === '#' ? 1 : a.letter.localeCompare(b.letter)));
});

onMounted(() => search.value?.focus());
</script>
