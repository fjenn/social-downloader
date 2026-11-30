import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';

export type HistoryEntry = {
  id: string;
  title: string;
  url: string;
  thumbnail?: string;
  path: string;
  /** File extension, e.g. "mp4". */
  format: string;
  finishedAt: number;
};

export type HistorySort = 'newest' | 'oldest';

const STORAGE_KEY = 'socialdl.history';

function read<T>(key: string, fallback: T): T {
  try {
    const raw = localStorage.getItem(key);
    return raw ? JSON.parse(raw) as T : fallback;
  } catch {
    return fallback;
  }
}

function write(key: string, value: unknown) {
  try {
    localStorage.setItem(key, JSON.stringify(value));
  } catch {
    // Storage unavailable: keep the in-memory list.
  }
}

/** Finished downloads, kept across restarts until the user removes them. */
export const useHistoryStore = defineStore('history', () => {
  const entries = ref<HistoryEntry[]>(read(STORAGE_KEY, []));
  const sort = ref<HistorySort>('newest');
  const missing = ref<Set<string>>(new Set());

  const sorted = computed(() => {
    const list = [...entries.value].sort((a, b) => a.finishedAt - b.finishedAt);
    return sort.value === 'newest' ? list.reverse() : list;
  });

  // Removed this session: the finished group is still loaded and would otherwise be recorded again.
  const removed = new Set<string>();

  function record(entry: Omit<HistoryEntry, 'finishedAt' | 'format'>) {
    if (removed.has(entry.id)) return;
    const existing = entries.value.find(e => e.id === entry.id);
    if (existing) {
      // The destination can arrive after the download reported done.
      if (existing.path || !entry.path) return;
      existing.path = entry.path;
      existing.format = extension(entry.path);
    } else {
      entries.value.push({ ...entry, format: extension(entry.path), finishedAt: Date.now() });
    }
    write(STORAGE_KEY, entries.value);
  }

  function remove(id: string) {
    removed.add(id);
    entries.value = entries.value.filter(e => e.id !== id);
    write(STORAGE_KEY, entries.value);
  }

  function toggleSort() {
    sort.value = sort.value === 'newest' ? 'oldest' : 'newest';
  }

  async function checkFiles() {
    const next = new Set<string>();
    await Promise.all(entries.value.map(async (entry) => {
      if (!entry.path) return;
      try {
        if (!await invoke<boolean>('path_exists', { path: entry.path })) next.add(entry.id);
      } catch {
        // Can't tell: leave the row as is.
      }
    }));
    missing.value = next;
  }

  return { entries, sort, sorted, missing, record, remove, toggleSort, checkFiles };
});

function extension(path: string): string {
  const match = /\.([a-z0-9]{1,5})$/i.exec(path);
  return match ? match[1].toLowerCase() : '';
}
