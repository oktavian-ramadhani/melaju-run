<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import {
  createPhotosService,
  PhotosServiceError,
  type PhotoDetailResponse,
  type PhotoEventDto,
  type PhotoReportPayload,
  type PhotosCapabilities,
} from '../services/photos';

const props = defineProps<{
  photoEvent: PhotoEventDto;
  capabilities: PhotosCapabilities;
  photoId: string;
}>();

const loading = ref(true);
const loadError = ref<string | null>(null);
const detail = ref<PhotoDetailResponse | null>(null);

const downloadLoading = ref(false);
const downloadNotice = ref<string | null>(null);

const reportModalOpen = ref(false);
const reportReason = ref<PhotoReportPayload['reason']>('not_me');
const reportNote = ref('');
const reportSubmitting = ref(false);
const reportResultMsg = ref<string | null>(null);
const reportErrorMsg = ref<string | null>(null);

let activeAbort: AbortController | null = null;

function cancelActive() {
  if (activeAbort) {
    activeAbort.abort();
    activeAbort = null;
  }
}

async function fetchDetail() {
  loading.value = true;
  loadError.value = null;
  cancelActive();
  const controller = new AbortController();
  activeAbort = controller;

  try {
    const service = createPhotosService(props.capabilities);
    const data = await service.getPhotoDetail(
      props.photoEvent.slug,
      props.photoId,
      controller.signal,
    );
    if (!controller.signal.aborted) {
      detail.value = data;
    }
  } catch (err) {
    if (err instanceof PhotosServiceError && err.code === 'ABORTED') return;
    loadError.value =
      err instanceof PhotosServiceError
        ? err.message
        : 'Foto tidak ditemukan atau tidak tersedia untuk event ini.';
  } finally {
    if (activeAbort === controller) {
      activeAbort = null;
    }
    loading.value = false;
  }
}

onMounted(() => {
  void fetchDetail();
});

onBeforeUnmount(() => {
  cancelActive();
});

function goBackToResults() {
  if (typeof window !== 'undefined' && window.history.length > 1) {
    const refUrl = document.referrer || '';
    if (!refUrl || refUrl.includes(window.location.host)) {
      window.history.back();
      return;
    }
  }
  router.visit(`/photos/${props.photoEvent.slug}/results`);
}

async function handleDownload() {
  if (!detail.value || downloadLoading.value) return;
  downloadLoading.value = true;
  downloadNotice.value = null;

  try {
    const service = createPhotosService(props.capabilities);
    const res = await service.getDownload(props.photoEvent.slug, detail.value.photoId);
    const anchor = document.createElement('a');
    anchor.href = res.downloadUrl;
    anchor.download = res.filename;
    anchor.rel = 'noopener';
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    downloadNotice.value = `Mengunduh ${res.filename}`;
  } catch (err) {
    downloadNotice.value =
      err instanceof PhotosServiceError ? err.message : 'Unduhan gagal dimulai.';
  } finally {
    downloadLoading.value = false;
  }
}

function openReportModal() {
  reportErrorMsg.value = null;
  reportModalOpen.value = true;
}

async function submitReport() {
  if (!detail.value || reportSubmitting.value) return;
  reportSubmitting.value = true;
  reportErrorMsg.value = null;

  try {
    const service = createPhotosService(props.capabilities);
    const res = await service.reportPhoto(props.photoEvent.slug, detail.value.photoId, {
      reason: reportReason.value,
      note: reportNote.value.trim() || undefined,
    });
    reportResultMsg.value = res.message;
    reportModalOpen.value = false;
    reportNote.value = '';
  } catch (err) {
    reportErrorMsg.value =
      err instanceof PhotosServiceError ? err.message : 'Gagal mengirim laporan.';
  } finally {
    reportSubmitting.value = false;
  }
}
</script>

<template>
  <div class="detail-photo-page">
    <header class="compact-bar">
      <button type="button" class="icon-btn" aria-label="Kembali ke hasil" @click="goBackToResults">
        <AppIcon name="back" :size="20" />
      </button>
      <div class="bar-event-title">{{ photoEvent.name }}</div>
      <PhotosSimBanner v-if="capabilities.isSimulation" compact />
    </header>

    <div class="detail-shell">
      <div v-if="loading" class="surface-card state-box">
        <p class="meta-text">Memuat detail foto...</p>
      </div>

      <div v-else-if="loadError || !detail" class="surface-card state-box" role="alert">
        <AppIcon name="alert" :size="30" class="err-ico" />
        <h1 class="screen-title" data-page-heading tabindex="-1">Foto tidak tersedia</h1>
        <p class="meta-text">{{ loadError || 'Foto tidak ditemukan pada event ini.' }}</p>
        <Link :href="`/photos/${photoEvent.slug}`" class="btn-secondary">
          Kembali ke halaman event
        </Link>
      </div>

      <template v-else>
        <PhotosSimBanner v-if="capabilities.isSimulation" />

        <div class="surface-card full-stage">
          <img
            :src="detail.fullUrl"
            :alt="`Foto ${detail.eventName} oleh ${detail.photographer}`"
            class="full-photo"
          />
        </div>

        <div v-if="downloadNotice" class="surface-card notice-box" role="status">
          <AppIcon name="check" :size="18" class="ok-ico" />
          <span>{{ downloadNotice }}</span>
        </div>

        <div v-if="reportResultMsg" class="surface-card notice-box" role="status">
          <AppIcon name="check" :size="18" class="ok-ico" />
          <span>{{ reportResultMsg }}</span>
        </div>

        <div class="action-bar">
          <button
            v-if="capabilities.allowDownload && detail.canDownload"
            type="button"
            class="btn-primary action-btn"
            :disabled="downloadLoading"
            @click="handleDownload"
          >
            <AppIcon name="download" :size="19" />
            <span>{{ downloadLoading ? 'Menyiapkan berkas...' : 'Unduh foto' }}</span>
          </button>

          <button type="button" class="btn-secondary action-btn" @click="openReportModal">
            <AppIcon name="flag" :size="18" />
            <span>Laporkan foto</span>
          </button>
        </div>

        <section class="surface-card credit-card">
          <h1 class="credit-title" data-page-heading tabindex="-1">
            {{ detail.eventName }} · {{ detail.photoId.toUpperCase() }}
          </h1>
          <div class="credit-row">
            <strong>Fotografer</strong>
            <span>{{ detail.photographer }}</span>
          </div>
          <div class="credit-row">
            <strong>Lokasi &amp; waktu</strong>
            <span>{{ detail.locationLabel }} · {{ detail.capturedAtLabel }}</span>
          </div>
          <div v-if="detail.matchedBibs.length > 0" class="credit-row">
            <strong>BIB terindeks</strong>
            <span class="tabular-nums">{{ detail.matchedBibs.join(', ') }}</span>
          </div>
          <div class="credit-row">
            <strong>Hak unduh</strong>
            <span>{{ detail.licenseNote }}</span>
          </div>
        </section>
      </template>
    </div>

    <ShellModal
      :open="reportModalOpen"
      title="Laporkan foto"
      @close="reportModalOpen = false"
    >
      <form class="report-form" @submit.prevent="submitReport">
        <p class="meta-text">
          Bantu panitia menjaga kesesuaian galeri. Laporan tidak mengirim gambar selfie.
        </p>

        <div class="reason-list" role="radiogroup" aria-label="Alasan laporan">
          <label class="reason-item">
            <input v-model="reportReason" type="radio" value="not_me" />
            <span>Bukan saya di foto ini</span>
          </label>
          <label class="reason-item">
            <input v-model="reportReason" type="radio" value="wrong_bib" />
            <span>Nomor BIB tidak cocok</span>
          </label>
          <label class="reason-item">
            <input v-model="reportReason" type="radio" value="blurry_or_damaged" />
            <span>Foto buram atau terpotong parah</span>
          </label>
          <label class="reason-item">
            <input v-model="reportReason" type="radio" value="privacy_removal" />
            <span>Minta turunkan foto atas alasan privasi</span>
          </label>
        </div>

        <label class="note-field">
          <span class="field-label">Catatan singkat (opsional)</span>
          <textarea
            v-model="reportNote"
            rows="3"
            maxlength="240"
            placeholder="Tambahkan keterangan bila perlu..."
            class="field-input"
          ></textarea>
        </label>

        <p v-if="reportErrorMsg" class="field-error" role="alert">{{ reportErrorMsg }}</p>

        <button type="submit" class="btn-primary submit-report-btn" :disabled="reportSubmitting">
          {{ reportSubmitting ? 'Mengirim laporan...' : 'Kirim laporan' }}
        </button>
      </form>
    </ShellModal>
  </div>
</template>

<style scoped>
.detail-photo-page {
  padding: 12px var(--gutter) 44px;
}

.compact-bar {
  max-width: 840px;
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

.detail-shell {
  max-width: 840px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.state-box {
  padding: 36px 24px;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
}

.err-ico {
  color: var(--danger);
}

.full-stage {
  overflow: hidden;
  background: #0d0d12;
  display: flex;
  justify-content: center;
  align-items: center;
  padding: 8px;
}

.full-photo {
  width: 100%;
  max-height: 70dvh;
  object-fit: contain;
  border-radius: 14px;
  display: block;
}

.notice-box {
  padding: 12px 16px;
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 14px;
}

.ok-ico {
  color: var(--success);
  flex-shrink: 0;
}

.action-bar {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.action-btn {
  width: 100%;
}

@media (min-width: 540px) {
  .action-bar {
    flex-direction: row;
  }
}

.credit-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.credit-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
  color: var(--ink);
}

.credit-row {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: 14px;
}

.credit-row strong {
  color: var(--muted);
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.credit-row span {
  color: var(--ink);
}

.report-form {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.report-form p {
  margin: 0;
}

.reason-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.reason-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 11px 14px;
  border-radius: var(--radius-input);
  background: var(--raised);
  border: 1px solid var(--border);
  cursor: pointer;
  font-size: 14px;
}

.reason-item input {
  width: 18px;
  height: 18px;
  accent-color: var(--accent);
}

.note-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: 14px;
  font-weight: 600;
}

.field-error {
  margin: 0;
  color: var(--danger);
  font-size: 14px;
}

.submit-report-btn {
  width: 100%;
}
</style>
