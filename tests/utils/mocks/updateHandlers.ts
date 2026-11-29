import { IPCHandler } from '../tauriMock';

export type UpdaterMockData = {
  notice?: string;
};

export const updateHandlers: Record<string, IPCHandler> = {
  updater_take_notice: (): string | null => window.E2E.updater?.notice ?? null,
};
