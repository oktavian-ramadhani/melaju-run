<script setup lang="ts">
import type { PosterStickerKey } from '../../services/journey/types';

withDefaults(
  defineProps<{
    kind: PosterStickerKey;
    size?: number;
  }>(),
  { size: 40 },
);
</script>

<template>
  <svg
    :width="size"
    :height="size"
    viewBox="0 0 48 48"
    fill="none"
    aria-hidden="true"
    class="sticker-svg"
  >
    <template v-if="kind === 'medal'">
      <path d="M16 5h7l3 11h-7L16 5z" fill="#FF5365" />
      <path d="M32 5h-7l-3 11h7L32 5z" fill="#D73740" />
      <circle cx="24" cy="29" r="13" fill="#FFD17C" stroke="#8F5E14" stroke-width="2" />
      <circle cx="24" cy="29" r="8.5" fill="#FFE6A8" />
      <polygon
        points="24,22 26,26.5 31,27 27.2,30.2 28.4,35 24,32.3 19.6,35 20.8,30.2 17,27 22,26.5"
        fill="#B67617"
      />
    </template>

    <template v-else-if="kind === 'fire'">
      <path
        d="M25.5 5C25.5 11.5 34 15 34 25c0 6.8-4.5 13-11 15 1.8-2.6 1.5-6-1.2-8.2-1.8 2.2-2.8 4.4-1.6 8.2C14.8 38.2 11 33 11 26c0-6.5 4.8-10.2 8-13.5 0.4 3.2 2.2 4.8 4.2 5.2-0.8-4.2 0.2-9 2.3-12.7z"
        fill="#FF6B3D"
      />
      <path
        d="M23.2 22c0 3.2 4.5 5 4.5 9.2 0 3.5-2.5 6.4-5.7 6.8-2.8-0.4-5-2.9-5-6.2 0-3.8 3.2-6 6.2-9.8z"
        fill="#FFD17C"
      />
    </template>

    <template v-else-if="kind === 'shoe'">
      <path
        d="M7 29c0-3 2-5.5 5-6.5l8-3 4.5-6.5 5.5 2c1.2 4.2 4.8 7 10 8.2 2.8 0.7 4 2.8 4 5.8v3H7v-3z"
        fill="#FAFAFC"
        stroke="#191A1E"
        stroke-width="2"
        stroke-linejoin="round"
      />
      <path d="M6 31.5h39v3.5a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2v-3.5z" fill="#FF5365" />
      <line x1="22" y1="20" x2="26" y2="23" stroke="#1554F5" stroke-width="2.5" stroke-linecap="round" />
    </template>

    <template v-else-if="kind === 'mountain'">
      <circle cx="34" cy="14" r="5" fill="#FFD17C" />
      <path d="M5 38L18 14l9 14 5-7 11 17H5z" fill="#3B8D6E" stroke="#191A1E" stroke-width="2" stroke-linejoin="round" />
      <path d="M18 14l-4.5 8 4.5 2 4.5-2L18 14z" fill="#FAFAFC" />
    </template>

    <template v-else>
      <line x1="11" y1="7" x2="11" y2="41" stroke="#FAFAFC" stroke-width="3" stroke-linecap="round" />
      <path d="M13 9h23l-4.5 7L36 23H13V9z" fill="#FF5365" stroke="#191A1E" stroke-width="1.8" stroke-linejoin="round" />
      <circle cx="22" cy="16" r="2.2" fill="#FAFAFC" />
    </template>
  </svg>
</template>

<style scoped>
.sticker-svg {
  display: block;
  filter: drop-shadow(0 6px 12px rgba(0, 0, 0, 0.36));
}
</style>
