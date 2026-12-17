<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import gsap from 'gsap';
import { animateWelcomeLockup, prefersReducedMotion } from '../composables/useGsapMotion';
import {
  preloadAndDecodeArtworks,
  selectArtworkSequence,
  type ArtworkEntry,
} from '../brand/artworkRegistry';

const FALLBACK_LOCKUP = '/images/melaju-lockup.png';
const FALLBACK_ICON = '/images/melaju-icon.png';

const props = withDefaults(
  defineProps<{
    variant?: 'lockup' | 'wordmark' | 'mark' | 'mono';
    size?: 'sm' | 'md' | 'lg' | 'auth';
    src?: string | null;
    surface?: 'plaque' | 'plain';
    animate?: boolean;
    identAmbient?: boolean;
    identDelayMs?: number;
  }>(),
  {
    variant: 'lockup',
    size: 'md',
    src: null,
    surface: 'plaque',
    animate: false,
    identAmbient: false,
    identDelayMs: 5000,
  },
);

const rootEl = ref<HTMLElement | null>(null);
const stageEl = ref<HTMLElement | null>(null);
const blackImgEl = ref<HTMLImageElement | null>(null);
const whiteImgEl = ref<HTMLImageElement | null>(null);
const identOverlayEl = ref<HTMLElement | null>(null);
const identImgEl = ref<HTMLImageElement | null>(null);
const fallbackStage = ref<'primary' | 'fallback' | 'empty'>('primary');
const identActive = ref(false);
const identArtworks = ref<ArtworkEntry[]>([]);
const identIndex = ref(0);

let ambientTimer: number | null = null;
let pillTl: gsap.core.Timeline | null = null;
let burstRunId = 0;
let isUnmounted = false;

const isIconOnly = computed(() => props.variant === 'mark');
const defaultAssetUrl = computed(() => (isIconOnly.value ? FALLBACK_ICON : FALLBACK_LOCKUP));
const activeIdentArtwork = computed<ArtworkEntry | null>(
  () => identArtworks.value[identIndex.value] ?? null,
);

watch(
  () => [props.src, props.variant],
  () => {
    fallbackStage.value = 'primary';
  },
);

const activeSrc = computed(() => {
  if (fallbackStage.value === 'empty') return '';
  const trimmed = props.src?.trim();
  if (fallbackStage.value === 'primary' && trimmed) {
    return trimmed;
  }
  return defaultAssetUrl.value;
});

function handleImgError() {
  if (fallbackStage.value === 'primary' && props.src?.trim()) {
    fallbackStage.value = 'fallback';
    return;
  }
  fallbackStage.value = 'empty';
}

function clearAmbientTimer(): void {
  if (ambientTimer !== null && typeof window !== 'undefined') {
    window.clearTimeout(ambientTimer);
    ambientTimer = null;
  }
}

function resetVisualProps(): void {
  if (blackImgEl.value) gsap.set(blackImgEl.value, { clearProps: 'opacity' });
  if (whiteImgEl.value) gsap.set(whiteImgEl.value, { clearProps: 'opacity' });
  if (identOverlayEl.value) gsap.set(identOverlayEl.value, { clearProps: 'opacity' });
  if (stageEl.value) gsap.set(stageEl.value, { clearProps: 'transform' });
  if (rootEl.value) gsap.set(rootEl.value, { clearProps: 'transform' });
}

function stopPillBurst(): void {
  burstRunId += 1;
  clearAmbientTimer();
  if (pillTl) {
    pillTl.kill();
    pillTl = null;
  }
  resetVisualProps();
  identActive.value = false;
}

async function playPillBurst(trigger: 'ambient' | 'easter-egg' = 'ambient'): Promise<void> {
  if (isUnmounted || isIconOnly.value || !activeSrc.value) return;
  if (typeof window === 'undefined') return;

  const reduced = prefersReducedMotion();
  if (trigger === 'ambient' && reduced) return;
  if (document.querySelector('.brand-intro-overlay')) return;

  clearAmbientTimer();
  if (pillTl) {
    pillTl.kill();
    pillTl = null;
  }

  const runId = ++burstRunId;
  const count = reduced ? 1 : trigger === 'easter-egg' ? 8 : 6;
  const chosen = selectArtworkSequence({ count });
  const preload = await preloadAndDecodeArtworks(chosen, {
    timeoutMs: 900,
    useSplashVariant: true,
  });
  if (isUnmounted || runId !== burstRunId || document.querySelector('.brand-intro-overlay')) return;

  const loaded = chosen.filter((entry) => preload.loadedIds.includes(entry.id));
  if (loaded.length === 0) {
    resetVisualProps();
    identActive.value = false;
    return;
  }

  identArtworks.value = loaded;
  identIndex.value = 0;
  identActive.value = true;

  await nextTick();
  if (isUnmounted || runId !== burstRunId || !identOverlayEl.value) {
    resetVisualProps();
    identActive.value = false;
    return;
  }

  const tl = gsap.timeline({
    onComplete: () => {
      if (runId === burstRunId) {
        resetVisualProps();
        identActive.value = false;
        pillTl = null;
      }
    },
  });

  if (reduced) {
    tl.to(identOverlayEl.value, { opacity: 1, duration: 0.25, ease: 'power1.out' }, 0);
    if (whiteImgEl.value) {
      tl.to(whiteImgEl.value, { opacity: 1, duration: 0.25, ease: 'power1.out' }, 0);
    }
    if (blackImgEl.value) {
      tl.to(blackImgEl.value, { opacity: 0, duration: 0.25, ease: 'power1.out' }, 0);
    }
    tl.to({}, { duration: 0.45 }, 0.25);
    tl.to(identOverlayEl.value, { opacity: 0, duration: 0.25, ease: 'power1.inOut' }, 0.7);
    if (whiteImgEl.value) {
      tl.to(whiteImgEl.value, { opacity: 0, duration: 0.25, ease: 'power1.inOut' }, 0.7);
    }
    if (blackImgEl.value) {
      tl.to(blackImgEl.value, { opacity: 1, duration: 0.25, ease: 'power1.inOut' }, 0.7);
    }
    pillTl = tl;
    return;
  }

  // Stage 1: Pill tactile response while inverting backdrop to vibrant art & logo to crisp white
  if (rootEl.value) {
    if (trigger === 'easter-egg') {
      tl.fromTo(rootEl.value, { scale: 1 }, { scale: 0.96, duration: 0.08, ease: 'power2.out' }, 0)
        .to(rootEl.value, { scale: 1.04, duration: 0.14, ease: 'power2.out' }, 0.08)
        .to(rootEl.value, { scale: 1, duration: 0.18, ease: 'power3.out', clearProps: 'transform' }, 0.22);
    } else {
      tl.fromTo(
        rootEl.value,
        { scale: 1 },
        { scale: 1.035, duration: 0.16, ease: 'power2.out', yoyo: true, repeat: 1, clearProps: 'transform' },
        0,
      );
    }
  }

  tl.to(identOverlayEl.value, { opacity: 1, duration: 0.1, ease: 'power2.out' }, 0.02);
  if (whiteImgEl.value) {
    tl.to(whiteImgEl.value, { opacity: 1, duration: 0.1, ease: 'power2.out' }, 0.02);
  }
  if (blackImgEl.value) {
    tl.to(blackImgEl.value, { opacity: 0, duration: 0.1, ease: 'power2.out' }, 0.02);
  }

  // Stage 2: Rapid editorial cuts across the rounded pill backdrop while white M.melaju stays sharp
  const cuts =
    trigger === 'easter-egg'
      ? [0.19, 0.16, 0.14, 0.125, 0.115, 0.115, 0.14, 0.21]
      : [0.18, 0.15, 0.13, 0.12, 0.13, 0.18];
  const shifts = [
    { x: -3.5, y: 1.5, scaleFrom: 1.08, scaleTo: 1.16 },
    { x: 3.5, y: -1.5, scaleFrom: 1.1, scaleTo: 1.18 },
    { x: -2.5, y: -2, scaleFrom: 1.08, scaleTo: 1.15 },
    { x: 3, y: 1.8, scaleFrom: 1.09, scaleTo: 1.17 },
    { x: 0, y: -2, scaleFrom: 1.08, scaleTo: 1.16 },
    { x: -2.8, y: 0.6, scaleFrom: 1.1, scaleTo: 1.18 },
    { x: 2.2, y: -1.2, scaleFrom: 1.08, scaleTo: 1.16 },
    { x: 1.5, y: 1.2, scaleFrom: 1.09, scaleTo: 1.18 },
  ];

  let cursor = 0.06;
  loaded.forEach((_, idx) => {
    const dur = cuts[idx] ?? 0.14;
    const motion = shifts[idx % shifts.length];
    tl.call(
      () => {
        if (runId === burstRunId) {
          identIndex.value = idx;
        }
      },
      [],
      cursor,
    );
    if (identImgEl.value) {
      tl.fromTo(
        identImgEl.value,
        { scale: motion.scaleFrom, xPercent: motion.x, yPercent: motion.y },
        {
          scale: motion.scaleTo,
          xPercent: -motion.x * 0.55,
          yPercent: -motion.y * 0.55,
          duration: dur,
          ease: 'none',
          force3D: true,
        },
        cursor,
      );
    }
    cursor += dur;
  });

  // Stage 3: Final scale impact pop on the white M.melaju logo
  if (stageEl.value) {
    tl.to(stageEl.value, { scale: 1.05, duration: 0.1, ease: 'power2.out' }, cursor)
      .to(stageEl.value, { scale: 1, duration: 0.14, ease: 'power3.out', clearProps: 'transform' }, cursor + 0.1);
  }

  // Stage 4: Smoothly fade back to white pill & solid black official M.melaju lockup
  const returnAt = cursor + 0.18;
  tl.to(
    identOverlayEl.value,
    { opacity: 0, duration: 0.22, ease: 'power2.inOut' },
    returnAt,
  );
  if (whiteImgEl.value) {
    tl.to(whiteImgEl.value, { opacity: 0, duration: 0.22, ease: 'power2.inOut' }, returnAt);
  }
  if (blackImgEl.value) {
    tl.to(blackImgEl.value, { opacity: 1, duration: 0.22, ease: 'power2.inOut' }, returnAt);
  }

  pillTl = tl;
}

defineExpose({
  playPillBurst,
});

onMounted(() => {
  if (props.animate) {
    animateWelcomeLockup(rootEl.value);
  }
  if (props.identAmbient && !isIconOnly.value && typeof window !== 'undefined' && !prefersReducedMotion()) {
    ambientTimer = window.setTimeout(() => {
      ambientTimer = null;
      void playPillBurst('ambient');
    }, Math.max(0, props.identDelayMs));
  }
});

onBeforeUnmount(() => {
  isUnmounted = true;
  stopPillBurst();
});
</script>

<template>
  <span
    ref="rootEl"
    class="brand-mark"
    :class="[
      isIconOnly ? 'is-mark' : 'is-lockup',
      `is-${size}`,
      `surface-${surface}`,
    ]"
  >
    <span
      v-if="identActive && activeIdentArtwork"
      ref="identOverlayEl"
      class="brand-pill-art-bg"
      aria-hidden="true"
    >
      <img
        ref="identImgEl"
        :src="activeIdentArtwork.splashSource"
        alt=""
        class="brand-ident-art"
        decoding="async"
      />
      <span class="brand-pill-art-scrim"></span>
    </span>

    <span v-if="activeSrc" ref="stageEl" class="brand-img-stage">
      <img
        ref="blackImgEl"
        :src="activeSrc"
        alt="melaju.run"
        class="brand-img"
        decoding="async"
        @error="handleImgError"
      />
      <img
        v-if="identActive && !isIconOnly"
        ref="whiteImgEl"
        :src="activeSrc"
        alt=""
        aria-hidden="true"
        class="brand-img brand-img-white"
        decoding="async"
      />
    </span>
    <span v-else class="brand-fallback-sr">melaju.run</span>
  </span>
</template>

<style scoped>
.brand-mark {
  position: relative;
  overflow: hidden;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 0;
  user-select: none;
  flex-shrink: 0;
  will-change: transform;
}

.brand-mark.surface-plaque {
  background: #fafafc;
  border-radius: 999px;
  box-shadow: 0 4px 14px rgb(0 0 0 / 28%);
}

.brand-mark.is-lockup.surface-plaque.is-sm {
  padding: 7px 12px;
}

.brand-mark.is-lockup.surface-plaque.is-auth {
  padding: 6px 12px;
}

.brand-mark.is-lockup.surface-plaque.is-md {
  padding: 8px 14px;
}

.brand-mark.is-lockup.surface-plaque.is-lg {
  padding: 10px 18px;
}

.brand-mark.is-mark.surface-plaque {
  border-radius: 12px;
  padding: 6px 8px;
}

.brand-pill-art-bg {
  position: absolute;
  inset: 0;
  z-index: 0;
  border-radius: inherit;
  overflow: hidden;
  opacity: 0;
  pointer-events: none;
  will-change: opacity;
}

.brand-pill-art-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(9, 9, 12, 0.24) 0%, rgba(9, 9, 12, 0.36) 100%);
  pointer-events: none;
}

.brand-img-stage {
  position: relative;
  z-index: 2;
  display: inline-block;
  line-height: 0;
}

.brand-img {
  position: relative;
  z-index: 1;
  display: block;
  object-fit: contain;
  height: auto;
}

.brand-img-white {
  position: absolute;
  inset: 0;
  z-index: 2;
  width: 100%;
  height: 100%;
  opacity: 0;
  pointer-events: none;
  filter: brightness(0) invert(1) drop-shadow(0 1px 4px rgba(0, 0, 0, 0.45));
}

.brand-ident-art {
  width: 100%;
  height: 100%;
  display: block;
  object-fit: cover;
  object-position: 50% 45%;
  will-change: transform;
}

/* Lockup optical widths measured from 821x181 asset */
.brand-mark.is-lockup.is-auth .brand-img {
  width: 108px;
  max-height: 24px;
}

.brand-mark.is-lockup.is-sm .brand-img {
  width: 114px;
  max-height: 26px;
}

.brand-mark.is-lockup.is-md .brand-img {
  width: 124px;
  max-height: 28px;
}

.brand-mark.is-lockup.is-lg .brand-img {
  width: 172px;
  max-height: 38px;
}

/* Mark optical widths measured from 2034x1147 asset */
.brand-mark.is-mark.is-sm .brand-img {
  width: 28px;
  max-height: 16px;
}

.brand-mark.is-mark.is-md .brand-img {
  width: 34px;
  max-height: 20px;
}

.brand-mark.is-mark.is-lg .brand-img {
  width: 44px;
  max-height: 25px;
}

.brand-fallback-sr {
  font-size: 13px;
  font-weight: 700;
  color: #09090c;
  line-height: 1;
}
</style>
