<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Head, Link } from '@inertiajs/vue3';
import BlankLayout from '../layouts/BlankLayout.vue';
import ArtworkMask from '../components/brand/ArtworkMask.vue';
import WordmarkReveal from '../components/brand/WordmarkReveal.vue';
import {
  getArtworkCategories,
  getArtworkManifest,
  selectArtworkSequence,
  type ArtworkCategory,
  type ArtworkEntry,
} from '../brand/artworkRegistry';
import { resetIntroStorageForDev } from '../brand/introSessionManager';
import { buildIntroTimeline, type IntroSceneId } from '../brand/introTimeline';

defineOptions({ layout: BlankLayout });

const allArtworks = getArtworkManifest();
const categories = getArtworkCategories();

const mode = ref<'full' | 'short' | 'reduced'>('full');
const speedScale = ref(1);
const artworkCount = ref(8);
const selectedCategory = ref<ArtworkCategory | 'all'>('all');
const finalArtworkId = ref<string>('budaya-01');
const showBlackComparison = ref(false);
const showMaskAlignment = ref(false);
const scrubProgress = ref(0);
const isPaused = ref(false);
const activeScene = ref<IntroSceneId>('idle');
const activeArtworkIndex = ref(0);
const totalDurationSec = ref(2.9);
const sequence = ref<ArtworkEntry[]>([]);

const stageRootEl = ref<HTMLElement | null>(null);
const lockupStageEl = ref<HTMLElement | null>(null);
const iconStageEl = ref<HTMLElement | null>(null);
const blackIconEl = ref<HTMLImageElement | null>(null);
const artworkShellEl = ref<HTMLElement | null>(null);
const artworkMaskComp = ref<InstanceType<typeof ArtworkMask> | null>(null);
const wordmarkComp = ref<InstanceType<typeof WordmarkReveal> | null>(null);

let tl: gsap.core.Timeline | null = null;
let rafId: number | null = null;

const ICON_SIZE_PX = 188;
const LOCKUP_WIDTH_PX = 276;

const currentArtwork = computed<ArtworkEntry | null>(
  () => sequence.value[activeArtworkIndex.value] ?? null,
);

function generateSequence(): void {
  const picked = selectArtworkSequence({
    count: mode.value === 'short' ? Math.min(artworkCount.value, 4) : artworkCount.value,
    category: selectedCategory.value,
    finalArtworkId: finalArtworkId.value || null,
  });
  sequence.value = picked;
  activeArtworkIndex.value = 0;
}

function stopTicker(): void {
  if (rafId !== null && typeof window !== 'undefined') {
    window.cancelAnimationFrame(rafId);
    rafId = null;
  }
}

function startTicker(): void {
  stopTicker();
  const tick = () => {
    if (tl) {
      scrubProgress.value = tl.progress();
    }
    if (!isPaused.value && tl && tl.isActive()) {
      rafId = window.requestAnimationFrame(tick);
    }
  };
  rafId = window.requestAnimationFrame(tick);
}

async function rebuildTimeline(autoPlay = true): Promise<void> {
  stopTicker();
  if (tl) {
    tl.kill();
    tl = null;
  }

  await nextTick();

  const root = stageRootEl.value;
  const lockupStage = lockupStageEl.value;
  const iconStage = iconStageEl.value;
  const blackIcon = blackIconEl.value;
  const artworkShell = artworkShellEl.value;
  const blackReturn = artworkMaskComp.value?.blackReturnEl ?? null;
  const wordmarkOnly = wordmarkComp.value?.wordmarkOnlyEl ?? null;
  const lockupFull = wordmarkComp.value?.fullLockupEl ?? null;

  if (!root || !lockupStage || !iconStage || !blackIcon || !artworkShell || !blackReturn || !wordmarkOnly || !lockupFull) {
    return;
  }

  tl = buildIntroTimeline(
    {
      rootEl: root,
      iconStageEl: iconStage,
      blackIconEl: blackIcon,
      artworkShellEl: artworkShell,
      artworkImageEl: artworkMaskComp.value?.imageEl ?? null,
      blackReturnEl: blackReturn,
      wordmarkRevealEl: wordmarkOnly,
      lockupStageEl: lockupStage,
      lockupFullEl: lockupFull,
    },
    {
      mode: mode.value,
      artworks: sequence.value,
      speedScale: speedScale.value,
      iconSizePx: ICON_SIZE_PX,
      lockupWidthPx: LOCKUP_WIDTH_PX,
      handoffTargetEl: null,
      onSceneChange: (scene) => {
        activeScene.value = scene;
      },
      onArtworkCut: (idx) => {
        activeArtworkIndex.value = idx;
      },
      onComplete: () => {
        isPaused.value = true;
        scrubProgress.value = 1;
        stopTicker();
        // Keep finished stage readable inside dev studio instead of leaving root hidden
        if (root) {
          root.style.opacity = '1';
          root.style.visibility = 'visible';
        }
      },
    },
  );

  // Strip final fade-to-zero in Studio so designer always inspects end lockup on white
  const children = tl.getChildren(false, true, false);
  const fadeTween = children.find((child) => child.targets().includes(root));
  if (fadeTween) {
    fadeTween.kill();
  }

  totalDurationSec.value = Math.max(0.2, tl.duration());

  if (autoPlay) {
    isPaused.value = false;
    tl.play(0);
    startTicker();
  } else {
    isPaused.value = true;
    tl.pause(0);
    scrubProgress.value = 0;
  }
}

function handleReplay(): void {
  void rebuildTimeline(true);
}

function handleRestartPaused(): void {
  void rebuildTimeline(false);
}

function handleTogglePause(): void {
  if (!tl) return;
  if (tl.paused() || scrubProgress.value >= 0.999) {
    if (scrubProgress.value >= 0.999) {
      tl.progress(0);
    }
    isPaused.value = false;
    tl.play();
    startTicker();
  } else {
    isPaused.value = true;
    tl.pause();
    stopTicker();
  }
}

function handleRandomize(): void {
  finalArtworkId.value = '';
  generateSequence();
  void rebuildTimeline(true);
}

function handleScrub(ev: Event): void {
  if (!tl) return;
  const value = Number((ev.target as HTMLInputElement).value);
  isPaused.value = true;
  tl.pause();
  tl.progress(value);
  scrubProgress.value = value;
}

function selectGalleryFinal(id: string): void {
  finalArtworkId.value = id;
  generateSequence();
  void rebuildTimeline(true);
}

function handleResetSessionVisit(): void {
  resetIntroStorageForDev();
}

watch(speedScale, (val) => {
  if (tl) {
    tl.timeScale(val);
  }
});

watch([mode, artworkCount, selectedCategory], () => {
  generateSequence();
  void rebuildTimeline(true);
});

onMounted(() => {
  generateSequence();
  void rebuildTimeline(true);
});

onBeforeUnmount(() => {
  stopTicker();
  if (tl) {
    tl.kill();
    tl = null;
  }
});
</script>

<template>
  <Head title="Dev: Brand Motion Studio - melaju.run" />

  <div class="studio-page">
    <header class="studio-header">
      <div class="studio-title-group">
        <span class="studio-badge">DEV PREVIEW</span>
        <h1>Melaju Brand Motion Studio</h1>
      </div>
      <div class="studio-header-links">
        <Link href="/?brand_intro=full" class="studio-link" @click="handleResetSessionVisit">
          Test Welcome Full Intro
        </Link>
        <Link href="/home?brand_intro=short" class="studio-link">
          Test Home Short Intro
        </Link>
        <Link href="/home" class="studio-link is-primary">
          Kembali ke Aplikasi
        </Link>
      </div>
    </header>

    <div class="studio-grid">
      <section class="stage-card">
        <div class="stage-meta">
          <span>Scene: <strong>{{ activeScene }}</strong></span>
          <span>
            Cut {{ activeArtworkIndex + 1 }}/{{ sequence.length }}:
            <strong>{{ currentArtwork?.id || 'black' }}</strong>
          </span>
          <span class="tabular-nums">{{ (scrubProgress * totalDurationSec).toFixed(2) }}s / {{ totalDurationSec.toFixed(2) }}s</span>
        </div>

        <div class="stage-split" :class="{ 'has-compare': showBlackComparison }">
          <div class="stage-surface">
            <div ref="stageRootEl" class="stage-canvas">
              <div ref="lockupStageEl" class="dev-lockup-stage" :style="{ width: `${LOCKUP_WIDTH_PX}px` }">
                <WordmarkReveal ref="wordmarkComp" />
                <div class="dev-icon-anchor">
                  <div ref="iconStageEl" class="dev-icon-stage" :style="{ width: `${ICON_SIZE_PX}px` }">
                    <img
                      ref="blackIconEl"
                      src="/images/melaju-icon.png"
                      alt="Melaju Black Icon"
                      class="dev-black-icon"
                    />
                    <div ref="artworkShellEl" class="dev-artwork-shell">
                      <ArtworkMask
                        ref="artworkMaskComp"
                        :artwork="currentArtwork"
                        :animated="true"
                        :show-guides="showMaskAlignment"
                        :use-splash-variant="true"
                      />
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div v-if="showBlackComparison" class="stage-surface compare-surface">
            <div class="compare-label">Official Black Silhouette (1:1 Reference)</div>
            <div class="compare-icon-box" :style="{ width: `${ICON_SIZE_PX}px` }">
              <img src="/images/melaju-icon.png" alt="Melaju Reference Icon" class="dev-black-icon" />
            </div>
          </div>
        </div>

        <div class="scrubber-row">
          <input
            type="range"
            min="0"
            max="1"
            step="0.005"
            :value="scrubProgress"
            aria-label="Timeline scrub"
            @input="handleScrub"
          />
        </div>

        <div class="transport-row">
          <button type="button" class="ctrl-btn is-primary" @click="handleReplay">Replay</button>
          <button type="button" class="ctrl-btn" @click="handleTogglePause">
            {{ isPaused ? 'Play' : 'Pause' }}
          </button>
          <button type="button" class="ctrl-btn" @click="handleRestartPaused">Restart (0s)</button>
          <button type="button" class="ctrl-btn" @click="handleRandomize">Randomize Sequence</button>
        </div>
      </section>

      <aside class="controls-card">
        <h2>Controls</h2>

        <div class="ctrl-field">
          <span class="ctrl-label">Playback Mode</span>
          <div class="chip-row">
            <button
              type="button"
              class="chip-btn"
              :class="{ 'is-active': mode === 'full' }"
              @click="mode = 'full'"
            >
              Full (~2.9s)
            </button>
            <button
              type="button"
              class="chip-btn"
              :class="{ 'is-active': mode === 'short' }"
              @click="mode = 'short'"
            >
              Short (~1.4s)
            </button>
            <button
              type="button"
              class="chip-btn"
              :class="{ 'is-active': mode === 'reduced' }"
              @click="mode = 'reduced'"
            >
              Reduced Motion
            </button>
          </div>
        </div>

        <div class="ctrl-field">
          <span class="ctrl-label">Speed ({{ speedScale }}x)</span>
          <div class="chip-row">
            <button
              v-for="s in [0.25, 0.5, 1, 1.5, 2]"
              :key="s"
              type="button"
              class="chip-btn"
              :class="{ 'is-active': speedScale === s }"
              @click="speedScale = s"
            >
              {{ s }}x
            </button>
          </div>
        </div>

        <div class="ctrl-field">
          <label for="artwork-count">Artwork Count: {{ artworkCount }}</label>
          <input id="artwork-count" v-model.number="artworkCount" type="range" min="1" max="12" step="1" />
        </div>

        <div class="ctrl-field">
          <label for="category-filter">Artwork Category</label>
          <select id="category-filter" v-model="selectedCategory">
            <option value="all">All Categories ({{ allArtworks.length }})</option>
            <option v-for="cat in categories" :key="cat.id" :value="cat.id">
              {{ cat.label }} ({{ cat.count }})
            </option>
          </select>
        </div>

        <div class="ctrl-field">
          <label for="final-artwork">Final Hold Artwork</label>
          <select id="final-artwork" v-model="finalArtworkId" @change="generateSequence(); handleReplay()">
            <option value="">Random</option>
            <option v-for="art in allArtworks" :key="art.id" :value="art.id">
              {{ art.id }} - {{ art.title }}
            </option>
          </select>
        </div>

        <div class="ctrl-toggles">
          <label class="toggle-line">
            <input v-model="showBlackComparison" type="checkbox" />
            <span>Black Logo Comparison</span>
          </label>
          <label class="toggle-line">
            <input v-model="showMaskAlignment" type="checkbox" />
            <span>Mask Alignment Guides</span>
          </label>
        </div>
      </aside>
    </div>

    <section class="gallery-section">
      <div class="gallery-head">
        <h2>Masked Artwork Gallery ({{ allArtworks.length }} Assets)</h2>
        <p>Click any tile to set it as the final impact artwork and replay.</p>
      </div>

      <div class="artwork-grid">
        <button
          v-for="art in allArtworks"
          :key="art.id"
          type="button"
          class="gallery-tile"
          :class="{ 'is-selected': finalArtworkId === art.id }"
          @click="selectGalleryFinal(art.id)"
        >
          <div class="tile-mask-wrap">
            <ArtworkMask
              :artwork="art"
              :show-guides="showMaskAlignment"
              :use-splash-variant="true"
              :label="art.title"
            />
          </div>
          <div class="tile-info">
            <strong>{{ art.id }}</strong>
            <span>{{ art.categoryLabel }}</span>
          </div>
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.studio-page {
  min-height: 100dvh;
  background: #f5f6f8;
  color: #111318;
  padding: 20px;
  font-family: Inter, system-ui, sans-serif;
}

.studio-header {
  max-width: 1200px;
  margin: 0 auto 20px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.studio-title-group h1 {
  margin: 4px 0 0;
  font-size: 22px;
  font-weight: 800;
}

.studio-badge {
  display: inline-block;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.06em;
  padding: 2px 8px;
  border-radius: 999px;
  background: #000000;
  color: #ffffff;
}

.studio-header-links {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.studio-link {
  display: inline-flex;
  align-items: center;
  padding: 8px 12px;
  border-radius: 10px;
  border: 1px solid #d4d7de;
  background: #ffffff;
  color: #111318;
  font-size: 13px;
  font-weight: 600;
  text-decoration: none;
}

.studio-link.is-primary {
  background: #000000;
  color: #ffffff;
  border-color: #000000;
}

.studio-grid {
  max-width: 1200px;
  margin: 0 auto 28px;
  display: grid;
  grid-template-columns: 1fr;
  gap: 16px;
}

@media (min-width: 960px) {
  .studio-grid {
    grid-template-columns: minmax(0, 1.55fr) minmax(300px, 1fr);
  }
}

.stage-card,
.controls-card,
.gallery-section {
  background: #ffffff;
  border: 1px solid #e1e4ea;
  border-radius: 18px;
  padding: 18px;
}

.stage-meta {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px;
  font-size: 13px;
  color: #4f5565;
  margin-bottom: 12px;
}

.stage-split {
  display: grid;
  grid-template-columns: 1fr;
  gap: 12px;
}

.stage-split.has-compare {
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
}

.stage-surface {
  position: relative;
  min-height: 360px;
  background: #ffffff;
  border: 1px solid #e6e8ee;
  border-radius: 14px;
  display: grid;
  place-items: center;
  overflow: hidden;
}

.stage-canvas {
  width: 100%;
  height: 100%;
  min-height: 360px;
  display: grid;
  place-items: center;
  background: #ffffff;
}

.dev-lockup-stage {
  position: relative;
  aspect-ratio: 821 / 181;
  display: grid;
  place-items: center;
}

.dev-icon-anchor {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
}

.dev-icon-stage {
  position: relative;
  aspect-ratio: 2034 / 1147;
}

.dev-black-icon,
.dev-artwork-shell {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}

.dev-black-icon {
  display: block;
  object-fit: contain;
}

.compare-surface {
  padding: 20px;
}

.compare-label {
  position: absolute;
  top: 12px;
  left: 14px;
  font-size: 12px;
  font-weight: 600;
  color: #5b6272;
}

.compare-icon-box {
  position: relative;
  aspect-ratio: 2034 / 1147;
}

.scrubber-row {
  margin: 14px 0 10px;
}

.scrubber-row input {
  width: 100%;
}

.transport-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.ctrl-btn {
  padding: 9px 14px;
  border-radius: 10px;
  border: 1px solid #cfd4de;
  background: #ffffff;
  color: #111318;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.ctrl-btn.is-primary {
  background: #000000;
  color: #ffffff;
  border-color: #000000;
}

.controls-card h2 {
  margin: 0 0 14px;
  font-size: 16px;
  font-weight: 700;
}

.ctrl-field {
  margin-bottom: 14px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.ctrl-field label,
.ctrl-field .ctrl-label {
  font-size: 12px;
  font-weight: 700;
  color: #414756;
}

.ctrl-field select {
  padding: 8px 10px;
  border-radius: 10px;
  border: 1px solid #cfd4de;
  background: #ffffff;
  color: #111318;
  font-size: 13px;
}

.chip-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.chip-btn {
  padding: 6px 10px;
  border-radius: 999px;
  border: 1px solid #cfd4de;
  background: #ffffff;
  color: #2c3140;
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.chip-btn.is-active {
  background: #000000;
  color: #ffffff;
  border-color: #000000;
}

.ctrl-toggles {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin-top: 8px;
}

.toggle-line {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.gallery-section {
  max-width: 1200px;
  margin: 0 auto;
}

.gallery-head {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 16px;
}

.gallery-head h2 {
  margin: 0;
  font-size: 18px;
  font-weight: 700;
}

.gallery-head p {
  margin: 0;
  font-size: 13px;
  color: #5b6272;
}

.artwork-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(175px, 1fr));
  gap: 12px;
}

.gallery-tile {
  text-align: left;
  background: #ffffff;
  border: 1px solid #e1e4ea;
  border-radius: 14px;
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
  cursor: pointer;
}

.gallery-tile.is-selected {
  border-color: #000000;
  box-shadow: 0 0 0 2px rgba(0, 0, 0, 0.14);
}

.tile-mask-wrap {
  width: 100%;
  padding: 8px 4px;
}

.tile-info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tile-info strong {
  font-size: 13px;
  color: #111318;
}

.tile-info span {
  font-size: 11px;
  color: #5b6272;
}
</style>
