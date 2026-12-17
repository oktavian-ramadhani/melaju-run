<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { router, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import { prefersReducedMotion } from '../composables/useGsapMotion';
import {
  aggregateJourney,
  buildRewindChapters,
  getAuthorizedPhotos,
} from '../services/journey/aggregation';
import { POSTER_THEMES } from '../services/journey/demoFixture';
import { renderPosterPng } from '../services/journey/posterRenderer';
import {
  getJourneyRevisionTick,
  resolveActiveJourneyContext,
} from '../services/journey/posterStore';
import type { PosterThemeKey } from '../services/journey/types';
import type { SharedPageProps } from '../types';

const props = defineProps<{
  year: string;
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

const summary = computed(() =>
  aggregateJourney(
    context.value.results,
    context.value.mediaRegistry,
    context.value.identity.ownerId,
    { yearFilter: props.year },
  ),
);

const chapters = computed(() =>
  buildRewindChapters(
    summary.value,
    context.value.mediaRegistry,
    context.value.identity.ownerId,
    context.value.identity.displayName,
    props.year,
  ),
);

const activeIdx = ref(0);
const isPlaying = ref(false);
const hasStarted = ref(false);
const chapterProgress = ref(0);
const holdPausedWasPlaying = ref(false);
const suppressNextTap = ref(false);
const textSummaryOpen = ref(false);

const posterModalOpen = ref(false);
const posterTheme = ref<PosterThemeKey>('asphalt');
const showName = ref(true);
const showTime = ref(true);
const showLocation = ref(true);
const posterDataUrl = ref<string | null>(null);
const posterExportedPhoto = ref(false);
const posterBusy = ref(false);
const shareSupported = ref(false);

const currentChapter = computed(() => chapters.value[activeIdx.value] ?? null);

let rafId = 0;
let lastFrameTime = 0;

function stopPlaybackLoop() {
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

function tickFrame(now: number) {
  if (!isPlaying.value || prefersReducedMotion()) {
    stopPlaybackLoop();
    return;
  }
  const ch = currentChapter.value;
  if (!ch || ch.durationMs <= 0) {
    chapterProgress.value = 1;
    isPlaying.value = false;
    stopPlaybackLoop();
    return;
  }

  const dt = now - lastFrameTime;
  lastFrameTime = now;
  chapterProgress.value += dt / ch.durationMs;

  if (chapterProgress.value >= 1) {
    if (activeIdx.value < chapters.value.length - 1) {
      activeIdx.value += 1;
      chapterProgress.value = 0;
    } else {
      chapterProgress.value = 1;
      isPlaying.value = false;
      stopPlaybackLoop();
      return;
    }
  }
  rafId = requestAnimationFrame(tickFrame);
}

function startPlayback() {
  hasStarted.value = true;
  if (prefersReducedMotion() || (currentChapter.value?.durationMs ?? 0) <= 0) {
    isPlaying.value = false;
    return;
  }
  isPlaying.value = true;
  lastFrameTime = performance.now();
  stopPlaybackLoop();
  rafId = requestAnimationFrame(tickFrame);
}

function togglePlayPause() {
  if (!hasStarted.value) {
    startPlayback();
    return;
  }
  if (isPlaying.value) {
    isPlaying.value = false;
    stopPlaybackLoop();
  } else {
    if (activeIdx.value >= chapters.value.length - 1) {
      activeIdx.value = 0;
    }
    isPlaying.value = true;
    lastFrameTime = performance.now();
    stopPlaybackLoop();
    rafId = requestAnimationFrame(tickFrame);
  }
}

function prevChapter() {
  if (chapters.value.length === 0) return;
  activeIdx.value = Math.max(0, activeIdx.value - 1);
  chapterProgress.value = 0;
  lastFrameTime = performance.now();
}

function nextChapter() {
  if (chapters.value.length === 0) return;
  if (activeIdx.value < chapters.value.length - 1) {
    activeIdx.value += 1;
    chapterProgress.value = 0;
    lastFrameTime = performance.now();
  } else {
    isPlaying.value = false;
    chapterProgress.value = 1;
    stopPlaybackLoop();
  }
}

function exitRewind() {
  stopPlaybackLoop();
  if (typeof window !== 'undefined' && window.history.length > 1) {
    window.history.back();
    return;
  }
  router.visit('/profile/journey');
}

function handleTapZone(side: 'left' | 'right') {
  if (suppressNextTap.value) {
    suppressNextTap.value = false;
    return;
  }
  if (!hasStarted.value) {
    startPlayback();
    return;
  }
  if (side === 'left') prevChapter();
  else nextChapter();
}

let holdTimer: number | null = null;

function handleStagePointerDown() {
  if (holdTimer) clearTimeout(holdTimer);
  holdTimer = window.setTimeout(() => {
    suppressNextTap.value = true;
    holdPausedWasPlaying.value = isPlaying.value;
    if (isPlaying.value) {
      isPlaying.value = false;
      stopPlaybackLoop();
    }
  }, 180);
}

function handleStagePointerUp() {
  if (holdTimer) {
    clearTimeout(holdTimer);
    holdTimer = null;
  }
  if (holdPausedWasPlaying.value) {
    holdPausedWasPlaying.value = false;
    startPlayback();
  }
}

function handleVisibility() {
  if (typeof document !== 'undefined' && document.hidden && isPlaying.value) {
    isPlaying.value = false;
    stopPlaybackLoop();
  }
}

function handleKeydown(ev: KeyboardEvent) {
  if (posterModalOpen.value) return;
  if (ev.key === 'ArrowRight') {
    ev.preventDefault();
    nextChapter();
  } else if (ev.key === 'ArrowLeft') {
    ev.preventDefault();
    prevChapter();
  } else if (ev.key === ' ') {
    ev.preventDefault();
    togglePlayPause();
  } else if (ev.key === 'Escape') {
    ev.preventDefault();
    exitRewind();
  }
}

const exportCandidateMedia = computed(() => {
  const all = getAuthorizedPhotos(
    context.value.mediaRegistry,
    context.value.identity.ownerId,
  );
  return all.find((m) => m.exportAllowed) ?? all[0] ?? null;
});

async function buildPosterPreview() {
  posterBusy.value = true;
  const media = exportCandidateMedia.value;
  try {
    const res = await renderPosterPng({
      title: `Melaju Rewind ${props.year}`,
      subtitle: `Melaju Rewind ${props.year}`,
      statPrimary: `${summary.value.totalDistanceKmLabel} km`,
      statSecondary: `${summary.value.finishesCount} finis · ${summary.value.citiesCount} kota · ${summary.value.medalsCount} medali`,
      footerLine: 'melaju.run · Perjalanan lari',
      runnerName: context.value.identity.displayName,
      cityLine: summary.value.cities.map((c) => c.city).join(' · '),
      timeLine: summary.value.personalBest ? `PB ${summary.value.personalBest.bestTimeLabel}` : '',
      theme: posterTheme.value,
      photoUrl: media?.url ?? null,
      photoExportAllowed: Boolean(media?.exportAllowed),
      showName: showName.value,
      showTime: showTime.value,
      showLocation: showLocation.value,
      isDemoData: context.value.isDemoData,
      filename: `melaju-rewind-${props.year}.png`,
    });
    posterDataUrl.value = res.dataUrl;
    posterExportedPhoto.value = res.usedPhoto;
  } finally {
    posterBusy.value = false;
  }
}

function openPosterBuilder() {
  isPlaying.value = false;
  stopPlaybackLoop();
  posterModalOpen.value = true;
  void buildPosterPreview();
}

function downloadPosterPng() {
  if (!posterDataUrl.value) return;
  const a = document.createElement('a');
  a.href = posterDataUrl.value;
  a.download = `melaju-rewind-${props.year}.png`;
  document.body.appendChild(a);
  a.click();
  a.remove();
}

async function sharePoster() {
  if (!posterDataUrl.value || typeof navigator === 'undefined' || !navigator.share) return;
  try {
    const res = await fetch(posterDataUrl.value);
    const blob = await res.blob();
    const file = new File([blob], `melaju-rewind-${props.year}.png`, { type: 'image/png' });
    await navigator.share({
      title: `Melaju Rewind ${props.year}`,
      files: [file],
    });
  } catch {
    // Pengguna membatalkan bagikan, tetap di pratinjau
  }
}

onMounted(() => {
  if (typeof document !== 'undefined') {
    document.addEventListener('visibilitychange', handleVisibility);
    window.addEventListener('keydown', handleKeydown);
  }
  shareSupported.value = typeof navigator !== 'undefined' && typeof navigator.share === 'function';
});

onBeforeUnmount(() => {
  stopPlaybackLoop();
  if (holdTimer) clearTimeout(holdTimer);
  if (typeof document !== 'undefined') {
    document.removeEventListener('visibilitychange', handleVisibility);
    window.removeEventListener('keydown', handleKeydown);
  }
});
</script>

<template>
  <div class="rewind-backdrop">
    <div class="rewind-canvas">
      <template v-if="chapters.length === 0">
        <header class="story-header">
          <span class="status-pill neutral">Rewind {{ year }}</span>
          <button type="button" class="icon-btn is-glass" aria-label="Tutup Rewind" @click="exitRewind">
            <AppIcon name="close" :size="20" />
          </button>
        </header>
        <div class="story-empty">
          <h1 data-page-heading tabindex="-1">Belum ada finis di {{ year }}</h1>
          <p class="meta-text">Cerita tahunan terisi setelah kamu menyelesaikan minimal satu event resmi.</p>
          <button type="button" class="btn-primary" @click="exitRewind">Kembali</button>
        </div>
      </template>

      <template v-else>
        <div
          v-if="!hasStarted"
          class="story-cover-gate"
          :style="{ backgroundImage: currentChapter?.photoUrl ? `url(${currentChapter.photoUrl})` : undefined }"
        >
          <div class="story-scrim"></div>
          <header class="story-header">
            <span v-if="context.isDemoData" class="status-pill pending">Data contoh</span>
            <span v-else class="status-pill neutral">Rewind {{ year }}</span>
            <button type="button" class="icon-btn is-glass" aria-label="Tutup Rewind" @click="exitRewind">
              <AppIcon name="close" :size="20" />
            </button>
          </header>

          <div class="gate-center">
            <p class="gate-kicker">MELAJU REWIND {{ year }}</p>
            <h1 class="gate-title" data-page-heading tabindex="-1">
              {{ context.identity.displayName }}, siap melihat kembali {{ year }}?
            </h1>
            <p class="meta-text">
              {{ chapters.length }} bab cerita &middot; {{ summary.totalDistanceKmLabel }} km jarak event
            </p>
            <button type="button" class="btn-primary play-start-btn" @click="startPlayback">
              <AppIcon name="play" :size="18" />
              <span>Putar Rewind {{ year }}</span>
            </button>
          </div>
        </div>

        <div
          v-else
          class="story-stage"
          @pointerdown="handleStagePointerDown"
          @pointerup="handleStagePointerUp"
          @pointercancel="handleStagePointerUp"
        >
          <img
            v-if="currentChapter?.photoUrl"
            :src="currentChapter.photoUrl"
            alt=""
            class="stage-bg-img"
            aria-hidden="true"
          />
          <div class="stage-scrim" aria-hidden="true"></div>

          <div class="progress-segments" aria-hidden="true">
            <div v-for="(ch, idx) in chapters" :key="ch.id" class="seg-track">
              <div
                class="seg-fill"
                :style="{
                  width:
                    idx < activeIdx
                      ? '100%'
                      : idx === activeIdx
                        ? `${Math.round(chapterProgress * 100)}%`
                        : '0%',
                }"
              ></div>
            </div>
          </div>

          <header class="story-header">
            <span v-if="context.isDemoData" class="status-pill pending">Data contoh</span>
            <span v-else class="status-pill neutral">Rewind {{ year }}</span>
            <div class="hdr-right">
              <button
                type="button"
                class="icon-btn is-glass"
                :aria-label="isPlaying ? 'Jeda cerita' : 'Lanjutkan cerita'"
                @click.stop="togglePlayPause"
              >
                <AppIcon :name="isPlaying ? 'pause' : 'play'" :size="18" />
              </button>
              <button
                type="button"
                class="icon-btn is-glass"
                aria-label="Tutup Rewind"
                @click.stop="exitRewind"
              >
                <AppIcon name="close" :size="20" />
              </button>
            </div>
          </header>

          <button
            type="button"
            class="tap-zone is-left"
            aria-label="Bab sebelumnya"
            @click="handleTapZone('left')"
          ></button>
          <button
            type="button"
            class="tap-zone is-right"
            aria-label="Bab berikutnya"
            @click="handleTapZone('right')"
          ></button>

          <div class="chapter-body">
            <span class="ch-eyebrow">{{ currentChapter?.eyebrow }}</span>
            <h1 class="ch-headline" data-page-heading tabindex="-1">{{ currentChapter?.headline }}</h1>
            <div v-if="currentChapter?.statBig" class="ch-stat tabular-nums">
              {{ currentChapter.statBig }}
            </div>
            <p class="ch-subline">{{ currentChapter?.subline }}</p>

            <div v-if="currentChapter?.memoryUrls?.length" class="ch-memories">
              <img
                v-for="(url, mIdx) in currentChapter.memoryUrls"
                :key="mIdx"
                :src="url"
                alt="Kenangan lomba"
                class="ch-mem-card"
              />
            </div>

            <button
              v-if="currentChapter?.id === 'closing'"
              type="button"
              class="btn-primary poster-open-btn"
              @click.stop="openPosterBuilder"
            >
              Buat poster
            </button>
          </div>

          <footer class="story-footer">
            <button
              type="button"
              class="footer-btn"
              :disabled="activeIdx === 0"
              @click.stop="prevChapter"
            >
              Sebelumnya
            </button>
            <button type="button" class="footer-btn" @click.stop="textSummaryOpen = !textSummaryOpen">
              Ringkasan teks
            </button>
            <button
              type="button"
              class="footer-btn"
              :disabled="activeIdx >= chapters.length - 1"
              @click.stop="nextChapter"
            >
              Berikutnya
            </button>
          </footer>
        </div>
      </template>
    </div>

    <ShellModal :open="textSummaryOpen" :title="`Ringkasan Rewind ${year}`" @close="textSummaryOpen = false">
      <ol class="text-summary-list">
        <li v-for="ch in chapters" :key="ch.id">
          <strong>{{ ch.headline }}</strong>
          <div class="meta-text">{{ ch.subline }}</div>
        </li>
      </ol>
    </ShellModal>

    <ShellModal :open="posterModalOpen" :title="`Poster Rewind ${year}`" @close="posterModalOpen = false">
      <div class="modal-stack">
        <div v-if="posterDataUrl" class="poster-box">
          <img :src="posterDataUrl" :alt="`Poster Rewind ${year}`" class="poster-img" />
        </div>

        <div class="theme-pills">
          <button
            v-for="th in Object.values(POSTER_THEMES)"
            :key="th.key"
            type="button"
            class="theme-chip"
            :class="{ 'is-active': posterTheme === th.key }"
            @click="posterTheme = th.key; buildPosterPreview()"
          >
            {{ th.label }}
          </button>
        </div>

        <div class="priv-checks">
          <label class="priv-row">
            <input v-model="showName" type="checkbox" @change="buildPosterPreview" />
            <span>Sertakan nama pelari</span>
          </label>
          <label class="priv-row">
            <input v-model="showTime" type="checkbox" @change="buildPosterPreview" />
            <span>Sertakan catatan terbaik</span>
          </label>
          <label class="priv-row">
            <input v-model="showLocation" type="checkbox" @change="buildPosterPreview" />
            <span>Sertakan daftar kota</span>
          </label>
        </div>

        <div class="export-actions">
          <button
            type="button"
            class="btn-primary full-btn"
            :disabled="posterBusy || !posterDataUrl"
            @click="downloadPosterPng"
          >
            <AppIcon name="download" :size="18" />
            <span>{{ posterBusy ? 'Membuat poster...' : 'Unduh PNG (1080 x 1920)' }}</span>
          </button>
          <button v-if="shareSupported" type="button" class="btn-secondary full-btn" @click="sharePoster">
            <AppIcon name="share" :size="18" />
            <span>Bagikan poster</span>
          </button>
        </div>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.rewind-backdrop {
  min-height: 100dvh;
  background: #060609;
  display: grid;
  place-items: center;
}

.rewind-canvas {
  position: relative;
  width: min(100%, 480px);
  height: 100dvh;
  max-height: 900px;
  background: linear-gradient(165deg, #1b1826, #09090c);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

@media (min-width: 560px) {
  .rewind-canvas {
    border-radius: 28px;
    height: min(92dvh, 840px);
    border: 1px solid var(--border-strong);
  }
}

.story-cover-gate,
.story-stage {
  position: relative;
  flex: 1;
  background-size: cover;
  background-position: center;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: calc(12px + var(--safe-top)) 18px calc(18px + var(--safe-bottom));
}

.story-scrim,
.stage-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    rgba(9, 9, 12, 0.72) 0%,
    rgba(9, 9, 12, 0.36) 45%,
    rgba(9, 9, 12, 0.94) 100%
  );
  z-index: 1;
  pointer-events: none;
}

.stage-bg-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  z-index: 0;
}

.progress-segments {
  position: relative;
  z-index: 4;
  display: flex;
  gap: 5px;
  margin-bottom: 10px;
}

.seg-track {
  flex: 1;
  height: 3px;
  border-radius: 999px;
  background: rgba(250, 250, 252, 0.28);
  overflow: hidden;
}

.seg-fill {
  height: 100%;
  background: #fafafc;
}

.story-header {
  position: relative;
  z-index: 4;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.hdr-right {
  display: flex;
  gap: 8px;
}

.gate-center,
.story-empty {
  position: relative;
  z-index: 3;
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: flex-start;
  gap: 12px;
  padding: 20px;
}

.gate-kicker {
  margin: 0;
  font-size: 12px;
  font-weight: 800;
  letter-spacing: 0.12em;
  color: var(--accent);
}

.gate-title,
.ch-headline {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(28px, 8vw, 38px);
  line-height: 1.08;
  font-weight: 800;
  letter-spacing: -0.03em;
  color: var(--ink);
}

.play-start-btn,
.poster-open-btn {
  margin-top: 8px;
  min-width: 210px;
}

.tap-zone {
  position: absolute;
  top: 86px;
  bottom: 72px;
  width: 40%;
  z-index: 2;
  background: transparent;
  border: none;
}

.tap-zone.is-left {
  left: 0;
}

.tap-zone.is-right {
  right: 0;
}

.chapter-body {
  position: relative;
  z-index: 3;
  flex: 1;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 10px;
  pointer-events: none;
}

.chapter-body button {
  pointer-events: auto;
}

.ch-eyebrow {
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--accent);
}

.ch-stat {
  font-family: var(--font-display);
  font-size: clamp(46px, 14vw, 68px);
  line-height: 1;
  font-weight: 800;
  color: var(--ink);
}

.ch-subline {
  margin: 0;
  font-size: 16px;
  line-height: 1.45;
  color: var(--muted);
}

.ch-memories {
  display: flex;
  gap: 8px;
  margin-top: 8px;
}

.ch-mem-card {
  width: 92px;
  aspect-ratio: 4 / 5;
  border-radius: 14px;
  object-fit: cover;
  border: 2px solid rgba(250, 250, 252, 0.3);
}

.story-footer {
  position: relative;
  z-index: 4;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.footer-btn {
  min-height: 44px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.16);
  background: rgba(9, 9, 12, 0.65);
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.footer-btn:disabled {
  opacity: 0.35;
}

.text-summary-list {
  margin: 0;
  padding-left: 18px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.modal-stack {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.poster-box {
  display: flex;
  justify-content: center;
  padding: 8px;
  border-radius: 16px;
  background: #0d0d12;
}

.poster-img {
  width: min(100%, 210px);
  aspect-ratio: 9 / 16;
  border-radius: 12px;
  object-fit: cover;
}

.theme-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.theme-chip {
  min-height: 36px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.theme-chip.is-active {
  border-color: var(--accent);
}

.priv-checks {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.priv-row {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
}

.export-actions {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.full-btn {
  width: 100%;
}
</style>
