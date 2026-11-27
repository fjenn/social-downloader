<template>
  <div class="min-h-full flex flex-col items-center justify-center px-6 pb-[8vh]" data-tauri-drag-region>
    <app-mark class="w-12 h-12 mb-8"/>
    <h1 class="text-[28px] leading-tight font-semibold tracking-[-0.03em] text-center">
      {{ failed ? t('install.failed') : t('install.title') }}
    </h1>
    <p class="mt-2 text-[15px] text-base-content/55 text-center text-balance max-w-xs">
      {{ failed ? t('install.failedHint') : t('install.subtitle') }}
    </p>

    <div v-if="!failed" class="mt-10 w-full max-w-[280px]">
      <div
          class="h-1 w-full rounded-full bg-base-content/10 overflow-hidden"
          role="progressbar"
          :aria-valuemin="0"
          :aria-valuemax="100"
          :aria-valuenow="percent"
      >
        <div
            class="h-full rounded-full bg-base-content transition-[width] duration-300 ease-out"
            :style="{ width: `${Math.max(percent, 2)}%` }"
        />
      </div>
      <p class="mt-3 text-xs tabular-nums text-base-content/45 text-center">
        {{ percent >= 100 ? t('install.ready') : t('common.percentage', { percent }) }}
      </p>
    </div>

    <div v-else class="mt-8 flex flex-col items-center gap-3">
      <button
          type="button"
          class="h-10 px-6 rounded-full text-sm font-medium bg-base-content text-base-100 hover:bg-base-content/85 transition-colors"
          @click="install"
      >
        {{ t('install.retry') }}
      </button>
      <button
          type="button"
          class="h-8 px-4 rounded-full text-sm text-base-content/50 hover:text-base-content transition-colors"
          @click="router.push('/')"
      >
        {{ t('install.skip') }}
      </button>
      <p v-if="errorText" class="mt-2 max-w-sm text-xs text-base-content/40 text-center break-words">{{ errorText }}</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import AppMark from '../../components/AppMark.vue';
import { useBinariesStore } from '../../stores/binaries';

const { t } = useI18n();
const binariesStore = useBinariesStore();
const router = useRouter();

const failed = ref(false);
const thrown = ref('');

// One combined bar: bytes received over bytes expected across all tools.
// Tools that haven't reported a size yet count as 0% so the bar never jumps back.
const percent = computed(() => {
  const tools = Object.values(binariesStore.tools);
  if (tools.length === 0) return 0;
  const sum = tools.reduce((acc, tool) => acc + (tool.error ? 0 : tool.percent), 0);
  return Math.min(100, Math.round(sum / tools.length));
});

const toolErrors = computed(() => Object.entries(binariesStore.tools)
  .filter(([, tool]) => tool.error)
  .map(([name]) => name));

const errorText = computed(() => toolErrors.value.length > 0
  ? t('install.failedTools', { tools: toolErrors.value.join(', ') })
  : thrown.value);

async function install() {
  failed.value = false;
  thrown.value = '';
  for (const tool of Object.values(binariesStore.tools)) {
    tool.error = undefined;
  }
  try {
    await binariesStore.ensure();
  } catch (e) {
    thrown.value = String(e);
    failed.value = true;
    console.error(e);
    return;
  }
  if (toolErrors.value.length > 0) {
    failed.value = true;
    return;
  }
  for (const tool of Object.values(binariesStore.tools)) {
    tool.percent = 100;
  }
  setTimeout(() => void router.push('/'), 600);
}

onMounted(install);
</script>
