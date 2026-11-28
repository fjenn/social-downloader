<template>
  <form class="w-full" autocomplete="off" @submit.prevent="submit">
    <div
        class="group flex items-center gap-3 h-16 pl-5 pr-2 rounded-full bg-base-100 border transition-colors"
        :class="hasError ? 'border-error/60' : 'border-base-300 focus-within:border-base-content/50'"
    >
      <span class="w-6 h-6 shrink-0 grid place-items-center">
        <Transition name="pop" mode="out-in">
          <platform-icon
              v-if="detected"
              :key="detected.id"
              :platform="detected"
              class="w-5 h-5"
              :aria-label="detected.name || t('sites.supported')"
          />
          <link-icon v-else class="w-5 h-5 opacity-35"/>
        </Transition>
      </span>
      <label for="link-input" class="sr-only">{{ t('home.placeholder') }}</label>
      <input
          id="link-input"
          ref="input"
          v-model="url"
          class="flex-1 min-w-0 bg-transparent outline-none text-lg placeholder:text-base-content/35"
          :placeholder="placeholder || t('home.placeholder')"
          type="text"
          inputmode="url"
          autocorrect="off"
          autocapitalize="off"
          spellcheck="false"
          @input="message = ''"
      />
      <button
          v-if="url.trim()"
          type="submit"
          class="btn btn-primary h-12 w-12 p-0 rounded-full border-0"
          :disabled="busy"
          :aria-label="t('home.go')"
      >
        <span v-if="busy" class="loading loading-spinner loading-sm"></span>
        <arrow-right-icon v-else class="w-5 h-5"/>
      </button>
      <button
          v-else
          type="button"
          class="btn btn-primary h-12 px-6 rounded-full border-0 font-medium"
          @click="paste"
      >
        {{ t('home.paste') }}
      </button>
    </div>
    <p class="h-5 mt-2.5 mb-3 leading-5 text-sm text-center" :class="hasError ? 'text-error' : 'text-base-content/50'" role="status">
      {{ message }}
    </p>
  </form>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { readText } from '@tauri-apps/plugin-clipboard-manager';
import { ArrowRightIcon, LinkIcon } from '@heroicons/vue/24/outline';
import PlatformIcon from './PlatformIcon.vue';
import { checkLink, detectPlatform, Platform } from '../../helpers/platforms';

const props = defineProps<{ busy?: boolean; placeholder?: string }>();
const emit = defineEmits<{
  submit: [url: string];
  detect: [platform: Platform | undefined];
}>();

const { t } = useI18n();
const url = ref('');
const message = ref('');
const hasError = ref(false);
const input = ref<HTMLInputElement | null>(null);

const detected = computed(() => detectPlatform(url.value));
watch(detected, platform => emit('detect', platform));

function submit() {
  if (props.busy) return;
  const result = checkLink(url.value);
  hasError.value = result.kind !== 'ok' && result.kind !== 'empty';
  switch (result.kind) {
    case 'empty':
      message.value = '';
      return;
    case 'invalid':
      message.value = t('home.errors.invalid');
      return;
    case 'unsupported':
      message.value = t('home.errors.unsupported', { site: result.site });
      return;
    case 'ok':
      message.value = '';
      emit('submit', result.url);
      url.value = '';
  }
}

async function paste() {
  let text = '';
  try {
    text = (await readText())?.trim() ?? '';
  } catch {
    text = '';
  }
  if (!text) {
    hasError.value = false;
    message.value = t('home.errors.clipboardEmpty');
    input.value?.focus();
    return;
  }
  url.value = text;
  submit();
}

function focus() {
  input.value?.focus();
}

defineExpose({ focus });

onMounted(focus);
</script>

<style scoped>
.pop-enter-active, .pop-leave-active { transition: opacity .15s ease, transform .15s ease; }
.pop-enter-from, .pop-leave-to { opacity: 0; transform: scale(.7); }
</style>
