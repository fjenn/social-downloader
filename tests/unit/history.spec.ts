import { describe, it, expect, beforeEach, vi } from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import { useHistoryStore } from '../../src/stores/history';

describe('history store', () => {
  beforeEach(() => {
    const data = new Map<string, string>();
    vi.stubGlobal('localStorage', {
      getItem: (key: string) => data.get(key) ?? null,
      setItem: (key: string, value: string) => data.set(key, value),
    });
    setActivePinia(createPinia());
  });

  it('persists finished downloads and fills a late destination', () => {
    const store = useHistoryStore();
    store.record({ id: 'a', title: 'A', url: 'https://youtu.be/x', path: '' });
    store.record({ id: 'a', title: 'A', url: 'https://youtu.be/x', path: '/tmp/A.MP4' });
    setActivePinia(createPinia());
    const reloaded = useHistoryStore();
    expect(reloaded.entries).toHaveLength(1);
    expect(reloaded.entries[0]).toMatchObject({ path: '/tmp/A.MP4', format: 'mp4' });
  });

  it('sorts newest first by default and removes without touching others', () => {
    const store = useHistoryStore();
    store.entries.push(
      { id: 'old', title: 'Old', url: '', path: '/o.mp4', format: 'mp4', finishedAt: 1 },
      { id: 'new', title: 'New', url: '', path: '/n.mp4', format: 'mp4', finishedAt: 2 },
    );
    expect(store.sorted.map(e => e.id)).toEqual(['new', 'old']);
    store.toggleSort();
    expect(store.sorted.map(e => e.id)).toEqual(['old', 'new']);
    store.remove('old');
    expect(store.entries.map(e => e.id)).toEqual(['new']);
  });

  it('keeps a removed download out even when it is recorded again', () => {
    const store = useHistoryStore();
    store.record({ id: 'a', title: 'A', url: 'https://youtu.be/x', path: '/tmp/A.mp4' });
    store.remove('a');
    store.record({ id: 'a', title: 'A', url: 'https://youtu.be/x', path: '/tmp/A.mp4' });
    expect(store.entries).toHaveLength(0);
  });
});
