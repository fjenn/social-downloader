import { beforeEach, describe, expect, it } from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import { useQualityStore } from '../../src/stores/quality';
import { TrackType } from '../../src/tauri/types/media';

describe('quality store', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
  });

  it('downloads best video by default', () => {
    const store = useQualityStore();
    expect(store.optionsFor('video')).toEqual({ trackType: TrackType.both });
  });

  it('caps the height when a max quality is set', () => {
    const store = useQualityStore();
    store.setMaxHeight(1080);
    expect(store.optionsFor('video')).toEqual({ trackType: TrackType.both, height: 1080 });
  });

  it('ignores the cap for audio', () => {
    const store = useQualityStore();
    store.setMaxHeight(720);
    expect(store.optionsFor('audio')).toEqual({ trackType: TrackType.audio });
  });
});
