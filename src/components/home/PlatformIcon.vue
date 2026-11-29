<template>
  <span
      v-if="platform.favicon"
      class="favicon"
      :class="platform.favicon.opaque ? 'favicon-full' : platform.favicon.light ? 'favicon-dark' : 'favicon-soft'"
      aria-hidden="true"
  >
    <span class="favicon-img" :style="spriteStyle(platform.favicon.index)"></span>
  </span>
  <svg v-else-if="platform.icon" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true" focusable="false">
    <path :d="platform.icon" :fill-rule="platform.evenOdd ? 'evenodd' : undefined"/>
  </svg>
  <globe-alt-icon v-else aria-hidden="true"/>
</template>

<script setup lang="ts">
import { GlobeAltIcon } from '@heroicons/vue/24/outline';
import { faviconSprite, Platform } from '../../helpers/platforms';
import spriteUrl from '../../assets/favicons/sprite.webp';

defineProps<{ platform: Platform }>();

const { size, pad, cols, rows } = faviconSprite;
const cell = size + pad * 2;

/** Percentages keep the 64px cell mapped to the element at any CSS size (crisp on retina). */
function spriteStyle(index: number) {
  const col = index % cols;
  const row = Math.floor(index / cols);
  const pos = (offset: number, count: number) => `${(offset / (count * cell - size)) * 100}%`;
  return {
    backgroundImage: `url(${spriteUrl})`,
    backgroundSize: `${(cols * cell / size) * 100}% ${(rows * cell / size) * 100}%`,
    backgroundPosition: `${pos(col * cell + pad, cols)} ${pos(row * cell + pad, rows)}`,
  };
}
</script>

<style scoped>
/* The outline paints over the icon, so white tiles and white logos keep a hairline edge. */
.favicon {
  display: inline-grid;
  place-items: center;
  overflow: hidden;
  border-radius: 24%;
  outline: 1px solid color-mix(in oklab, var(--color-base-content) 12%, transparent);
  outline-offset: -1px;
}

.favicon-img {
  width: 100%;
  height: 100%;
  background-repeat: no-repeat;
}

/* Transparent or small marks sit inset on a soft tile that stays light in dark mode. */
.favicon-soft {
  background: #fff;
}

.favicon-soft .favicon-img,
.favicon-dark .favicon-img {
  width: 76%;
  height: 76%;
}

.favicon-dark {
  background: #1c1c1b;
}

.favicon-full .favicon-img {
  border-radius: inherit;
}
</style>
