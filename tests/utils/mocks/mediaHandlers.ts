import { ensureInvokeArgsObject, IPCHandler } from '../tauriMock';
import { InvokeArgs } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { EntryItem, MediaAddPayload, MediaFormat } from '../../../src/tauri/types/media';

const sampleFormats: MediaFormat[] = [
  { id: 'f1080', height: 1080, fps: 60, audioCodecs: [], videoCodecs: [] },
  { id: 'f720', height: 720, fps: 30, audioCodecs: [], videoCodecs: [] },
  { id: 'audio', abr: 120, audioCodecs: [], videoCodecs: [] },
];

export const mediaHandlers: Record<string, IPCHandler> = {
  media_info: (_cmd: string, args: InvokeArgs | undefined): string => {
    const { groupId, id, url } = ensureInvokeArgsObject<{ groupId: string; id: string; url: string }>(args, 'media_info');

    if (url.includes('playlist-small')) {
      void emitPlaylistLeader(id, url, groupId, 2);
      return groupId;
    }
    if (url.includes('playlist-large')) {
      void emitPlaylistLeader(id, url, groupId, 50);
      return groupId;
    }
    if (url.includes('missing')) {
      setTimeout(() => {
        void emit('media_fatal', {
          id, groupId, exitCode: 1, internal: false, message: 'Video unavailable', details: null, timestamp: Date.now(),
        });
      }, 300);
      return groupId;
    }
    setTimeout(() => {
      void emit<MediaAddPayload>('media_add', {
        groupId,
        total: 1,
        item: {
          id,
          url,
          title: 'Test Video',
          uploader: 'Test Channel',
          duration: 754,
          thumbnail: sampleThumbnail,
          audioCodecs: ['aac'],
          formats: sampleFormats,
          filesize: 123,
          isLeader: true,
        },
      });
    }, 300);
    return 'test-group';
  },
  media_download: (_cmd: string, args: InvokeArgs | undefined): string => {
    const { groupId, items } = ensureInvokeArgsObject<{ groupId: string; items: { id: string }[] }>(args, 'media_download');
    for (const { id } of items) {
      void simulateDownload(groupId, id);
    }
    return groupId;
  },
  media_playlist_expand: (_cmd: string, args: InvokeArgs | undefined): string => {
    const { groupId, entries } = ensureInvokeArgsObject<{ groupId: string; entries: EntryItem[] }>(
      args,
      'media_playlist_expand',
    );

    void emitExpandedPlaylist(groupId, entries);
    return groupId;
  },
};

const sampleThumbnail = `data:image/svg+xml,${encodeURIComponent(
  '<svg xmlns="http://www.w3.org/2000/svg" width="320" height="180"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
  + '<stop offset="0" stop-color="#d9d4c7"/><stop offset="1" stop-color="#8a8f98"/></linearGradient></defs>'
  + '<rect width="320" height="180" fill="url(#g)"/></svg>',
)}`;

const wait = (ms: number) => new Promise(resolve => setTimeout(resolve, ms));

async function simulateDownload(groupId: string, id: string): Promise<void> {
  await emit('media_progress_stage', { id, groupId, stage: 'downloading' });
  for (let percentage = 0; percentage <= 100; percentage += 10) {
    await emit('media_progress', { id, groupId, category: 'video', percentage, speedBps: 4_200_000, etaSecs: 5 });
    await wait(200);
  }
  await emit('media_destination', { id, groupId, destination: { path: '/Users/me/Downloads/Test Video.mp4', confidence: 1 } });
  await emit('media_complete', { id, groupId });
}

const emitPlaylistLeader = async (id: string, url: string, groupId: string, total: number): Promise<string> => {
  const entries = Array.from({ length: total }, (_, index) => ({
    index,
    videoUrl: `${url}?v=${index + 1}`,
  }));

  await emit<MediaAddPayload>('media_add', {
    groupId,
    total,
    item: {
      id: `${id}-pl`,
      url,
      title: 'Playlist',
      audioCodecs: ['aac'],
      formats: sampleFormats,
      filesize: 0,
      entries,
      playlistCount: total,
    },
  });
  return groupId;
};

async function emitExpandedPlaylist(groupId: string, entries: EntryItem[]): Promise<void> {
  for (const entry of entries) {
    await emit<MediaAddPayload>('media_add', {
      groupId,
      total: entries.length,
      item: {
        id: `${groupId}-${entry.index}`,
        url: entry.videoUrl,
        title: `Item ${entry.index + 1}`,
        audioCodecs: ['aac'],
        formats: sampleFormats,
        filesize: 0,
      },
    });
  }
}
