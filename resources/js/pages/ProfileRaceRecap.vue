<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import {
  formatDistanceLabelFromMeters,
  formatDuration,
  formatPace,
  getAuthorizedPhotos,
  parseCivilResultDate,
} from '../services/journey/aggregation';
import { renderPosterPng } from '../services/journey/posterRenderer';
import {
  getJourneyRevisionTick,
  loadRecapCoverOverrides,
  resolveActiveJourneyContext,
  setPendingBannerDraft,
  setRecapCoverOverride,
} from '../services/journey/posterStore';
import type { MediaAssetRecord, PosterThemeKey } from '../services/journey/types';
import type { SharedPageProps } from '../types';

const props = defineProps<{
  resultId: string;
  demoEnabled: boolean;
}>();

const page = usePage<SharedPageProps>();

const context = computed(() => {
  void getJourneyRevisionTick();
  return resolveActiveJourneyContext({
    authUser: page.props.auth.user,
    demoEnabled: props.demoEnabled,
  });
});

const resultRecord = computed(() =>
  context.value.results.find((r) => r.id === props.resultId) ?? null,
);

const photos = computed(() => {
  if (!resultRecord.value) return [];
  return getAuthorizedPhotos(
    context.value.mediaRegistry,
    context.value.identity.ownerId,
    resultRecord.value.photoIds,
  );
});

const recapCoverAsset = computed<MediaAssetRecord | null>(() => {
  void getJourneyRevisionTick();
  const overrides = loadRecapCoverOverrides(context.value.identity.ownerId);
  const overrideId = overrides[props.resultId];
  if (overrideId) {
    const match = photos.value.find((p) => p.id === overrideId);
    if (match) return match;
  }
  return photos.value[0] ?? null;
});

const viewerOpen = ref(false);
const selectedMedia = ref<MediaAssetRecord | null>(null);
const coverNotice = ref<string | null>(null);

const finishCardOpen = ref(false);
const exportTheme = ref<PosterThemeKey>('asphalt');
const showNameOnCard = ref(true);
const showTimeOnCard = ref(true);
const showLocationOnCard = ref(true);
const cardGenerating = ref(false);
const generatedCardUrl = ref<string | null>(null);
const generatedUsedPhoto = ref(false);

function openPhotoViewer(media: MediaAssetRecord) {
  selectedMedia.value = media;
  viewerOpen.value = true;
}

function useSelectedAsProfileBanner() {
  if (!selectedMedia.value || !resultRecord.value) return;
  setPendingBannerDraft({
    assetId: selectedMedia.value.id,
    returnTo: `/profile/journey/races/${encodeURIComponent(resultRecord.value.id)}`,
    sourceResultId: resultRecord.value.id,
  });
  viewerOpen.value = false;
  router.visit('/profile/appearance');
}

function setAsRecapCover() {
  if (!selectedMedia.value || !resultRecord.value) return;
  setRecapCoverOverride(
    context.value.identity.ownerId,
    resultRecord.value.id,
    selectedMedia.value.id,
  );
  coverNotice.value = 'Sampul Race Recap diperbarui (banner Profil tidak berubah).';
  viewerOpen.value = false;
}

async function generateFinishPoster() {
  if (!resultRecord.value) return;
  cardGenerating.value = true;
  const r = resultRecord.value;
  const cover = recapCoverAsset.value;
  const distLabel = formatDistanceLabelFromMeters(r.distanceM);

  try {
    const res = await renderPosterPng({
      title: r.name,
      subtitle: `${r.name} · Finisher`,
      statPrimary: r.netSeconds ? formatDuration(r.netSeconds) : distLabel,
      statSecondary: `${distLabel} · Pace ${formatPace(r.netSeconds, r.distanceM)}`,
      footerLine: parseCivilResultDate(r.date).fullDate,
      runnerName: context.value.identity.displayName,
      cityLine: r.city,
      timeLine: r.netSeconds ? `Waktu ${formatDuration(r.netSeconds)}` : '',
      theme: exportTheme.value,
      photoUrl: cover?.url ?? null,
      photoExportAllowed: Boolean(cover?.exportAllowed),
      showName: showNameOnCard.value,
      showTime: showTimeOnCard.value,
      showLocation: showLocationOnCard.value,
      isDemoData: context.value.isDemoData,
      filename: `melaju-recap-${r.id}.png`,
    });
    generatedCardUrl.value = res.dataUrl;
    generatedUsedPhoto.value = res.usedPhoto;
  } finally {
    cardGenerating.value = false;
  }
}

function openFinishPosterModal() {
  finishCardOpen.value = true;
  void generateFinishPoster();
}

function downloadFinishPoster() {
  if (!generatedCardUrl.value || !resultRecord.value) return;
  const a = document.createElement('a');
  a.href = generatedCardUrl.value;
  a.download = `melaju-recap-${resultRecord.value.id}.png`;
  document.body.appendChild(a);
  a.click();
  a.remove();
}
</script>

<template>
  <div class="recap-page">
    <header class="recap-topbar">
      <Link href="/profile/journey" class="icon-btn top-back" aria-label="Kembali ke perjalanan">
        <AppIcon name="back" :size="20" />
      </Link>
      <h1 class="topbar-title" data-page-heading tabindex="-1">Race Recap</h1>
      <span v-if="context.isDemoData" class="status-pill pending">Data contoh</span>
      <span v-else class="top-spacer"></span>
    </header>

    <div v-if="!resultRecord" class="surface-card empty-box">
      <h2>Catatan lomba tidak ditemukan</h2>
      <p class="meta-text">Data tidak tersedia untuk sesi aktif ini.</p>
      <Link href="/profile/journey" class="btn-secondary">Kembali ke Perjalanan</Link>
    </div>

    <template v-else>
      <div class="recap-hero surface-card">
        <img
          v-if="recapCoverAsset"
          :src="recapCoverAsset.url"
          :alt="recapCoverAsset.title"
          class="recap-hero-img"
        />
        <div class="recap-hero-scrim" aria-hidden="true"></div>
        <div class="recap-hero-body">
          <div class="recap-badges">
            <span class="status-pill neutral">
              {{ resultRecord.source === 'official' ? 'Resmi' : 'Demo' }}
            </span>
            <span class="status-pill neutral">
              {{ formatDistanceLabelFromMeters(resultRecord.distanceM) }}
            </span>
          </div>
          <h2 class="recap-title">{{ resultRecord.name }}</h2>
          <p class="recap-meta">
            {{ parseCivilResultDate(resultRecord.date).fullDate }} &middot; {{ resultRecord.city }}
          </p>
        </div>
      </div>

      <div v-if="coverNotice" class="surface-card notice-strip" role="status">
        <AppIcon name="check" :size="17" class="ok-ico" />
        <span>{{ coverNotice }}</span>
      </div>

      <section v-if="resultRecord.state === 'finished'" class="recap-stats-grid">
        <div class="surface-card primary-time-card">
          <span class="meta-text">Waktu finis</span>
          <strong class="time-big tabular-nums">
            {{ resultRecord.netSeconds ? formatDuration(resultRecord.netSeconds) : formatDistanceLabelFromMeters(resultRecord.distanceM) }}
          </strong>
        </div>

        <div class="mini-metrics-row">
          <div class="surface-card mini-box">
            <span class="meta-text">Jarak</span>
            <strong class="tabular-nums">{{ formatDistanceLabelFromMeters(resultRecord.distanceM) }}</strong>
          </div>
          <div class="surface-card mini-box">
            <span class="meta-text">Pace rata-rata</span>
            <strong class="tabular-nums">{{ formatPace(resultRecord.netSeconds, resultRecord.distanceM) }}</strong>
          </div>
        </div>

        <div v-if="resultRecord.medalName" class="surface-card medal-strip">
          <AppIcon name="trophy" :size="24" class="gold-ico" />
          <div>
            <strong>{{ resultRecord.medalName }}</strong>
            <div class="meta-text">Tercatat pada koleksi finisher</div>
          </div>
        </div>

        <button type="button" class="btn-primary full-btn" @click="openFinishPosterModal">
          Buat kartu finis
        </button>
      </section>

      <section v-else class="surface-card upcoming-card">
        <span class="status-pill pending">Terdaftar</span>
        <h3>Menunggu hari lomba</h3>
        <p class="meta-text">
          Lomba ini berstatus terdaftar sehingga belum tercatat sebagai finis atau masuk ke Rewind tahunan.
        </p>
        <Link href="/tiket" class="btn-secondary">Lihat tiket saya</Link>
      </section>

      <section v-if="resultRecord.state === 'finished'" class="gallery-section">
        <div class="sec-head">
          <h3 class="sec-title">Kenangan terkonfirmasi</h3>
          <span class="meta-text">{{ photos.length }} foto</span>
        </div>

        <div v-if="photos.length > 0" class="recap-gallery-grid">
          <button
            v-for="photo in photos"
            :key="photo.id"
            type="button"
            class="gallery-tile"
            @click="openPhotoViewer(photo)"
          >
            <img :src="photo.url" :alt="photo.title" loading="lazy" />
          </button>
        </div>
        <div v-else class="surface-card empty-box">
          <p class="meta-text">Belum ada foto yang dikonfirmasi pengguna untuk lomba ini.</p>
        </div>
      </section>
    </template>

    <ShellModal
      :open="viewerOpen"
      :title="selectedMedia?.eventName || 'Foto lomba'"
      @close="viewerOpen = false"
    >
      <div v-if="selectedMedia" class="modal-stack">
        <div class="viewer-img-wrap">
          <img :src="selectedMedia.url" :alt="selectedMedia.title" class="viewer-img" />
        </div>
        <p class="meta-text">{{ selectedMedia.title }}</p>
        <p v-if="!selectedMedia.exportAllowed" class="meta-text priv-note">
          Foto ini berizin tampil privat di aplikasi, namun dinonaktifkan untuk ekspor publik.
        </p>
        <button type="button" class="btn-primary full-btn" @click="useSelectedAsProfileBanner">
          Gunakan sebagai banner
        </button>
        <button type="button" class="btn-secondary full-btn" @click="setAsRecapCover">
          Jadikan sampul recap
        </button>
      </div>
    </ShellModal>

    <ShellModal :open="finishCardOpen" title="Kartu finis privat" @close="finishCardOpen = false">
      <div class="modal-stack">
        <p class="meta-text">
          Kartu ekspor menghilangkan QR, BIB, email, nomor telepon, dan data tiket.
        </p>

        <div v-if="generatedCardUrl" class="poster-preview-wrap">
          <img :src="generatedCardUrl" alt="Pratinjau kartu finis" class="poster-preview-img" />
        </div>

        <p v-if="recapCoverAsset && !recapCoverAsset.exportAllowed && !generatedUsedPhoto" class="meta-text priv-note">
          Foto acara bersifat privat sehingga kartu finis dibuat dengan versi tipografi aman.
        </p>

        <div class="toggle-group">
          <label class="toggle-check">
            <input v-model="showNameOnCard" type="checkbox" @change="generateFinishPoster" />
            <span>Tampilkan nama pelari</span>
          </label>
          <label class="toggle-check">
            <input v-model="showTimeOnCard" type="checkbox" @change="generateFinishPoster" />
            <span>Tampilkan waktu finis</span>
          </label>
          <label class="toggle-check">
            <input v-model="showLocationOnCard" type="checkbox" @change="generateFinishPoster" />
            <span>Tampilkan kota</span>
          </label>
        </div>

        <button
          type="button"
          class="btn-primary full-btn"
          :disabled="cardGenerating || !generatedCardUrl"
          @click="downloadFinishPoster"
        >
          <AppIcon name="download" :size="18" />
          <span>{{ cardGenerating ? 'Menyiapkan PNG...' : 'Unduh PNG (1080 x 1920)' }}</span>
        </button>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.recap-page {
  max-width: 780px;
  margin: 0 auto;
  padding: calc(10px + var(--safe-top)) var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.recap-topbar {
  min-height: 52px;
  display: grid;
  grid-template-columns: 48px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
}

.top-back {
  min-width: 44px;
  min-height: 44px;
}

.topbar-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
}

.top-spacer {
  width: 44px;
}

.recap-hero {
  position: relative;
  min-height: 240px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  padding: 20px;
  background: linear-gradient(155deg, #272235, #141418);
}

.recap-hero-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.recap-hero-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(9, 9, 12, 0.2) 0%, rgba(9, 9, 12, 0.92) 100%);
}

.recap-hero-body {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.recap-badges {
  display: flex;
  gap: 6px;
}

.recap-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(24px, 6vw, 32px);
  font-weight: 800;
}

.recap-meta {
  margin: 0;
  color: var(--muted);
  font-size: 14px;
}

.notice-strip {
  padding: 12px 16px;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  border-color: rgba(112, 230, 172, 0.35);
}

.ok-ico {
  color: var(--success);
}

.recap-stats-grid {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.primary-time-card {
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.time-big {
  font-family: var(--font-display);
  font-size: 44px;
  line-height: 1.05;
  font-weight: 800;
}

.mini-metrics-row {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.mini-box {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.mini-box strong {
  font-family: var(--font-display);
  font-size: 22px;
  font-weight: 800;
}

.medal-strip {
  padding: 16px;
  display: flex;
  align-items: center;
  gap: 12px;
}

.gold-ico {
  color: var(--pending);
}

.upcoming-card,
.empty-box {
  padding: 22px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.upcoming-card h3,
.upcoming-card p,
.empty-box h2,
.empty-box p {
  margin: 0;
}

.gallery-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.sec-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 700;
}

.recap-gallery-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

.gallery-tile {
  padding: 0;
  aspect-ratio: 4 / 5;
  border-radius: 18px;
  overflow: hidden;
  border: 1px solid var(--border);
  background: var(--surface);
  cursor: pointer;
}

.gallery-tile img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.modal-stack {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.modal-stack p {
  margin: 0;
}

.viewer-img-wrap {
  border-radius: 16px;
  overflow: hidden;
  background: #0d0d12;
  max-height: 320px;
}

.viewer-img {
  width: 100%;
  max-height: 320px;
  object-fit: contain;
  display: block;
}

.priv-note {
  color: var(--pending);
  font-size: 13px;
}

.poster-preview-wrap {
  display: flex;
  justify-content: center;
  background: #0d0d12;
  padding: 10px;
  border-radius: 16px;
}

.poster-preview-img {
  width: min(100%, 220px);
  aspect-ratio: 9 / 16;
  border-radius: 12px;
  object-fit: cover;
}

.toggle-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.toggle-check {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 14px;
}

.full-btn {
  width: 100%;
}
</style>
