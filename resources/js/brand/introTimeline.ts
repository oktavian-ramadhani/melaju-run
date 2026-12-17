import gsap from 'gsap';
import type { ArtworkEntry } from './artworkRegistry';
import type { IntroPlaybackMode } from './introSessionManager';

export type IntroSceneId =
  | 'idle'
  | 'scene-01-arrival'
  | 'scene-02-explosion'
  | 'scene-03-impact'
  | 'scene-04-return'
  | 'scene-05-wordmark'
  | 'scene-06-handoff'
  | 'reduced'
  | 'complete';

export interface IntroTimelineElements {
  rootEl: HTMLElement;
  iconStageEl: HTMLElement;
  blackIconEl: HTMLElement;
  artworkShellEl: HTMLElement;
  artworkImageEl: HTMLElement | null;
  blackReturnEl: HTMLElement;
  wordmarkRevealEl: HTMLElement;
  lockupStageEl: HTMLElement;
  lockupFullEl: HTMLElement;
}

export interface IntroTimelineConfig {
  mode: Exclude<IntroPlaybackMode, 'none'>;
  artworks: ArtworkEntry[];
  forceBlackFallback?: boolean;
  fullCutDurationsMs?: number[];
  shortCutDurationsMs?: number[];
  speedScale?: number;
  iconSizePx: number;
  lockupWidthPx: number;
  handoffTargetEl?: HTMLElement | null;
  onSceneChange?: (scene: IntroSceneId) => void;
  onArtworkCut?: (index: number, entry: ArtworkEntry | null) => void;
  onComplete?: () => void;
}

export const DEFAULT_FULL_CUT_DURATIONS_MS = [220, 190, 165, 150, 135, 130, 150, 230];
export const DEFAULT_SHORT_CUT_DURATIONS_MS = [170, 145, 130, 175];

// Pixel ratios verified directly from public/images/melaju-icon.png (2034x1147)
// and public/images/melaju-lockup.png (821x181):
// Icon occupies 29.8417% width at top-left, center offset dx = -0.35079 * W, dy = -0.11878 * H.
const LOCKUP_ICON_WIDTH_RATIO = 0.29842;
const LOCKUP_ICON_DX_RATIO = -0.35079;
const LOCKUP_ICON_DY_RATIO = -0.11878;
const LOCKUP_INTRINSIC_RATIO = 181 / 821;

const PAN_VECTORS: Array<{ x: number; y: number; scaleFrom: number; scaleTo: number }> = [
  { x: -1.8, y: 1.2, scaleFrom: 1.05, scaleTo: 1.11 },
  { x: 1.8, y: -1.2, scaleFrom: 1.06, scaleTo: 1.12 },
  { x: -1.4, y: -1.5, scaleFrom: 1.04, scaleTo: 1.10 },
  { x: 1.5, y: 1.4, scaleFrom: 1.05, scaleTo: 1.11 },
  { x: 0, y: -1.8, scaleFrom: 1.04, scaleTo: 1.11 },
  { x: -1.8, y: 0.4, scaleFrom: 1.06, scaleTo: 1.12 },
  { x: 1.4, y: 1.6, scaleFrom: 1.05, scaleTo: 1.10 },
  { x: 0, y: 0.9, scaleFrom: 1.05, scaleTo: 1.12 },
];

export function resolveVisibleLockupTarget(): HTMLElement | null {
  if (typeof document === 'undefined') return null;
  const candidates = document.querySelectorAll<HTMLElement>('[data-brand-lockup-target]');
  for (const el of candidates) {
    const rect = el.getBoundingClientRect();
    if (rect.width < 12 || rect.height < 8) continue;
    const style = window.getComputedStyle(el);
    if (style.display === 'none' || style.visibility === 'hidden' || style.opacity === '0') {
      continue;
    }
    return el;
  }
  return null;
}

export function buildIntroTimeline(
  els: IntroTimelineElements,
  config: IntroTimelineConfig,
): gsap.core.Timeline {
  const {
    rootEl,
    iconStageEl,
    blackIconEl,
    artworkShellEl,
    artworkImageEl,
    blackReturnEl,
    wordmarkRevealEl,
    lockupStageEl,
    lockupFullEl,
  } = els;

  const lockupHeightPx = config.lockupWidthPx * LOCKUP_INTRINSIC_RATIO;
  const scaleToLockup = (LOCKUP_ICON_WIDTH_RATIO * config.lockupWidthPx) / config.iconSizePx;
  const targetDx = LOCKUP_ICON_DX_RATIO * config.lockupWidthPx;
  const targetDy = LOCKUP_ICON_DY_RATIO * lockupHeightPx;

  const emitScene = (scene: IntroSceneId) => config.onSceneChange?.(scene);
  const emitArtwork = (index: number) =>
    config.onArtworkCut?.(index, config.artworks[index] ?? null);

  gsap.set(rootEl, { autoAlpha: 1 });
  gsap.set(iconStageEl, {
    x: 0,
    y: 0,
    scale: 1,
    autoAlpha: 1,
    transformOrigin: '50% 50%',
  });
  gsap.set(blackIconEl, {
    autoAlpha: 0,
    scale: 0.78,
    y: 8,
    transformOrigin: '50% 50%',
  });
  gsap.set(artworkShellEl, { autoAlpha: 0 });
  if (artworkImageEl) {
    gsap.set(artworkImageEl, {
      scale: 1.05,
      xPercent: 0,
      yPercent: 0,
      transformOrigin: '50% 50%',
    });
  }
  gsap.set(blackReturnEl, { autoAlpha: 0 });
  gsap.set(lockupStageEl, {
    x: 0,
    y: 0,
    scale: 1,
    autoAlpha: 1,
    transformOrigin: '50% 50%',
  });
  gsap.set(wordmarkRevealEl, {
    autoAlpha: 0,
    x: -14,
  });
  gsap.set(lockupFullEl, {
    autoAlpha: 0,
  });

  const tl = gsap.timeline({
    paused: true,
    onComplete: () => {
      emitScene('complete');
      config.onComplete?.();
    },
  });

  if (config.speedScale && config.speedScale > 0) {
    tl.timeScale(config.speedScale);
  }

  if (config.mode === 'reduced') {
    gsap.set(blackIconEl, { autoAlpha: 0, scale: 1, y: 0 });
    gsap.set(lockupFullEl, { autoAlpha: 1 });
    tl.add(() => emitScene('reduced'), 0);
    tl.to({}, { duration: 0.28 });
    tl.to(
      rootEl,
      {
        autoAlpha: 0,
        duration: 0.22,
        ease: 'power2.out',
      },
      '>',
    );
    return tl;
  }

  const isShort = config.mode === 'short';
  const hasArtworks = !config.forceBlackFallback && config.artworks.length > 0;

  // SCENE 01: Brand arrival (0.00 - 0.28s)
  const arrivalDuration = isShort ? 0.2 : 0.28;
  tl.add(() => emitScene('scene-01-arrival'), 0);
  tl.to(
    blackIconEl,
    {
      scale: 1,
      y: 0,
      autoAlpha: 1,
      duration: arrivalDuration,
      ease: 'power3.out',
    },
    0,
  );

  let cursor = arrivalDuration;

  // SCENE 02: Creative explosion (0.28 - 1.65s)
  if (hasArtworks) {
    const templateDurations = isShort
      ? (config.shortCutDurationsMs ?? DEFAULT_SHORT_CUT_DURATIONS_MS)
      : (config.fullCutDurationsMs ?? DEFAULT_FULL_CUT_DURATIONS_MS);

    tl.add(() => {
      emitScene('scene-02-explosion');
      emitArtwork(0);
    }, cursor);
    tl.set(artworkShellEl, { autoAlpha: 1 }, cursor);
    tl.set(blackIconEl, { autoAlpha: 0 }, cursor);

    config.artworks.forEach((_, idx) => {
      const cutMs = templateDurations[idx] ?? templateDurations[templateDurations.length - 1] ?? 150;
      const cutSec = cutMs / 1000;
      const pan = PAN_VECTORS[idx % PAN_VECTORS.length];

      tl.add(() => emitArtwork(idx), cursor);
      if (artworkImageEl) {
        tl.fromTo(
          artworkImageEl,
          {
            scale: pan.scaleFrom,
            xPercent: pan.x * -0.5,
            yPercent: pan.y * -0.5,
          },
          {
            scale: pan.scaleTo,
            xPercent: pan.x,
            yPercent: pan.y,
            duration: cutSec,
            ease: 'none',
            immediateRender: false,
          },
          cursor,
        );
      }
      cursor += cutSec;
    });

    // SCENE 03: Final artwork impact (1.65 - 1.95s)
    const impactHalf = isShort ? 0.08 : 0.14;
    tl.add(() => emitScene('scene-03-impact'), cursor);
    tl.to(
      iconStageEl,
      {
        scale: 1.08,
        duration: impactHalf,
        ease: 'power2.out',
      },
      cursor,
    ).to(
      iconStageEl,
      {
        scale: 1,
        duration: impactHalf,
        ease: 'power3.out',
      },
      cursor + impactHalf,
    );
    cursor += impactHalf * 2;

    // SCENE 04: Return to original black identity (1.95 - 2.15s)
    const returnDuration = isShort ? 0.14 : 0.2;
    tl.add(() => emitScene('scene-04-return'), cursor);
    tl.to(
      blackReturnEl,
      {
        autoAlpha: 1,
        duration: returnDuration * 0.72,
        ease: 'power2.inOut',
      },
      cursor,
    );
    cursor += returnDuration;
  } else {
    tl.to({}, { duration: isShort ? 0.18 : 0.35 }, cursor);
    cursor += isShort ? 0.18 : 0.35;
  }

  // SCENE 05: Wordmark reveal (2.15 - 2.65s)
  const revealDuration = isShort ? 0.32 : 0.5;
  tl.add(() => emitScene('scene-05-wordmark'), cursor);
  tl.to(
    iconStageEl,
    {
      x: targetDx,
      y: targetDy,
      scale: scaleToLockup,
      duration: revealDuration * 0.82,
      ease: 'power3.inOut',
    },
    cursor,
  );
  tl.to(
    wordmarkRevealEl,
    {
      x: 0,
      autoAlpha: 1,
      duration: revealDuration * 0.68,
      ease: 'power3.out',
    },
    cursor + revealDuration * 0.18,
  );
  tl.to(
    lockupFullEl,
    {
      autoAlpha: 1,
      duration: 0.09,
      ease: 'none',
    },
    cursor + revealDuration * 0.84,
  );
  tl.set([iconStageEl, wordmarkRevealEl], { autoAlpha: 0 }, cursor + revealDuration * 0.96);

  cursor += revealDuration;

  // SCENE 06: Application handoff (2.65 - 3.00s)
  const holdDuration = isShort ? 0.08 : 0.12;
  const handoffDuration = isShort ? 0.22 : 0.24;
  cursor += holdDuration;

  tl.add(() => emitScene('scene-06-handoff'), cursor);

  const targetEl = config.handoffTargetEl ?? resolveVisibleLockupTarget();
  if (targetEl) {
    const lockRect = lockupStageEl.getBoundingClientRect();
    const targetRect = targetEl.getBoundingClientRect();
    if (lockRect.width > 0 && targetRect.width > 0) {
      const dx = targetRect.left + targetRect.width / 2 - (lockRect.left + lockRect.width / 2);
      const dy = targetRect.top + targetRect.height / 2 - (lockRect.top + lockRect.height / 2);
      const scaleTarget = Math.min(1.1, Math.max(0.28, targetRect.width / lockRect.width));

      tl.to(
        lockupStageEl,
        {
          x: dx,
          y: dy,
          scale: scaleTarget,
          duration: handoffDuration,
          ease: 'power3.inOut',
        },
        cursor,
      );
      tl.to(
        rootEl,
        {
          autoAlpha: 0,
          duration: handoffDuration * 0.92,
          ease: 'power2.out',
        },
        cursor + handoffDuration * 0.15,
      );
      return tl;
    }
  }

  tl.to(
    lockupStageEl,
    {
      scale: 0.92,
      autoAlpha: 0.72,
      duration: handoffDuration,
      ease: 'power2.inOut',
    },
    cursor,
  );
  tl.to(
    rootEl,
    {
      autoAlpha: 0,
      duration: handoffDuration,
      ease: 'power2.out',
    },
    cursor + 0.04,
  );

  return tl;
}
