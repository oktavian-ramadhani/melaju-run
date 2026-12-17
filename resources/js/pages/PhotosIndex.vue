<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import type { PhotoEventDto } from '../services/photos/types';

defineProps<{
  events: PhotoEventDto[];
  isSimulation: boolean;
}>();
</script>

<template>
  <div class="photos-index-page">
    <div class="photos-index-shell">
      <header class="photos-head">
        <div class="photos-kicker">Melaju Photos</div>
        <h1 class="screen-title" data-page-heading tabindex="-1">Foto event</h1>
        <p class="meta-text photos-lead">
          Pilih event untuk mencari foto larimu lewat selfie atau nomor BIB.
        </p>
        <PhotosSimBanner v-if="isSimulation" />
      </header>

      <section class="events-stack" aria-label="Daftar dokumentasi event">
        <template v-for="item in events" :key="item.slug">
          <Link v-if="item.published" :href="`/photos/${item.slug}`" class="surface-card photo-event-card">
            <div class="event-thumb-wrap">
              <img :src="item.coverImageUrl" :alt="item.name" class="event-thumb" loading="lazy" />
            </div>
            <div class="event-card-body">
              <div class="event-badges">
                <span class="status-pill ok">{{ item.statusLabel }}</span>
                <span v-if="isSimulation" class="status-pill pending">Simulasi</span>
              </div>
              <h2 class="event-card-title">{{ item.name }}</h2>
              <div class="meta-text">{{ item.dateLabel }} · {{ item.city }}</div>
              <span class="event-card-link">
                <span>Buka pencarian foto</span>
                <AppIcon name="chevron-right" :size="16" />
              </span>
            </div>
          </Link>

          <article v-else class="surface-card photo-event-card is-unpublished">
            <div class="event-thumb-wrap">
              <img :src="item.coverImageUrl" :alt="item.name" class="event-thumb" loading="lazy" />
            </div>
            <div class="event-card-body">
              <div class="event-badges">
                <span class="status-pill neutral">{{ item.statusLabel }}</span>
              </div>
              <h2 class="event-card-title">{{ item.name }}</h2>
              <div class="meta-text">{{ item.dateLabel }} · {{ item.city }}</div>
              <p class="meta-text unpub-note">
                Pencarian dibuka setelah fotografer dan panitia menerbitkan galeri.
              </p>
            </div>
          </article>
        </template>
      </section>
    </div>
  </div>
</template>

<style scoped>
.photos-index-page {
  padding: 20px var(--gutter) 32px;
}

.photos-index-shell {
  max-width: 840px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.photos-head {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.photos-kicker {
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--accent);
}

.photos-lead {
  margin: 0;
  max-width: 560px;
}

.events-stack {
  display: grid;
  gap: 16px;
  grid-template-columns: minmax(0, 1fr);
}

@media (min-width: 720px) {
  .events-stack {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.photo-event-card {
  display: flex;
  flex-direction: column;
  overflow: hidden;
  text-decoration: none;
  transition: transform 150ms var(--ease-enter), border-color 150ms ease;
}

.photo-event-card:not(.is-unpublished):hover {
  border-color: var(--border-strong);
  transform: translateY(-2px);
}

.photo-event-card.is-unpublished {
  opacity: 0.78;
}

.event-thumb-wrap {
  aspect-ratio: 16 / 9;
  background: var(--raised);
  overflow: hidden;
}

.event-thumb {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.event-card-body {
  padding: 16px 18px 18px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.event-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.event-card-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
  line-height: 1.25;
  color: var(--ink);
}

.event-card-link {
  margin-top: 6px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  color: var(--ink);
  font-size: 14px;
  font-weight: 700;
}

.unpub-note {
  margin: 4px 0 0;
}
</style>
