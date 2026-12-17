<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import { prefersReducedMotion } from '../composables/useGsapMotion';
import {
  createPhotosService,
  PhotosServiceError,
  type MockSelfieScenario,
  type PhotoEventDto,
  type PhotosCapabilities,
} from '../services/photos';
import { usePhotosSession } from '../services/photos/usePhotosSession';

const props = defineProps<{
  photoEvent: PhotoEventDto;
  capabilities: PhotosCapabilities;
}>();

const session = usePhotosSession();

const consentChecked = ref(false);
const cameraState = ref<'idle' | 'starting' | 'streaming' | 'denied' | 'captured'>('idle');
const cameraError = ref<string | null>(null);
const previewUrl = ref<string | null>(null);
const capturedFile = ref<File | null>(null);

const selectedScenario = ref<MockSelfieScenario>('participant-a');
const simulateSlowDelay = ref(false);
const simPanelOpen = ref(false);

const isSearching = ref(false);
const searchError = ref<string | null>(null);

const videoEl = ref<HTMLVideoElement | null>(null);
const canvasEl = ref<HTMLCanvasElement | null>(null);
const fileInputEl = ref<HTMLInputElement | null>(null);

let activeStream: MediaStream | null = null;
let activeAbort: AbortController | null = null;
let removeInertiaBefore: (() => void) | null = null;

const scenarioOptions: Array<{ value: MockSelfieScenario; label: string }> = [
  { value: 'participant-a', label: 'Peserta A (3 foto: p01, p03, p04)' },
  { value: 'participant-b', label: 'Peserta B (2 foto: p02, p03)' },
  { value: 'participant-c-empty', label: 'Peserta C (0 foto / hasil kosong)' },
  { value: 'no-face', label: 'Wajah tidak terdeteksi' },
  { value: 'multiple-faces', label: 'Lebih dari satu wajah' },
  { value: 'unavailable', label: 'Simulasi layanan gagal (503)' },
];

const consentDescription = computed(() =>
  props.capabilities.isSimulation
    ? 'Selfie hanya untuk pratinjau lokal di perangkat ini dan tidak dikirim ke server. Hasil menggunakan foto contoh.'
    : 'Selfie dipakai sekali untuk mencari foto di event ini, lalu dihapus otomatis setelah pencarian selesai.',
);

function stopCameraTracks() {
  if (activeStream) {
    for (const track of activeStream.getTracks()) {
      track.stop();
    }
    activeStream = null;
  }
  if (videoEl.value) {
    videoEl.value.srcObject = null;
  }
}

function revokePreview() {
  if (previewUrl.value) {
    URL.revokeObjectURL(previewUrl.value);
    previewUrl.value = null;
  }
}

function cancelInFlightSearch() {
  if (activeAbort) {
    activeAbort.abort();
    activeAbort = null;
  }
}

function handleVisibilityOrHide() {
  if (typeof document !== 'undefined' && document.hidden) {
    stopCameraTracks();
    if (cameraState.value === 'streaming' || cameraState.value === 'starting') {
      cameraState.value = 'idle';
    }
  }
}

onMounted(() => {
  session.ensureEventContext(props.photoEvent.slug);
  document.addEventListener('visibilitychange', handleVisibilityOrHide);
  window.addEventListener('pagehide', stopCameraTracks);
  removeInertiaBefore = router.on('before', () => {
    stopCameraTracks();
    cancelInFlightSearch();
  });
});

onBeforeUnmount(() => {
  document.removeEventListener('visibilitychange', handleVisibilityOrHide);
  window.removeEventListener('pagehide', stopCameraTracks);
  removeInertiaBefore?.();
  stopCameraTracks();
  cancelInFlightSearch();
  revokePreview();
});

async function startCamera() {
  cameraError.value = null;
  searchError.value = null;
  if (!consentChecked.value) {
    cameraError.value = 'Centang persetujuan privasi terlebih dahulu sebelum mengaktifkan kamera.';
    return;
  }
  if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getUserMedia) {
    cameraState.value = 'denied';
    cameraError.value = 'Kamera tidak tersedia di peramban ini. Pilih foto dari galeri atau cari pakai nomor BIB.';
    return;
  }

  cameraState.value = 'starting';
  try {
    const stream = await navigator.mediaDevices.getUserMedia({
      video: { facingMode: { ideal: 'user' } },
      audio: false,
    });
    activeStream = stream;
    cameraState.value = 'streaming';
    if (videoEl.value) {
      videoEl.value.srcObject = stream;
      await videoEl.value.play().catch(() => undefined);
    }
  } catch {
    stopCameraTracks();
    cameraState.value = 'denied';
    cameraError.value = 'Izin kamera ditolak atau kamera tidak tersedia. Kamu masih bisa memilih foto dari galeri atau mencari lewat nomor BIB.';
  }
}

function captureSelfie() {
  if (!videoEl.value || !canvasEl.value) return;
  const video = videoEl.value;
  const width = video.videoWidth || 720;
  const height = video.videoHeight || 960;

  const maxSide = 960;
  const ratio = Math.min(1, maxSide / Math.max(width, height));
  const outW = Math.round(width * ratio);
  const outH = Math.round(height * ratio);

  canvasEl.value.width = outW;
  canvasEl.value.height = outH;
  const ctx = canvasEl.value.getContext('2d');
  if (!ctx) return;

  ctx.drawImage(video, 0, 0, outW, outH);
  canvasEl.value.toBlob(
    (blob) => {
      stopCameraTracks();
      if (!blob) {
        cameraError.value = 'Gagal memproses tangkapan kamera. Coba ambil ulang.';
        cameraState.value = 'idle';
        return;
      }
      revokePreview();
      const file = new File([blob], 'selfie-preview.jpg', { type: 'image/jpeg' });
      capturedFile.value = file;
      previewUrl.value = URL.createObjectURL(file);
      cameraState.value = 'captured';
    },
    'image/jpeg',
    0.88,
  );
}

function openFilePicker() {
  cameraError.value = null;
  searchError.value = null;
  if (!consentChecked.value) {
    cameraError.value = 'Centang persetujuan privasi terlebih dahulu sebelum memilih foto.';
    return;
  }
  fileInputEl.value?.click();
}

function handleFileSelected(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;

  if (!props.capabilities.faceSearch.allowedMime.includes(file.type)) {
    cameraError.value = 'Format gambar harus JPG, PNG, atau WebP.';
    return;
  }
  if (file.size > props.capabilities.faceSearch.maxFileBytes) {
    cameraError.value = 'Ukuran gambar melebihi batas 5 MB.';
    return;
  }

  stopCameraTracks();
  revokePreview();
  capturedFile.value = file;
  previewUrl.value = URL.createObjectURL(file);
  cameraState.value = 'captured';
}

function retakePhoto() {
  searchError.value = null;
  cameraError.value = null;
  capturedFile.value = null;
  revokePreview();
  cameraState.value = 'idle';
}

async function submitSearch() {
  searchError.value = null;
  if (!consentChecked.value) {
    searchError.value = 'Centang persetujuan privasi terlebih dahulu.';
    return;
  }
  if (!capturedFile.value) {
    searchError.value = 'Ambil selfie atau pilih foto dari galeri terlebih dahulu.';
    return;
  }
  if (isSearching.value) return;

  cancelInFlightSearch();
  const controller = new AbortController();
  activeAbort = controller;
  isSearching.value = true;

  try {
    const service = createPhotosService(props.capabilities);
    const delayMs = simulateSlowDelay.value ? 1800 : 480;
    const response = await service.searchByFace(props.photoEvent.slug, {
      file: capturedFile.value,
      consent: consentChecked.value,
      scenario: selectedScenario.value,
      delayMs,
      signal: controller.signal,
    });
    if (controller.signal.aborted) return;

    session.setSearchResult(props.photoEvent.slug, response);
    router.visit(`/photos/${props.photoEvent.slug}/results`);
  } catch (err) {
    if (err instanceof PhotosServiceError && err.code === 'ABORTED') {
      searchError.value = 'Pencarian dibatalkan.';
    } else if (err instanceof PhotosServiceError) {
      searchError.value = err.message;
    } else {
      searchError.value = 'Terjadi kendala saat mencari foto.';
    }
  } finally {
    if (activeAbort === controller) {
      activeAbort = null;
    }
    isSearching.value = false;
  }
}
</script>

<template>
  <div class="selfie-page">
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

    <div class="selfie-shell">
      <section class="selfie-intro">
        <h1 class="screen-title" data-page-heading tabindex="-1">Cari dengan selfie</h1>
        <p class="meta-text intro-desc">{{ consentDescription }}</p>
      </section>

      <label class="surface-card consent-box">
        <input v-model="consentChecked" type="checkbox" class="consent-check" />
        <span class="consent-label">
          Saya setuju menggunakan selfie untuk pencarian foto di event <strong>{{ photoEvent.name }}</strong> ini saja.
        </span>
      </label>

      <div class="surface-card viewfinder-frame" :class="{ 'is-scanning': isSearching }">
        <div v-if="cameraState === 'streaming'" class="stream-stage">
          <video ref="videoEl" autoplay playsinline muted class="live-video"></video>
          <div class="oval-guide" aria-hidden="true"></div>
          <div class="guide-hint">Posisikan satu wajah menghadap lurus ke bingkai.</div>
        </div>

        <div v-else-if="cameraState === 'captured' && previewUrl" class="preview-stage">
          <img :src="previewUrl" alt="Pratinjau selfie lokal" class="preview-img" />
          <div
            v-if="isSearching"
            class="scan-overlay"
            :class="{ 'is-reduced': prefersReducedMotion() }"
            role="status"
            aria-live="polite"
          >
            <div class="scan-beam" aria-hidden="true"></div>
            <div class="scan-status-pill">Mencari fotomu...</div>
          </div>
        </div>

        <div v-else class="idle-stage">
          <div class="idle-oval" aria-hidden="true">
            <AppIcon name="camera" :size="36" />
          </div>
          <p v-if="cameraState === 'denied'" class="idle-title">Kamera belum tersedia</p>
          <p v-else-if="cameraState === 'starting'" class="idle-title">Menyiapkan kamera depan...</p>
          <p v-else class="idle-title">Siap saat kamu siap</p>
          <p class="meta-text idle-sub">
            {{
              cameraState === 'denied'
                ? 'Pilih foto wajah jelas dari galeri perangkat atau beralih ke nomor BIB.'
                : 'Pastikan wajah tidak tertutup topi atau kacamata hitam bila memungkinkan.'
            }}
          </p>
        </div>

        <canvas ref="canvasEl" class="hidden-canvas" aria-hidden="true"></canvas>
        <input
          ref="fileInputEl"
          type="file"
          accept="image/jpeg,image/png,image/webp"
          class="hidden-file"
          @change="handleFileSelected"
        />
      </div>

      <p v-if="cameraError" class="field-error" role="alert">{{ cameraError }}</p>
      <p v-if="searchError" class="field-error" role="alert">{{ searchError }}</p>

      <div class="action-controls">
        <template v-if="cameraState === 'streaming'">
          <button type="button" class="btn-primary ctrl-btn" @click="captureSelfie">
            <AppIcon name="camera" :size="19" />
            <span>Ambil foto</span>
          </button>
          <button type="button" class="btn-secondary ctrl-btn" @click="stopCameraTracks(); cameraState = 'idle'">
            Tutup kamera
          </button>
        </template>

        <template v-else-if="cameraState === 'captured'">
          <button
            v-if="!isSearching"
            type="button"
            class="btn-primary ctrl-btn"
            @click="submitSearch"
          >
            <AppIcon name="search" :size="19" />
            <span>Cari foto saya</span>
          </button>
          <button
            v-else
            type="button"
            class="btn-secondary ctrl-btn"
            @click="cancelInFlightSearch"
          >
            Batalkan
          </button>
          <button type="button" class="btn-secondary ctrl-btn" :disabled="isSearching" @click="retakePhoto">
            Ambil ulang
          </button>
        </template>

        <template v-else>
          <button type="button" class="btn-primary ctrl-btn" @click="startCamera">
            <AppIcon name="camera" :size="19" />
            <span>Aktifkan kamera</span>
          </button>
          <button type="button" class="btn-secondary ctrl-btn" @click="openFilePicker">
            <AppIcon name="image" :size="19" />
            <span>Pilih dari galeri</span>
          </button>
        </template>
      </div>

      <div class="alt-bib-row">
        <span class="meta-text">Tidak ingin pakai kamera?</span>
        <Link :href="`/photos/${photoEvent.slug}/bib`" class="alt-bib-link">
          Cari pakai nomor BIB
        </Link>
      </div>

      <section v-if="capabilities.isSimulation" class="surface-card sim-controls">
        <button
          type="button"
          class="sim-toggle-head"
          :aria-expanded="simPanelOpen"
          @click="simPanelOpen = !simPanelOpen"
        >
          <div>
            <strong>Kontrol Skenario Simulasi (Demo 6A)</strong>
            <div class="meta-text">Atur respons contoh tanpa mengubah UI utama.</div>
          </div>
          <AppIcon :name="simPanelOpen ? 'chevron-down' : 'chevron-right'" :size="18" />
        </button>

        <div v-show="simPanelOpen" class="sim-controls-body">
          <label class="sim-field">
            <span class="meta-text">Skenario hasil</span>
            <select v-model="selectedScenario" class="field-input">
              <option v-for="opt in scenarioOptions" :key="opt.value" :value="opt.value">
                {{ opt.label }}
              </option>
            </select>
          </label>

          <label class="sim-delay-check">
            <input v-model="simulateSlowDelay" type="checkbox" />
            <span>Simulasi proses lambat (1,8 detik) untuk uji tombol Batalkan</span>
          </label>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.selfie-page {
  padding: 12px var(--gutter) 40px;
}

.compact-bar {
  max-width: 640px;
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

.selfie-shell {
  max-width: 640px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.selfie-intro {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.intro-desc {
  margin: 0;
}

.consent-box {
  padding: 14px 16px;
  display: flex;
  align-items: flex-start;
  gap: 12px;
  cursor: pointer;
}

.consent-check {
  width: 20px;
  height: 20px;
  margin-top: 2px;
  accent-color: var(--accent);
  flex-shrink: 0;
}

.consent-label {
  font-size: 14px;
  line-height: 1.45;
  color: var(--ink);
}

.viewfinder-frame {
  position: relative;
  overflow: hidden;
  aspect-ratio: 4 / 5;
  max-height: 440px;
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: #101015;
}

.stream-stage,
.preview-stage {
  position: relative;
  width: 100%;
  height: 100%;
}

.live-video {
  width: 100%;
  height: 100%;
  object-fit: cover;
  transform: scaleX(-1);
}

.preview-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.oval-guide {
  position: absolute;
  inset: 14% 22% 20%;
  border: 2px dashed rgba(250, 250, 252, 0.72);
  border-radius: 50% / 44%;
  pointer-events: none;
}

.guide-hint {
  position: absolute;
  left: 16px;
  right: 16px;
  bottom: 14px;
  text-align: center;
  padding: 6px 12px;
  border-radius: var(--radius-pill);
  background: rgba(9, 9, 12, 0.72);
  font-size: 13px;
  color: var(--ink);
}

.scan-overlay {
  position: absolute;
  inset: 0;
  background: rgba(9, 9, 12, 0.45);
  display: grid;
  place-items: center;
}

.scan-beam {
  position: absolute;
  inset-inline: 0;
  height: 2px;
  background: var(--accent);
  box-shadow: 0 0 18px var(--accent);
  animation: scan-sweep 1.3s ease-in-out infinite alternate;
}

.scan-overlay.is-reduced .scan-beam {
  display: none;
}

@keyframes scan-sweep {
  from {
    top: 12%;
  }
  to {
    top: 86%;
  }
}

.scan-status-pill {
  position: relative;
  z-index: 1;
  padding: 10px 18px;
  border-radius: var(--radius-pill);
  background: rgba(9, 9, 12, 0.86);
  border: 1px solid var(--border-strong);
  font-weight: 700;
  font-size: 14px;
  color: var(--ink);
}

.idle-stage {
  padding: 24px;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
}

.idle-oval {
  width: 96px;
  height: 118px;
  border-radius: 50% / 44%;
  border: 2px dashed var(--border-strong);
  display: grid;
  place-items: center;
  color: var(--muted);
  margin-bottom: 4px;
}

.idle-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 700;
}

.idle-sub {
  margin: 0;
  max-width: 300px;
}

.hidden-canvas,
.hidden-file {
  display: none;
}

.field-error {
  margin: 0;
  padding: 11px 14px;
  border-radius: var(--radius-input);
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 14px;
  line-height: 1.45;
}

.action-controls {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.ctrl-btn {
  width: 100%;
}

@media (min-width: 540px) {
  .action-controls {
    flex-direction: row;
  }
}

.alt-bib-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
  padding-top: 4px;
}

.alt-bib-link {
  color: var(--ink);
  font-weight: 700;
  font-size: 14px;
  text-underline-offset: 4px;
}

.sim-controls {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  border-color: rgba(255, 209, 124, 0.25);
}

.sim-toggle-head {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  background: transparent;
  border: none;
  padding: 0;
  text-align: left;
  cursor: pointer;
}

.sim-toggle-head strong {
  font-size: 14px;
  color: var(--pending);
}

.sim-controls-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
}

.sim-field {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.sim-delay-check {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 14px;
  color: var(--muted);
  cursor: pointer;
}
</style>
