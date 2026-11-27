import { computed, MaybeRefOrGetter, toValue } from 'vue';
import { useI18n } from 'vue-i18n';
import { Group } from '../tauri/types/group';
import { detectPlatform } from '../helpers/platforms';
import { useMediaDiagnosticsStore } from '../stores/media/diagnostics';
import { cleanTitle } from '../helpers/title';

export function formatClock(totalSeconds?: number): string {
  if (!totalSeconds || totalSeconds <= 0) return '';
  const s = Math.floor(totalSeconds);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = (s % 60).toString().padStart(2, '0');
  return h > 0 ? `${h}:${m.toString().padStart(2, '0')}:${sec}` : `${m}:${sec}`;
}

/** Display bits shared by the preview card and the downloads list. */
export function useGroupInfo(group: MaybeRefOrGetter<Group>) {
  const { t, te } = useI18n();
  const diagnosticsStore = useMediaDiagnosticsStore();

  const platform = computed(() => detectPlatform(toValue(group).url));
  const title = computed(() => {
    const raw = toValue(group).title;
    return raw ? cleanTitle(raw, platform.value?.name) : toValue(group).url;
  });
  const duration = computed(() => formatClock(toValue(group).duration));
  const source = computed(() => platform.value?.name ?? toValue(group).extractor ?? '');

  /** Specific reason when the engine recognised the error, otherwise empty. */
  const errorReason = computed(() => {
    const id = toValue(group).id;
    const code = diagnosticsStore.findLastDiagnosticByGroupId(id)?.code;
    return code && code !== 'unknown' && te(`errors.runner.${code}.shortMessage`)
      ? t(`errors.runner.${code}.shortMessage`)
      : '';
  });

  const errorMessage = computed(() => errorReason.value || t('downloads.failed'));

  const errorDetail = computed(() => {
    const id = toValue(group).id;
    return diagnosticsStore.findLastDiagnosticByGroupId(id)?.message
      ?? diagnosticsStore.findLastFatalByGroupId(id)?.message
      ?? '';
  });

  return { platform, title, duration, source, errorReason, errorMessage, errorDetail };
}
