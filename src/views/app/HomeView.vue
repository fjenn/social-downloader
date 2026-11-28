<template>
  <div class="min-h-full flex flex-col items-center px-6 pb-10">
    <section
        class="w-full max-w-2xl flex flex-col items-center transition-[padding] duration-300"
        :class="hasContent ? 'pt-10' : 'pt-[18vh]'"
    >
      <h1 class="text-[40px] leading-none font-semibold tracking-[-0.04em] mb-8">{{ t('home.headline') }}</h1>
      <paste-box
          ref="linkBox"
          :busy="isFetching"
          :placeholder="placeholder"
          @submit="onSubmit"
          @detect="detected = $event?.id"
      />
      <platform-chips :active="detected ?? chosen" @select="onChip" @more="sheetOpen = true"/>
      <sites-sheet v-if="sheetOpen" @close="closeSheet"/>
    </section>

    <section v-if="showPreview && homeStore.previewGroup" class="w-full max-w-2xl mt-8">
      <preview-card
          :group="homeStore.previewGroup"
          :state="homeStore.previewState"
          @download="downloadPreview"
          @close="homeStore.clearPreview()"
          @retry="homeStore.retry(homeStore.previewGroup.id)"
      />
    </section>

    <section v-if="homeStore.listGroups.length > 0" class="w-full max-w-2xl mt-10">
      <header class="flex items-center justify-between px-2 mb-1">
        <h2 class="text-sm font-medium text-base-content/50">{{ t('downloads.title') }}</h2>
        <div class="flex items-center gap-1">
          <button
              v-if="homeStore.readyGroups.length > 1"
              type="button"
              class="text-sm px-3 h-8 rounded-full hover:bg-base-100 transition-colors"
              @click="homeStore.downloadReady()"
          >
            {{ t('downloads.downloadAll', { n: homeStore.readyGroups.length }) }}
          </button>
          <button
              v-if="hasFinished"
              type="button"
              class="text-sm px-3 h-8 rounded-full text-base-content/50 hover:text-base-content hover:bg-base-100 transition-colors"
              @click="homeStore.clearFinished()"
          >
            {{ t('downloads.clear') }}
          </button>
        </div>
      </header>
      <TransitionGroup tag="ul" name="row" class="flex flex-col">
        <download-row
            v-for="group in homeStore.listGroups"
            :key="group.id"
            :group="group"
            @download="homeStore.download(group.id)"
            @retry="homeStore.retry(group.id)"
            @remove="homeStore.remove(group.id)"
        />
      </TransitionGroup>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import PasteBox from '../../components/home/PasteBox.vue';
import PlatformChips from '../../components/home/PlatformChips.vue';
import SitesSheet from '../../components/home/SitesSheet.vue';
import PreviewCard from '../../components/home/PreviewCard.vue';
import DownloadRow from '../../components/home/DownloadRow.vue';
import { useHomeStore } from '../../stores/home';
import { MediaState, useMediaStateStore } from '../../stores/media/state';
import { MainPlatform, PlatformId } from '../../helpers/platforms';
import { useToastStore } from '../../stores/toast';

const { t } = useI18n();
const homeStore = useHomeStore();
const stateStore = useMediaStateStore();
const toastStore = useToastStore();

const linkBox = ref<{ focus: () => void } | null>(null);
const detected = ref<string>();
const chosen = ref<PlatformId>();
const placeholder = ref('');
const submitting = ref(false);
const sheetOpen = ref(false);

const showPreview = computed(() => !!homeStore.previewGroupId);
const isFetching = computed(() => submitting.value);
const hasContent = computed(() => !!homeStore.previewGroup || homeStore.listGroups.length > 0);
const hasFinished = computed(() => homeStore.listGroups.some((group) => {
  const state = stateStore.getGroupState(group.id);
  return state === MediaState.done || state === MediaState.error;
}));

async function onSubmit(url: string) {
  submitting.value = true;
  chosen.value = undefined;
  placeholder.value = '';
  try {
    await homeStore.submit(url);
  } catch (e) {
    console.error(e);
    homeStore.clearPreview();
    toastStore.showToast(t('home.errors.fetchFailed'), { style: 'error' });
  } finally {
    submitting.value = false;
  }
}

function closeSheet() {
  sheetOpen.value = false;
  linkBox.value?.focus();
}

function onChip(platform: MainPlatform) {
  chosen.value = chosen.value === platform.id ? undefined : platform.id;
  placeholder.value = chosen.value ? platform.example : '';
  linkBox.value?.focus();
}

async function downloadPreview() {
  const id = homeStore.previewGroupId;
  if (!id) return;
  try {
    await homeStore.download(id);
  } catch (e) {
    console.error(e);
  }
  linkBox.value?.focus();
}
</script>

<style scoped>
.row-enter-active, .row-leave-active { transition: opacity .2s ease, transform .2s ease; }
.row-enter-from, .row-leave-to { opacity: 0; transform: translateY(-4px); }
</style>
