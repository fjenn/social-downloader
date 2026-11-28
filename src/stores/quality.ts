import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { DownloadOptions, TrackType } from '../tauri/types/media';
import { usePreferencesStore } from './preferences';

export type DownloadMode = 'video' | 'audio';

/** Heights offered as a quality cap; null means best available. */
export const qualityCaps = [null, 2160, 1440, 1080, 720, 480] as const;
export type QualityCap = typeof qualityCaps[number];

const STORAGE_KEY = 'socialdl.maxHeight';

function readCap(): QualityCap {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    const value = raw ? Number(raw) : null;
    return (qualityCaps as readonly (number | null)[]).includes(value) ? value as QualityCap : null;
  } catch {
    return null;
  }
}

export const useQualityStore = defineStore('quality', () => {
  const preferencesStore = usePreferencesStore();
  const maxHeight = ref<QualityCap>(readCap());

  const mode = computed<DownloadMode>({
    get: () => preferencesStore.preferences.formats.trackType === TrackType.audio ? 'audio' : 'video',
    set: (next) => {
      const trackType = next === 'audio' ? TrackType.audio : TrackType.both;
      preferencesStore.preferences.formats.trackType = trackType;
      void preferencesStore.patch({ formats: { trackType } }).catch(console.error);
    },
  });

  function setMaxHeight(next: QualityCap) {
    maxHeight.value = next;
    try {
      if (next === null) localStorage.removeItem(STORAGE_KEY);
      else localStorage.setItem(STORAGE_KEY, String(next));
    } catch {
      // Storage unavailable: keep the in-memory choice.
    }
  }

  function optionsFor(target: DownloadMode = mode.value): DownloadOptions {
    if (target === 'audio') return { trackType: TrackType.audio };
    return maxHeight.value === null
      ? { trackType: TrackType.both }
      : { trackType: TrackType.both, height: maxHeight.value };
  }

  return { maxHeight, mode, setMaxHeight, optionsFor };
});
