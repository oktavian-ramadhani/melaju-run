<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import { useCoverParallax } from '../composables/useGsapMotion';
import {
  createPhotosService,
  PhotosServiceError,
  type PhotoEventDto,
  type PhotosCapabilities,
} from '../services/photos';
import { usePhotosSession } from '../services/photos/usePhotosSession';

const props = defineProps<{
  photoEvent: PhotoEventDto;
  capabilities: PhotosCapabilities;
}>();

const heroEl = ref<HTMLElement | null>(null);
const photoEl = ref<HTMLElement | null>(null);
const browseLoading = ref(false);
const browseError = ref<string | null>(null);

useCoverParallax(heroEl, photoEl);

const session = usePhotosSession();
const redirectNotice = ref<string | null>(null);

onMounted(() => {
  session.ensureEventContext(props.photoEvent.slug);
  redirectNotice.value = session.consumeRedirectNotice();
});

const statusLine = computed(() => {
  if (props.capabilities.indexingStatus !== 'ready') {
    return 'Indeks foto masih berjalan. Hasil dapat bertambah.';
  }
  return `${props.capabilities.publishedPhotoCount} foto diterbitkan untuk pencarian`;
});

async function openBrowseGallery() {
  if (browseLoading.value || !props.capabilities.allowBrowse) return;
  browseLoading.value = true;
  browseError.value = null;

  try {
    const service = createPhotosService(props.capabilities);
    const response = await service.browseGallery(props.photoEvent.slug);
    session.setSearchResult(props.photoEvent.slug, response);
    router.visit(`/photos/${props.photoEvent.slug}/results`);
  } catch (err) {
    browseError.value =
      err instanceof PhotosServiceError ? err.message : 'Galeri tidak dapat dibuka saat ini.';
  } finally {
    browseLoading.value = false;
  }
}
</script>

<template>
  <div class="photos-event-page">
    <div ref="heroEl" class="photos-cover-hero">
      <img
        ref="photoEl"
        :src="photoEvent.coverImageUrl"
        :alt="photoEvent.name"
        class="photos-cover-img"
      />
      <div class="photos-cover-scrim" aria-hidden="true"></div>

      <div class="photos-floating-top">
        <Link href="/photos" class="icon-btn is-glass" aria-label="Kembali ke daftar foto event">
          <AppIcon name="back" :size="20" />
        </Link>
        <PhotosSimBanner v-if="capabilities.isSimulation" compact />
      </div>

      <div class="photos-cover-caption">
        <div class="cover-badges">
          <span class="status-pill neutral">{{ photoEvent.city }}</span>
          <span class="status-pill ok">{{ statusLine }}</span>
        </div>
        <h1 class="cover-event-name">{{ photoEvent.name }}</h1>
        <div class="cover-date">{{ photoEvent.dateLabel }}</div>
      </div>
    </div>

    <div class="photos-event-body">
      <div v-if="redirectNotice" class="surface-card notice-box" role="status">
        <AppIcon name="alert" :size="18" class="notice-ico" />
        <span>{{ redirectNotice }}</span>
      </div>

      <PhotosSimBanner v-if="capabilities.isSimulation" />

      <section class="intro-copy">
        <h2 class="screen-title" data-page-heading tabindex="-1">Temukan foto larimu.</h2>
        <p class="lead-copy">
          Pakai selfie atau nomor BIB untuk mencari fotomu di event ini.
        </p>
      </section>

      <div class="method-actions">
        <Link
          v-if="capabilities.faceSearch.enabled"
          :href="`/photos/${photoEvent.slug}/selfie`"
          class="btn-primary method-btn"
        >
          <AppIcon name="camera" :size="20" />
          <span>Cari dengan selfie</span>
        </Link>

        <Link
          v-if="capabilities.bibSearch.enabled"
          :href="`/photos/${photoEvent.slug}/bib`"
          class="btn-secondary method-btn"
        >
          <AppIcon name="hash" :size="20" />
          <span>Masukkan nomor BIB</span>
        </Link>

        <button
          v-if="capabilities.allowBrowse"
          type="button"
          class="btn-ghost method-btn"
          :disabled="browseLoading"
          @click="openBrowseGallery"
        >
          <AppIcon name="grid" :size="19" />
          <span>{{ browseLoading ? 'Membuka galeri...' : 'Jelajahi galeri event' }}</span>
        </button>
      </div>

      <p v-if="browseError" class="field-error" role="alert">{{ browseError }}</p>

      <div class="surface-card privacy-summary">
        <div class="privacy-row">
          <AppIcon name="shield" :size="18" class="privacy-ico" />
          <div>
            <strong>Kontrol privasi pencarian</strong>
            <p class="meta-text">
              Pencarian dibatasi pada event ini saja. Foto baru diproses dengan persetujuanmu sebelum kamera aktif.
            </p>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.photos-event-page {
  padding-bottom: 36px;
}

.photos-cover-hero {
  position: relative;
  height: clamp(260px, 42dvh, 360px);
  overflow: hidden;
  background: var(--surface);
}

.photos-cover-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 24%;
  display: block;
}

.photos-cover-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    to bottom,
    rgba(9, 9, 12, 0.56) 0%,
    rgba(9, 9, 12, 0.2) 40%,
    rgba(9, 9, 12, 0.88) 84%,
    var(--canvas) 100%
  );
}

.photos-floating-top {
  position: absolute;
  top: max(14px, var(--safe-top));
  inset-inline: var(--gutter);
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.photos-cover-caption {
  position: absolute;
  left: var(--gutter);
  right: var(--gutter);
  bottom: 20px;
  z-index: 2;
  max-width: 720px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.cover-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.cover-event-name {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(24px, 5vw, 32px);
  font-weight: 800;
  line-height: 1.15;
  color: var(--ink);
}

.cover-date {
  font-size: 14px;
  color: var(--muted);
  font-weight: 600;
}

.photos-event-body {
  max-width: 720px;
  margin-inline: auto;
  padding: 18px var(--gutter) 0;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.notice-box {
  padding: 13px 16px;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  border-color: rgba(255, 209, 124, 0.35);
  font-size: 14px;
  color: var(--ink);
}

.notice-ico {
  color: var(--pending);
  flex-shrink: 0;
  margin-top: 2px;
}

.intro-copy {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.lead-copy {
  margin: 0;
  font-size: 16px;
  line-height: 1.5;
  color: var(--muted);
}

.method-actions {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.method-btn {
  width: 100%;
  justify-content: center;
}

@media (min-width: 640px) {
  .method-actions {
    flex-direction: row;
    flex-wrap: wrap;
  }

  .method-btn {
    width: auto;
    min-width: 220px;
  }
}

.privacy-summary {
  padding: 16px;
}

.privacy-row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
}

.privacy-row strong {
  display: block;
  margin-bottom: 4px;
  font-size: 15px;
}

.privacy-row p {
  margin: 0;
}

.privacy-ico {
  color: var(--success);
  flex-shrink: 0;
  margin-top: 2px;
}

.field-error {
  margin: 0;
  color: var(--danger);
  font-size: 14px;
}
</style>
