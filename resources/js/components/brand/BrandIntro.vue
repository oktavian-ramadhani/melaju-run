<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue';
import { usePage } from '@inertiajs/vue3';
import ArtworkMask from './ArtworkMask.vue';
import WordmarkReveal from './WordmarkReveal.vue';
import {
  decodeImageUrl,
  preloadAndDecodeArtworks,
  selectArtworkSequence,
  type ArtworkEntry,
} from '../../brand/artworkRegistry';
import {
  consumeInitialBrandIntroDecision,
  type IntroPlaybackMode,
} from '../../brand/introSessionManager';
import {
  buildIntroTimeline,
  resolveVisibleLockupTarget,
  type IntroSceneId,
} from '../../brand/introTimeline';
import type { SharedPageProps } from '../../types';

const page = usePage<SharedPageProps>();

const activeMode = ref<IntroPlaybackMode>('none');
const isMounted = ref(false);
const canTapSkip = ref(false);
const activeScene = ref<IntroSceneId>('idle');
const activeArtworkIndex = ref(0);
const sequence = ref<ArtworkEntry[]>([]);
const useBlackFallback = ref(false);

const viewportWidth = ref(typeof window !== 'undefined' ? window.innerWidth : 390);

const rootEl = ref<HTMLElement | null>(null);
const lockupStageEl = ref<HTMLElement | null>(null);
const iconStageEl = ref<HTMLElement | null>(null);
const blackIconEl = ref<HTMLImageElement | null>(null);
const artworkShellEl = ref<HTMLElement | null>(null);
const artworkMaskComp = ref<InstanceType<typeof ArtworkMask> | null>(null);
const wordmarkComp = ref<InstanceType<typeof WordmarkReveal> | null>(null);

let activeTimeline: gsap.core.Timeline | null = null;
let tapEnableTimer: number | null = null;
let previousHtmlOverflow = '';
let previousBodyOverflow = '';
let isFinished = false;
let isScrollLocked = false;

const currentArtwork = computed<ArtworkEntry | null>(
  () => sequence.value[activeArtworkIndex.value] ?? null,
);

const iconSizePx = computed(() => {
  const vw = viewportWidth.value;
  if (vw >= 1024) return 220;
  if (vw >= 768) return 192;
  return Math.round(Math.min(165, Math.max(134, vw * 0.39)));
});

const lockupWidthPx = computed(() => {
  const vw = viewportWidth.value;
  if (vw >= 1024) return 316;
  if (vw >= 768) return 292;
  return Math.round(Math.min(280, Math.max(204, vw * 0.6)));
});

function lockScroll(): void {
  if (typeof document === 'undefined' || isScrollLocked) return;
  previousHtmlOverflow = document.documentElement.style.overflow;
  previousBodyOverflow = document.body.style.overflow;
  document.documentElement.style.overflow = 'hidden';
  document.body.style.overflow = 'hidden';
  isScrollLocked = true;
}

function restoreScroll(): void {
  if (typeof document === 'undefined' || !isScrollLocked) return;
  document.documentElement.style.overflow = previousHtmlOverflow;
  document.body.style.overflow = previousBodyOverflow;
  isScrollLocked = false;
}

function cleanupTimeline(): void {
  if (tapEnableTimer !== null && typeof window !== 'undefined') {
    window.clearTimeout(tapEnableTimer);
    tapEnableTimer = null;
  }
  if (activeTimeline) {
    activeTimeline.kill();
    activeTimeline = null;
  }
  restoreScroll();
}

function finishIntro(): void {
  if (isFinished) return;
  isFinished = true;
  cleanupTimeline();
  isMounted.value = false;
  activeMode.value = 'none';
}

function handleTapSkip(): void {
  if (!canTapSkip.value || isFinished) return;
  const target = rootEl.value;
  if (!target) {
    finishIntro();
    return;
  }
  canTapSkip.value = false;
  if (activeTimeline) {
    activeTimeline.pause();
  }
  import('gsap').then(({ default: gsap }) => {
    gsap.to(target, {
      autoAlpha: 0,
      duration: 0.16,
      ease: 'power2.out',
      onComplete: finishIntro,
    });
  });
}

async function startIntroSequence(mode: Exclude<IntroPlaybackMode, 'none'>): Promise<void> {
  isMounted.value = true;
  lockScroll();

  if (mode === 'reduced') {
    await nextTick();
    await Promise.all([
      decodeImageUrl('/images/melaju-icon.png'),
      decodeImageUrl('/images/melaju-lockup.png'),
    ]);
    if (isFinished) return;
    runTimeline('reduced', true);
    return;
  }

  const cutCount = mode === 'short' ? 4 : 8;
  const chosen = selectArtworkSequence({ count: cutCount });
  sequence.value = chosen;
  activeArtworkIndex.value = 0;

  await nextTick();

  const [, preloadRes] = await Promise.all([
    Promise.all([
      decodeImageUrl('/images/melaju-icon.png'),
      decodeImageUrl('/images/melaju-lockup.png'),
    ]),
    preloadAndDecodeArtworks(chosen, {
      timeoutMs: mode === 'short' ? 900 : 1250,
      useSplashVariant: true,
    }),
  ]);

  if (isFinished) return;

  const decodedEntries = chosen.filter((item) => preloadRes.loadedIds.includes(item.id));
  if (decodedEntries.length === 0) {
    useBlackFallback.value = true;
  } else {
    sequence.value = decodedEntries;
    useBlackFallback.value = false;
  }

  await nextTick();
  tapEnableTimer = window.setTimeout(() => {
    canTapSkip.value = true;
  }, 400);

  runTimeline(mode, useBlackFallback.value);
}

function runTimeline(mode: Exclude<IntroPlaybackMode, 'none'>, forceBlackFallback: boolean): void {
  const root = rootEl.value;
  const lockupStage = lockupStageEl.value;
  const iconStage = iconStageEl.value;
  const blackIcon = blackIconEl.value;
  const artworkShell = artworkShellEl.value;
  const blackReturn = artworkMaskComp.value?.blackReturnEl ?? null;
  const wordmarkOnly = wordmarkComp.value?.wordmarkOnlyEl ?? null;
  const lockupFull = wordmarkComp.value?.fullLockupEl ?? null;

  if (!root || !lockupStage || !iconStage || !blackIcon || !artworkShell || !blackReturn || !wordmarkOnly || !lockupFull) {
    finishIntro();
    return;
  }

  activeTimeline = buildIntroTimeline(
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
      mode,
      artworks: sequence.value,
      forceBlackFallback,
      iconSizePx: iconSizePx.value,
      lockupWidthPx: lockupWidthPx.value,
      handoffTargetEl: resolveVisibleLockupTarget(),
      onSceneChange: (scene) => {
        activeScene.value = scene;
      },
      onArtworkCut: (idx) => {
        activeArtworkIndex.value = idx;
      },
      onComplete: finishIntro,
    },
  );

  activeTimeline.play(0);
}

function handleResize(): void {
  viewportWidth.value = window.innerWidth;
}

onMounted(() => {
  if (typeof window === 'undefined') return;
  window.addEventListener('resize', handleResize, { passive: true });
  viewportWidth.value = window.innerWidth;

  const pathname = window.location.pathname || '/';
  const decision = consumeInitialBrandIntroDecision(pathname, {
    uiReducedMotion: Boolean(page.props.uiPrefs?.reduceMotion),
  });

  activeMode.value = decision;
  if (decision !== 'none') {
    void startIntroSequence(decision);
  }
});

onBeforeUnmount(() => {
  if (typeof window !== 'undefined') {
    window.removeEventListener('resize', handleResize);
  }
  cleanupTimeline();
});
</script>

<template>
  <div
    v-if="isMounted"
    ref="rootEl"
    class="brand-intro-overlay"
    :class="{
      'is-animating': activeScene !== 'idle' && activeScene !== 'complete',
      'can-skip': canTapSkip,
    }"
    role="presentation"
    aria-label="Melaju brand introduction"
    @click="handleTapSkip"
  >
    <div class="brand-intro-canvas">
      <div
        ref="lockupStageEl"
        class="brand-lockup-stage"
        :style="{ width: `${lockupWidthPx}px` }"
      >
        <WordmarkReveal ref="wordmarkComp" />

        <div class="brand-icon-anchor">
          <div
            ref="iconStageEl"
            class="brand-icon-stage"
            :style="{ width: `${iconSizePx}px` }"
          >
            <img
              ref="blackIconEl"
              src="/images/melaju-icon.png"
              alt="Melaju"
              class="brand-black-icon"
              decoding="sync"
            />

            <div ref="artworkShellEl" class="brand-artwork-shell">
              <ArtworkMask
                ref="artworkMaskComp"
                :artwork="currentArtwork"
                :animated="true"
                :use-splash-variant="true"
              />
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.brand-intro-overlay {
  position: fixed;
  inset: 0;
  z-index: 1400;
  width: 100%;
  height: 100vh;
  height: 100dvh;
  background: #ffffff;
  color: #000000;
  padding-top: env(safe-area-inset-top, 0px);
  padding-right: env(safe-area-inset-right, 0px);
  padding-bottom: env(safe-area-inset-bottom, 0px);
  padding-left: env(safe-area-inset-left, 0px);
  overflow: hidden;
  touch-action: none;
  user-select: none;
  -webkit-user-select: none;
}

.brand-intro-overlay.can-skip {
  cursor: pointer;
}

.brand-intro-overlay.is-animating .brand-lockup-stage,
.brand-intro-overlay.is-animating .brand-icon-stage {
  will-change: transform, opacity;
}

.brand-intro-canvas {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  padding-bottom: 10px;
}

.brand-lockup-stage {
  position: relative;
  aspect-ratio: 821 / 181;
  display: grid;
  place-items: center;
}

.brand-icon-anchor {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
}

.brand-icon-stage {
  position: relative;
  aspect-ratio: 2034 / 1147;
}

.brand-black-icon,
.brand-artwork-shell {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  opacity: 0;
}

:deep(.wordmark-only-layer),
:deep(.lockup-full-layer) {
  opacity: 0;
}

.brand-black-icon {
  display: block;
  object-fit: contain;
}
</style>
