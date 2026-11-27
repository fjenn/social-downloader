/**
 * Page titles some sites hand back ("MathWorks | 127 likes · 1 comment | LinkedIn")
 * read badly in the UI: drop a trailing " | <site>" and like/comment counters.
 */
export function cleanTitle(raw: string, platformName?: string): string {
  let title = raw.trim();
  if (platformName) {
    const suffix = new RegExp(`\\s*[|·–-]\\s*${platformName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\s*$`, 'i');
    title = title.replace(suffix, '');
  }
  title = title
    .split(/\s+\|\s+/)
    .filter(part => !/^[\d.,]+[KMB]?\s+(likes?|reactions?|comments?|views?)\b/i.test(part))
    .join(' | ');
  return title || raw;
}
