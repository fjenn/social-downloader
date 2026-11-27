<template>
  <li class="group/row flex items-center gap-3 py-2.5 px-2 rounded-2xl hover:bg-base-100 transition-colors">
    <figure class="relative w-16 shrink-0 aspect-video rounded-lg overflow-hidden bg-base-300/60">
      <img
          v-if="group.thumbnail && !thumbFailed"
          :src="group.thumbnail"
          alt=""
          class="w-full h-full object-cover"
          @error="thumbFailed = true"
      />
      <platform-icon v-else-if="platform" :platform="platform" class="absolute inset-0 m-auto w-4 h-4 opacity-30"/>
    </figure>

    <div class="flex-1 min-w-0">
      <p class="text-sm font-medium truncate" :title="title">{{ title }}</p>
      <div class="mt-1 flex items-center gap-2 text-xs text-base-content/55 tabular-nums">
        <template v-if="isActive">
          <progress
              class="progress h-1 w-full max-w-56 [&::-webkit-progress-value]:bg-base-content [&::-moz-progress-bar]:bg-base-content"
              :value="percent ?? undefined"
              max="100"
          ></progress>
          <span class="shrink-0">{{ activeLabel }}</span>
        </template>
        <span v-else-if="state === MediaState.done" class="flex items-center gap-1 text-base-content/70">
          <check-icon class="w-3.5 h-3.5"/>{{ t('downloads.done') }}
        </span>
        <span v-else-if="state === MediaState.error" class="text-error truncate" :title="errorDetail">{{ errorMessage }}</span>
        <span v-else-if="isPaused">{{ t('downloads.paused') }}</span>
        <span v-else-if="state === MediaState.configure">{{ t('downloads.ready') }}</span>
        <span v-else class="flex items-center gap-1.5">
          <span class="loading loading-spinner w-3 h-3"></span>{{ t('downloads.fetching') }}
        </span>
      </div>
    </div>

    <div class="flex items-center gap-1 shrink-0">
      <button v-if="state === MediaState.done" type="button" :class="pill" :disabled="!destination" @click="reveal">
        {{ t('downloads.showInFolder') }}
      </button>
      <button v-else-if="state === MediaState.error" type="button" :class="pill" @click="emit('retry')">
        <arrow-path-icon class="w-3.5 h-3.5"/>{{ t('downloads.retry') }}
      </button>
      <button v-else-if="isPaused" type="button" :class="pill" @click="emit('download')">
        <play-icon class="w-3.5 h-3.5"/>{{ t('downloads.resume') }}
      </button>
      <button v-else-if="state === MediaState.configure" type="button" :class="pill" @click="emit('download')">
        <arrow-down-tray-icon class="w-3.5 h-3.5"/>{{ t('downloads.download') }}
      </button>
      <button
          type="button"
          class="w-8 h-8 grid place-items-center rounded-full text-base-content/40 hover:text-base-content hover:bg-base-200 transition-colors"
          :aria-label="isActive ? t('downloads.cancel') : t('downloads.remove')"
          :title="isActive ? t('downloads.cancel') : t('downloads.remove')"
          @click="emit('remove')"
      >
        <x-mark-icon class="w-4 h-4"/>
      </button>
    </div>
  </li>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ArrowDownTrayIcon,
  ArrowPathIcon,
  CheckIcon,
  PlayIcon,
  XMarkIcon,
} from '@heroicons/vue/24/outline';
import PlatformIcon from './PlatformIcon.vue';
import { Group } from '../../tauri/types/group';
import { MediaState, useMediaStateStore } from '../../stores/media/state';
import { useMediaProgressStore } from '../../stores/media/progress';
import { useMediaDestinationStore } from '../../stores/media/destination';
import { ProgressStage } from '../../tauri/types/progress';
import { formatBytesPerSec } from '../../helpers/units';
import { computeGroupPercentage } from '../../helpers/progress';
import { useOpener } from '../../composables/useOpener';
import { useGroupInfo } from '../../composables/useGroupInfo';

const props = defineProps<{ group: Group }>();
const emit = defineEmits<{ download: []; retry: []; remove: [] }>();

const { t } = useI18n();
const stateStore = useMediaStateStore();
const progressStore = useMediaProgressStore();
const destinationStore = useMediaDestinationStore();
const { revealPath } = useOpener();
const thumbFailed = ref(false);

const pill = 'btn btn-sm h-8 min-h-0 px-3.5 rounded-full border-0 gap-1.5 font-medium bg-base-content text-base-100 hover:bg-base-content/85';

const { platform, title, errorMessage, errorDetail } = useGroupInfo(() => props.group);

const state = computed(() => stateStore.getGroupState(props.group.id));
const isActive = computed(() => state.value === MediaState.downloading || state.value === MediaState.downloadingList);
const isPaused = computed(() => state.value === MediaState.paused || state.value === MediaState.pausedList);

const single = computed(() => progressStore.findDownloadProgress(props.group.id));
const list = computed(() => props.group.isCombined ? progressStore.findGroupProgress(props.group.id) : undefined);

const percent = computed<number | null>(() => {
  if (list.value) return computeGroupPercentage(list.value);
  const p = single.value;
  if (!p || p.percentage == null) return null;
  if (p.stage !== ProgressStage.downloading && p.stage !== ProgressStage.converting) return null;
  return p.percentage;
});

const activeLabel = computed(() => {
  if (list.value) {
    return t('downloads.ofTotal', { done: list.value.done ?? 0, total: list.value.total ?? 0 });
  }
  const p = single.value;
  if (!p || p.stage === ProgressStage.initializing) return t('downloads.preparing');
  if (p.stage === ProgressStage.converting) {
    return t('downloads.converting', { percent: Math.floor(p.percentage ?? 0) });
  }
  if (p.stage !== ProgressStage.downloading || p.percentage == null) return t('downloads.finishing');
  const pct = `${Math.floor(p.percentage)}%`;
  return p.speedBps ? `${pct} · ${formatBytesPerSec(p.speedBps)}` : pct;
});

const destination = computed(() => destinationStore.getPrimaryDestination(props.group.id)?.path);

async function reveal() {
  if (destination.value) await revealPath(destination.value);
}
</script>
