import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { useMediaStore } from './media/media';
import { useMediaGroupStore } from './media/group';
import { MediaState, useMediaStateStore } from './media/state';
import { useMediaOptionsStore } from './media/options';
import { DownloadMode, useQualityStore } from './quality';
import { Group } from '../tauri/types/group';
import { v4 as uuidv4 } from 'uuid';

/**
 * One-screen flow: the link being previewed lives here; everything the user
 * has sent to download shows up in the list below it.
 */
export const useHomeStore = defineStore('home', () => {
  const mediaStore = useMediaStore();
  const groupStore = useMediaGroupStore();
  const stateStore = useMediaStateStore();
  const optionsStore = useMediaOptionsStore();
  const qualityStore = useQualityStore();

  const previewGroupId = ref<string | null>(null);

  const previewGroup = computed<Group | undefined>(() =>
    previewGroupId.value ? groupStore.findGroupById(previewGroupId.value) : undefined,
  );

  const previewState = computed(() =>
    previewGroupId.value ? stateStore.getGroupState(previewGroupId.value) : undefined,
  );

  const listGroups = computed(() =>
    groupStore.orderedGroups.filter(group => group.id !== previewGroupId.value),
  );

  const readyGroups = computed(() =>
    listGroups.value.filter(group => stateStore.getGroupState(group.id) === MediaState.configure),
  );

  async function submit(url: string) {
    clearPreview();
    const groupId = uuidv4();
    previewGroupId.value = groupId;
    await mediaStore.dispatchMediaInfoFetch(url, false, true, groupId);
  }

  function clearPreview() {
    const id = previewGroupId.value;
    previewGroupId.value = null;
    if (!id) return;
    const state = stateStore.getGroupState(id);
    // A preview nobody downloaded is dropped instead of cluttering the list.
    if (state === MediaState.fetching || state === MediaState.fetchingList
      || state === MediaState.configure || state === MediaState.error) {
      if (groupStore.findGroupById(id)) mediaStore.deleteGroup(id);
    }
  }

  async function download(groupId: string, mode: DownloadMode = qualityStore.mode) {
    const options = qualityStore.optionsFor(mode);
    optionsStore.setOptions(groupId, options);
    if (groupId === previewGroupId.value) previewGroupId.value = null;
    await mediaStore.downloadGroup(groupId, options);
  }

  async function downloadReady() {
    await Promise.all(readyGroups.value.map(group => download(group.id)));
  }

  async function retry(groupId: string) {
    const group = groupStore.findGroupById(groupId);
    if (!group?.url) return;
    const url = group.url;
    const wasPreview = groupId === previewGroupId.value;
    mediaStore.deleteGroup(groupId);
    const newId = uuidv4();
    if (wasPreview) {
      previewGroupId.value = newId;
      await mediaStore.dispatchMediaInfoFetch(url, false, true, newId);
      return;
    }
    await mediaStore.dispatchMediaInfoFetch(url, false, true, newId);
    // Retried list items go straight back to downloading once ready.
    try {
      const readyIds = await mediaStore.waitForGroupReady(newId);
      await Promise.all(readyIds.map(id => download(id)));
    } catch {
      // The fetch failed again; the row shows the error.
    }
  }

  function remove(groupId: string) {
    if (groupId === previewGroupId.value) previewGroupId.value = null;
    if (groupStore.findGroupById(groupId)) mediaStore.deleteGroup(groupId);
  }

  function clearFinished() {
    for (const group of [...listGroups.value]) {
      const state = stateStore.getGroupState(group.id);
      if (state === MediaState.done || state === MediaState.error) {
        mediaStore.deleteGroup(group.id);
      }
    }
  }

  return {
    previewGroupId,
    previewGroup,
    previewState,
    listGroups,
    readyGroups,
    submit,
    clearPreview,
    download,
    downloadReady,
    retry,
    remove,
    clearFinished,
  };
});
