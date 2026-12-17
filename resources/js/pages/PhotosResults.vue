<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import type { PhotoEventDto, PhotosCapabilities, PhotosSearchResponse } from '../services/photos/types';
import { usePhotosSession } from '../services/photos/usePhotosSession';

const props = defineProps<{
  photoEvent: PhotoEventDto;
  capabilities: PhotosCapabilities;
}>();

const session = usePhotosSession();
const resultData = ref<PhotosSearchResponse | null>(null);

onMounted(async () => {
  const active = session.getSessionForEvent(props.photoEvent.slug);
  if (!active) {
    session.setRedirectNotice(
      'Sesi pencarian tidak tersimpan saat halaman dimuat ulang. Pilih selfie atau nomor BIB untuk mencari lagi.',
    );
    router.visit(`/photos/${props.photoEvent.slug}`, { replace: true });
    return;
  }

  resultData.value = active;
  const savedY = session.consumeScrollPosition();
  if (savedY > 0) {
    await nextTick();
    window.scrollTo({ top: savedY, behavior: 'auto' });
  }
});

const headlineText = computed(() => {
  const data = resultData.value;
  if (!data) return 'Hasil pencarian';
  if (data.total === 0) {
    return 'Belum ada foto yang cocok';
  }
  if (data.method === 'bib' && data.normalizedBib) {
    return `Ditemukan ${data.total} foto untuk BIB ${data.normalizedBib}`;
  }
  if (data.method === 'browse') {
    return `${data.total} foto diterbitkan`;
  }
  return `Ada ${data.total} foto yang mungkin cocok`;
});

const sublineText = computed(() => {
  const data = resultData.value;
  if (!data) return '';
  if (data.total === 0) {
    return 'Coba metode pencarian lain atau periksa kembali penulisan nomor BIB dengan angka nol di depan.';
  }
  if (data.method === 'face') {
    return 'Foto diurutkan berdasarkan kandidat terbaik pada contoh event ini. Periksa kembali sebelum mengunduh.';
  }
  if (data.method === 'bib') {
    return 'Hasil dicocokkan langsung dengan catatan nomor BIB yang terindeks pada event ini.';
  }
  return 'Ketuk salah satu foto untuk melihat pratinjau penuh dan mengunduh.';
});

function openDetail(photoId: string) {
  if (typeof window !== 'undefined') {
    session.saveScrollPosition(window.scrollY);
  }
  router.visit(`/photos/${props.photoEvent.slug}/${encodeURIComponent(photoId)}`);
}
</script>

<template>
  <div class="results-page">
    <header class="compact-bar">
      <Link
        :href="`/photos/${photoEvent.slug}`"
        class="icon-btn"
        aria-label="Kembali ke event foto"
      >
        <AppIcon name="back" :size="20" />
      </Link>
      <div class="bar-event-title">{{ photoEvent.name }}</div>
      <PhotosSimBanner v-if="capabilities.isSimulation" compact />
    </header>

    <div v-if="resultData" class="results-shell">
      <PhotosSimBanner v-if="capabilities.isSimulation" />

      <section class="results-head">
        <h1 class="screen-title tabular-nums" data-page-heading tabindex="-1">{{ headlineText }}</h1>
        <p class="meta-text results-sub">{{ sublineText }}</p>
      </section>

      <div v-if="resultData.items.length > 0" class="results-grid">
        <button
          v-for="item in resultData.items"
          :key="item.photoId"
          type="button"
          class="surface-card photo-tile"
          @click="openDetail(item.photoId)"
        >
          <div class="tile-media">
            <img
              :src="item.thumbUrl"
              :alt="`Foto ${photoEvent.name} oleh ${item.photographer}`"
              class="tile-img"
              loading="lazy"
            />
          </div>
          <div class="tile-meta">
            <div class="tile-top-row">
              <span class="tile-id tabular-nums">{{ item.photoId.toUpperCase() }}</span>
              <span v-if="item.isGroupPhoto" class="status-pill neutral">Foto grup</span>
            </div>
            <div class="tile-loc">{{ item.locationLabel }}</div>
          </div>
        </button>
      </div>

      <section v-else class="surface-card empty-box">
        <AppIcon name="image" :size="32" class="empty-ico" />
        <h2 class="empty-title">Belum ada foto yang cocok di event ini.</h2>
        <p class="meta-text empty-desc">
          Pastikan nomor BIB lengkap dengan angka nol di depan, atau coba cari lewat selfie.
        </p>
        <div class="empty-actions">
          <Link
            v-if="capabilities.faceSearch.enabled"
            :href="`/photos/${photoEvent.slug}/selfie`"
            class="btn-primary"
          >
            Cari dengan selfie
          </Link>
          <Link
            v-if="capabilities.bibSearch.enabled"
            :href="`/photos/${photoEvent.slug}/bib`"
            class="btn-secondary"
          >
            Coba nomor BIB lain
          </Link>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.results-page {
  padding: 12px var(--gutter) 44px;
}

.compact-bar {
  max-width: 960px;
  margin: 0 auto 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.bar-event-title {
  flex: 1;
  min-width: 0;
  font-weight: 700;
  font-size: 14px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.results-shell {
  max-width: 960px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.results-head {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.results-sub {
  margin: 0;
}

.results-grid {
  display: grid;
  gap: 12px;
  grid-template-columns: repeat(2, minmax(0, 1fr));
}

@media (min-width: 720px) {
  .results-grid {
    gap: 16px;
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

@media (min-width: 1040px) {
  .results-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.photo-tile {
  display: flex;
  flex-direction: column;
  padding: 0;
  overflow: hidden;
  text-align: left;
  cursor: pointer;
  transition: transform 150ms var(--ease-enter), border-color 150ms ease;
}

.photo-tile:hover {
  border-color: var(--border-strong);
  transform: translateY(-2px);
}

.tile-media {
  width: 100%;
  aspect-ratio: 4 / 5;
  background: var(--raised);
  overflow: hidden;
}

.tile-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.tile-meta {
  padding: 10px 12px 12px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.tile-top-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
}

.tile-id {
  font-size: 12px;
  font-weight: 800;
  color: var(--ink);
}

.tile-loc {
  font-size: 13px;
  line-height: 1.35;
  color: var(--muted);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.empty-box {
  padding: 32px 20px;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
}

.empty-ico {
  color: var(--muted);
}

.empty-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
}

.empty-desc {
  margin: 0;
  max-width: 420px;
}

.empty-actions {
  margin-top: 8px;
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 10px;
}
</style>
