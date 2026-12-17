<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import type { EventListItem } from '../types';
import { resolveEventCover } from '../utils/covers';
import { animateBookmarkPop } from '../composables/useGsapMotion';
import AppIcon from './AppIcon.vue';

const props = withDefaults(
  defineProps<{
    event: EventListItem;
    variant?: 'hero' | 'horizontal' | 'rail' | 'list';
  }>(),
  { variant: 'hero' },
);

const emit = defineEmits<{
  (e: 'toggle-save', eventId: number): void;
}>();

const imgFailed = ref(false);

const resolvedCoverUrl = computed(() => resolveEventCover(props.event.coverImageUrl));
const hasCoverImage = computed(() => Boolean(resolvedCoverUrl.value) && !imgFailed.value);

const statusInfo = computed(() => {
  switch (props.event.serverStatus) {
    case 'open':
      return { label: 'Pendaftaran dibuka', tone: 'ok' };
    case 'upcoming':
      return { label: 'Segera dibuka', tone: 'pending' };
    case 'sold_out':
      return { label: 'Kuota habis', tone: 'danger' };
    default:
      return { label: 'Ditutup', tone: 'neutral' };
  }
});

function handleBookmark(ev: MouseEvent) {
  ev.preventDefault();
  ev.stopPropagation();
  animateBookmarkPop(ev.currentTarget as HTMLElement);
  emit('toggle-save', props.event.id);
}
</script>

<template>
  <article class="event-card" :class="`is-${variant}`">
    <template v-if="variant === 'list'">
      <Link :href="`/event/${event.slug}`" class="list-card-link">
        <div class="list-thumb">
          <img
            v-if="hasCoverImage"
            :src="resolvedCoverUrl!"
            :alt="event.name"
            loading="lazy"
            class="thumb-img"
            @error="imgFailed = true"
          />
          <div v-else class="track-fallback-thumb" aria-hidden="true">
            <span class="thumb-initials">{{ event.organizerInitials }}</span>
          </div>
        </div>

        <div class="list-card-copy">
          <div class="list-card-top">
            <span class="status-pill" :class="statusInfo.tone">{{ statusInfo.label }}</span>
          </div>
          <h3 class="list-card-title">{{ event.name }}</h3>
          <div class="list-card-meta tabular-nums">
            <span>{{ event.sessionDateLabel }}</span>
            <span>{{ event.city }} &middot; {{ event.categorySummary }} &middot; {{ event.lowestPriceLabel }}</span>
          </div>
        </div>
      </Link>

      <button
        type="button"
        class="bookmark-btn is-inline"
        :class="{ 'is-saved': event.saved }"
        :aria-label="event.saved ? `Hapus simpanan ${event.name}` : `Simpan ${event.name}`"
        :aria-pressed="event.saved"
        @click="handleBookmark"
      >
        <AppIcon :name="event.saved ? 'bookmark-filled' : 'bookmark'" :size="20" />
      </button>
    </template>

    <template v-else-if="variant === 'rail'">
      <div class="rail-card-wrap">
        <Link :href="`/event/${event.slug}`" class="rail-card-link">
          <div class="rail-media-frame">
            <img
              v-if="hasCoverImage"
              :src="resolvedCoverUrl!"
              :alt="event.name"
              loading="lazy"
              class="rail-img"
              @error="imgFailed = true"
            />
            <div v-else class="track-fallback-cover" aria-hidden="true">
              <span class="fallback-tag">{{ event.terrainLabel }}</span>
            </div>
            <div class="rail-top-scrim" aria-hidden="true"></div>
            <span class="status-pill rail-badge" :class="statusInfo.tone">{{ statusInfo.label }}</span>
          </div>

          <div class="rail-copy">
            <h3 class="rail-title">{{ event.name }}</h3>
            <div class="rail-meta tabular-nums">
              {{ event.sessionDateLabel }} &middot; {{ event.city }}
            </div>
            <div class="rail-price tabular-nums">
              {{ event.categorySummary }} &middot; {{ event.lowestPriceLabel }}
            </div>
          </div>
        </Link>

        <button
          type="button"
          class="bookmark-btn is-floating"
          :class="{ 'is-saved': event.saved }"
          :aria-label="event.saved ? `Hapus simpanan ${event.name}` : `Simpan ${event.name}`"
          :aria-pressed="event.saved"
          @click="handleBookmark"
        >
          <AppIcon :name="event.saved ? 'bookmark-filled' : 'bookmark'" :size="19" />
        </button>
      </div>
    </template>

    <template v-else>
      <div class="photo-box">
        <Link :href="`/event/${event.slug}`" class="photo-link">
          <img
            v-if="hasCoverImage"
            :src="resolvedCoverUrl!"
            :alt="event.name"
            :loading="variant === 'hero' ? 'eager' : 'lazy'"
            class="photo-img"
            @error="imgFailed = true"
          />
          <div v-else class="track-fallback-cover" aria-hidden="true">
            <span class="fallback-tag">Lintasan {{ event.terrainLabel }}</span>
          </div>

          <div class="photo-scrim"></div>

          <div class="photo-top-row">
            <span class="status-pill" :class="statusInfo.tone">{{ statusInfo.label }}</span>
          </div>

          <div class="photo-bottom">
            <div class="card-kicker">
              {{ event.organizerName }} &middot; {{ event.terrainLabel }}
            </div>
            <h3 class="card-title">{{ event.name }}</h3>
            <div class="card-meta tabular-nums">
              <span>{{ event.sessionDateLabel }} &middot; {{ event.city }}</span>
              <span class="card-price">{{ event.categorySummary }} &middot; {{ event.lowestPriceLabel }}</span>
            </div>
          </div>
        </Link>

        <button
          type="button"
          class="bookmark-btn is-floating"
          :class="{ 'is-saved': event.saved }"
          :aria-label="event.saved ? `Hapus simpanan ${event.name}` : `Simpan ${event.name}`"
          :aria-pressed="event.saved"
          @click="handleBookmark"
        >
          <AppIcon :name="event.saved ? 'bookmark-filled' : 'bookmark'" :size="20" />
        </button>
      </div>
    </template>
  </article>
</template>

<style scoped>
.event-card {
  position: relative;
}

.photo-box {
  position: relative;
  aspect-ratio: 5 / 4;
  width: 100%;
  border-radius: var(--radius-photo);
  overflow: hidden;
  background: var(--surface);
  border: 1px solid var(--border);
}

.event-card.is-horizontal .photo-box {
  aspect-ratio: 4 / 3;
}

.photo-link {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  width: 100%;
  height: 100%;
  padding: 16px;
  text-decoration: none;
  color: var(--ink);
}

.photo-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 30%;
}

.track-fallback-cover {
  position: absolute;
  inset: 0;
  background:
    radial-gradient(circle at 80% 20%, rgba(255, 83, 101, 0.22), transparent 55%),
    repeating-linear-gradient(
      -25deg,
      rgba(250, 250, 252, 0.03) 0px,
      rgba(250, 250, 252, 0.03) 2px,
      transparent 2px,
      transparent 16px
    ),
    linear-gradient(145deg, #1d1b24 0%, #101016 100%);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
}

.fallback-tag {
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: rgba(183, 183, 194, 0.62);
}

.photo-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    rgba(9, 9, 12, 0.48) 0%,
    rgba(9, 9, 12, 0.16) 36%,
    rgba(9, 9, 12, 0.94) 100%
  );
  pointer-events: none;
}

.photo-top-row {
  position: relative;
  z-index: 2;
  padding-right: 54px;
}

.photo-bottom {
  position: relative;
  z-index: 2;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.card-kicker {
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}

.card-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(20px, 5vw, 24px);
  font-weight: 800;
  line-height: 1.15;
  color: var(--ink);
}

.card-meta {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.card-price {
  color: var(--ink);
  font-weight: 600;
}

/* Rail variant (§06.1.C: 16:10 photo, 20px radius, copy below photo) */
.rail-card-wrap {
  position: relative;
}

.rail-card-link {
  display: flex;
  flex-direction: column;
  gap: 10px;
  text-decoration: none;
  color: var(--ink);
}

.rail-media-frame {
  position: relative;
  aspect-ratio: 16 / 10;
  width: 100%;
  border-radius: 20px;
  overflow: hidden;
  background: var(--surface);
  border: 1px solid var(--border);
}

.rail-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 30%;
  display: block;
}

.rail-top-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(9, 9, 12, 0.45) 0%, transparent 45%);
  pointer-events: none;
}

.rail-badge {
  position: absolute;
  top: 12px;
  left: 12px;
  z-index: 2;
}

.rail-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding-inline: 2px;
}

.rail-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 800;
  line-height: 1.2;
  color: var(--ink);
}

.rail-meta {
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.rail-price {
  font-size: 13px;
  font-weight: 700;
  color: var(--ink);
}

.bookmark-btn {
  display: grid;
  place-items: center;
  min-width: 48px;
  min-height: 48px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.18);
  background: rgba(9, 9, 12, 0.72);
  color: var(--ink);
  cursor: pointer;
}

.bookmark-btn.is-floating {
  position: absolute;
  top: 10px;
  right: 10px;
  z-index: 5;
}

.bookmark-btn.is-saved {
  color: var(--accent);
  border-color: rgba(255, 83, 101, 0.45);
}

/* List card variant */
.event-card.is-list {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px;
  border-radius: 20px;
  background: var(--surface);
  border: 1px solid var(--border);
}

.list-card-link {
  flex: 1;
  min-width: 0;
  display: flex;
  align-items: center;
  gap: 12px;
  text-decoration: none;
  color: var(--ink);
}

.list-thumb {
  width: 80px;
  height: 80px;
  flex-shrink: 0;
  border-radius: 16px;
  overflow: hidden;
  background: var(--raised);
}

.thumb-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 25%;
  display: block;
}

.track-fallback-thumb {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  background: linear-gradient(135deg, #211d28 0%, #111116 100%);
}

.thumb-initials {
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 16px;
  color: var(--muted);
}

.list-card-copy {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.list-card-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 800;
  line-height: 1.2;
  color: var(--ink);
}

.list-card-meta {
  display: flex;
  flex-direction: column;
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.bookmark-btn.is-inline {
  flex-shrink: 0;
  background: var(--raised);
  border-color: var(--border);
}
</style>
