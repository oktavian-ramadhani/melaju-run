<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Link } from '@inertiajs/vue3';
import type { AgendaCardData, EventListItem } from '../types';
import { resolveEventCover, resolveHeroFocalPoint } from '../utils/covers';
import { animateBookmarkPop, prefersReducedMotion } from '../composables/useGsapMotion';
import AppIcon from './AppIcon.vue';
import gsap from 'gsap';

export type HeroSlide =
  | {
      kind: 'agenda';
      key: string;
      agenda: AgendaCardData;
      event: EventListItem | null;
      announcementBody: string | null;
    }
  | {
      kind: 'event';
      key: string;
      event: EventListItem;
    };

const props = withDefaults(
  defineProps<{
    slides: HeroSlide[];
    activeIndex: number;
    emptyCityLabel?: string;
  }>(),
  {
    emptyCityLabel: '',
  },
);

const emit = defineEmits<{
  (e: 'update:activeIndex', nextIndex: number): void;
  (e: 'toggle-save', eventId: number): void;
  (e: 'open-quick-qr'): void;
  (e: 'choose-city'): void;
}>();

const containerEl = ref<HTMLElement | null>(null);
const trackEl = ref<HTMLElement | null>(null);
const metaEl = ref<HTMLElement | null>(null);
const failedImages = ref<Record<string, boolean>>({});
const isDragging = ref(false);

const slideCount = computed(() => props.slides.length);
const hasMultiple = computed(() => slideCount.value > 1);
const safeIndex = computed(() => {
  if (slideCount.value === 0) return 0;
  return Math.max(0, Math.min(props.activeIndex, slideCount.value - 1));
});

const displayedIndex = ref(safeIndex.value);
const displayedSlide = computed(
  () => props.slides[displayedIndex.value] ?? props.slides[safeIndex.value] ?? null,
);

let pointerActive = false;
let pointerId = -1;
let startX = 0;
let startY = 0;
let lastMoveX = 0;
let lastMoveTime = 0;
let currentVelocity = 0;
let dragAxis: 'none' | 'x' | 'y' = 'none';
let currentDx = 0;
let suppressClick = false;
let trackTween: gsap.core.Tween | null = null;
let metaTl: gsap.core.Timeline | null = null;
let lastAnimatedIndex = safeIndex.value;

defineExpose({
  containerEl,
  trackEl,
});

function statusPillFor(slide: HeroSlide): { label: string; tone: string } {
  if (slide.kind === 'agenda') {
    if (slide.agenda.kind === 'unpaid') {
      return { label: slide.agenda.badgeLabel, tone: 'pending' };
    }
    return { label: slide.agenda.badgeLabel, tone: 'ok' };
  }
  switch (slide.event.serverStatus) {
    case 'open':
      return { label: 'Pendaftaran dibuka', tone: 'ok' };
    case 'upcoming':
      return { label: 'Segera dibuka', tone: 'pending' };
    case 'sold_out':
      return { label: 'Kuota habis', tone: 'danger' };
    default:
      return { label: 'Ditutup', tone: 'neutral' };
  }
}

function slideImageSrc(slide: HeroSlide): string | null {
  if (failedImages.value[slide.key]) return null;
  const raw = slide.kind === 'agenda' ? slide.event?.coverImageUrl : slide.event.coverImageUrl;
  return resolveEventCover(raw);
}

function slideFocusPoint(slide: HeroSlide): string {
  const slug = slide.kind === 'agenda' ? slide.event?.slug || '' : slide.event.slug;
  return resolveHeroFocalPoint(slug);
}

function killMetaAnimations() {
  if (metaTl) {
    metaTl.kill();
    metaTl = null;
  }
  if (metaEl.value) {
    gsap.killTweensOf(metaEl.value);
    const items = metaEl.value.querySelectorAll('[data-hero-stagger]');
    if (items.length) gsap.killTweensOf(items);
  }
}

function killTrackAnimations() {
  if (trackTween) {
    trackTween.kill();
    trackTween = null;
  }
  if (trackEl.value) {
    gsap.killTweensOf(trackEl.value);
  }
}

function runSlideTransition(nextIdx: number, prevIdx: number, immediate = false) {
  if (!trackEl.value || slideCount.value === 0) return;

  const pct = -(nextIdx * 100) / Math.max(1, slideCount.value);
  const reduced = immediate || prefersReducedMotion();

  killTrackAnimations();
  killMetaAnimations();

  if (reduced) {
    displayedIndex.value = nextIdx;
    gsap.set(trackEl.value, { xPercent: pct, force3D: true });
    if (metaEl.value) {
      gsap.set(metaEl.value, { opacity: 1, x: 0, y: 0, clearProps: 'transform,opacity' });
      const items = metaEl.value.querySelectorAll('[data-hero-stagger]');
      if (items.length) gsap.set(items, { opacity: 1, y: 0, clearProps: 'transform,opacity' });
    }
    return;
  }

  const direction = nextIdx >= prevIdx ? 1 : -1;
  const trackDuration = Math.max(0.3, Math.min(0.44, 0.42 - Math.min(currentVelocity, 1) * 0.12));

  trackTween = gsap.to(trackEl.value, {
    xPercent: pct,
    duration: trackDuration,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });

  // Subtle horizontal focal parallax on incoming photo
  const slides = trackEl.value.querySelectorAll<HTMLElement>('.hero-slide');
  const incomingImg = slides[nextIdx]?.querySelector<HTMLElement>('.home-hero__media');
  if (incomingImg) {
    gsap.killTweensOf(incomingImg);
    gsap.fromTo(
      incomingImg,
      { xPercent: direction * -5 },
      {
        xPercent: 0,
        duration: 0.44,
        ease: 'expo.out',
        force3D: true,
        clearProps: 'transform',
      },
    );
  }

  if (!metaEl.value) {
    displayedIndex.value = nextIdx;
    return;
  }

  const staggerIn = async () => {
    await nextTick();
    if (!metaEl.value) return;
    gsap.set(metaEl.value, { opacity: 1, x: 0, y: 0 });
    const items = metaEl.value.querySelectorAll<HTMLElement>('[data-hero-stagger]');
    if (items.length === 0) return;

    metaTl = gsap.timeline();
    metaTl.fromTo(
      items,
      { y: 10, opacity: 0 },
      {
        y: 0,
        opacity: 1,
        duration: 0.26,
        stagger: 0.035,
        ease: 'power3.out',
        force3D: true,
        clearProps: 'transform,opacity',
      },
    );
  };

  // If already mid-fade or index diverged, skip fade-out and bring incoming text in immediately
  if (displayedIndex.value === nextIdx) {
    void staggerIn();
    return;
  }

  metaTl = gsap.timeline();
  metaTl.to(metaEl.value, {
    opacity: 0,
    y: -4,
    duration: 0.09,
    ease: 'power2.in',
    onComplete: () => {
      displayedIndex.value = nextIdx;
      void staggerIn();
    },
  });
}

function springToCurrentSlide() {
  if (!trackEl.value || slideCount.value === 0) return;
  const pct = -(safeIndex.value * 100) / Math.max(1, slideCount.value);
  killTrackAnimations();

  if (prefersReducedMotion()) {
    gsap.set(trackEl.value, { xPercent: pct, force3D: true });
    if (metaEl.value) gsap.set(metaEl.value, { x: 0, opacity: 1, clearProps: 'transform,opacity' });
    return;
  }

  trackTween = gsap.to(trackEl.value, {
    xPercent: pct,
    duration: 0.32,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });
  if (metaEl.value) {
    gsap.to(metaEl.value, {
      x: 0,
      opacity: 1,
      duration: 0.22,
      ease: 'power2.out',
      force3D: true,
      clearProps: 'transform,opacity',
    });
  }
}

function selectSlide(next: number) {
  if (slideCount.value === 0) return;
  const clamped = Math.max(0, Math.min(next, slideCount.value - 1));
  if (clamped !== safeIndex.value) {
    emit('update:activeIndex', clamped);
  } else {
    springToCurrentSlide();
  }
}

function onPrev() {
  if (!hasMultiple.value) return;
  currentVelocity = 0;
  const prevIdx = safeIndex.value <= 0 ? slideCount.value - 1 : safeIndex.value - 1;
  selectSlide(prevIdx);
}

function onNext() {
  if (!hasMultiple.value) return;
  currentVelocity = 0;
  const nextIdx = safeIndex.value >= slideCount.value - 1 ? 0 : safeIndex.value + 1;
  selectSlide(nextIdx);
}

function onPointerDown(ev: PointerEvent) {
  if (!hasMultiple.value) return;
  if (ev.pointerType === 'mouse' && ev.button !== 0) return;
  if ((ev.target as HTMLElement | null)?.closest('a, button')) return;
  if (typeof window !== 'undefined' && (ev.clientX < 24 || ev.clientX > window.innerWidth - 24)) {
    return;
  }

  pointerActive = true;
  pointerId = ev.pointerId;
  startX = ev.clientX;
  startY = ev.clientY;
  lastMoveX = ev.clientX;
  lastMoveTime = performance.now();
  currentVelocity = 0;
  dragAxis = 'none';
  currentDx = 0;
}

function onPointerMove(ev: PointerEvent) {
  if (!pointerActive || ev.pointerId !== pointerId) return;
  const dx = ev.clientX - startX;
  const dy = ev.clientY - startY;

  if (dragAxis === 'none') {
    if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
    if (Math.abs(dx) > Math.abs(dy) * 1.25) {
      dragAxis = 'x';
      isDragging.value = true;
      killTrackAnimations();
      try {
        containerEl.value?.setPointerCapture?.(ev.pointerId);
      } catch {
        // Synthetic pointer events in automated browsers may not support capture
      }
    } else {
      dragAxis = 'y';
      pointerActive = false;
      return;
    }
  }

  if (dragAxis !== 'x' || !trackEl.value || !containerEl.value) return;

  const now = performance.now();
  const dt = now - lastMoveTime;
  if (dt > 4) {
    currentVelocity = Math.abs(ev.clientX - lastMoveX) / dt;
    lastMoveX = ev.clientX;
    lastMoveTime = now;
  }

  currentDx = dx;
  const width = Math.max(containerEl.value.clientWidth, 1);
  const basePct = -(safeIndex.value * 100) / slideCount.value;
  const atStart = safeIndex.value === 0 && dx > 0;
  const atEnd = safeIndex.value === slideCount.value - 1 && dx < 0;
  const damp = atStart || atEnd ? 0.28 : 1;
  const deltaPct = ((dx * damp) / width) * (100 / slideCount.value);

  gsap.set(trackEl.value, { xPercent: basePct + deltaPct, force3D: true });

  if (metaEl.value && !prefersReducedMotion()) {
    const ratio = Math.min(1, Math.abs(dx) / (width * 0.45));
    gsap.set(metaEl.value, {
      x: dx * 0.1 * damp,
      opacity: Math.max(0.45, 1 - ratio * 0.55),
      force3D: true,
    });
  }
}

function finishDrag(ev: PointerEvent) {
  if (!pointerActive || ev.pointerId !== pointerId) return;
  pointerActive = false;

  if (dragAxis === 'x') {
    try {
      if (containerEl.value?.hasPointerCapture?.(ev.pointerId)) {
        containerEl.value.releasePointerCapture(ev.pointerId);
      }
    } catch {
      // Ignore capture cleanup failure
    }
  }

  isDragging.value = false;
  if (dragAxis !== 'x') {
    dragAxis = 'none';
    return;
  }

  const width = Math.max(containerEl.value?.clientWidth || 390, 1);
  const passedThreshold =
    Math.abs(currentDx) > width * 0.18 || (Math.abs(currentDx) > 24 && currentVelocity > 0.36);

  if (Math.abs(currentDx) > 10) {
    suppressClick = true;
    setTimeout(() => {
      suppressClick = false;
    }, 120);
  }

  if (passedThreshold && currentDx < 0 && safeIndex.value < slideCount.value - 1) {
    selectSlide(safeIndex.value + 1);
  } else if (passedThreshold && currentDx > 0 && safeIndex.value > 0) {
    selectSlide(safeIndex.value - 1);
  } else {
    springToCurrentSlide();
  }

  dragAxis = 'none';
  currentDx = 0;
  currentVelocity = 0;
}

function onClickCapture(ev: MouseEvent) {
  if (suppressClick) {
    ev.preventDefault();
    ev.stopPropagation();
  }
}

function onKeydown(ev: KeyboardEvent) {
  if (!hasMultiple.value) return;
  if (ev.key === 'ArrowLeft') {
    ev.preventDefault();
    onPrev();
  } else if (ev.key === 'ArrowRight') {
    ev.preventDefault();
    onNext();
  }
}

function onToggleBookmark(ev: MouseEvent, eventId: number) {
  animateBookmarkPop(ev.currentTarget as HTMLElement);
  emit('toggle-save', eventId);
}

watch(
  () => [safeIndex.value, slideCount.value] as const,
  ([nextIdx, count], prev) => {
    if (!count) return;
    if (!trackEl.value) {
      displayedIndex.value = nextIdx;
      lastAnimatedIndex = nextIdx;
      return;
    }
    const isInitial = prev === undefined;
    const prevIdx = isInitial ? nextIdx : lastAnimatedIndex;
    lastAnimatedIndex = nextIdx;

    if (isInitial || nextIdx === prevIdx) {
      displayedIndex.value = nextIdx;
      const pct = -(nextIdx * 100) / Math.max(1, count);
      gsap.set(trackEl.value, { xPercent: pct, force3D: true });
      return;
    }

    runSlideTransition(nextIdx, prevIdx, false);
  },
  { flush: 'post' },
);

onMounted(() => {
  displayedIndex.value = safeIndex.value;
  lastAnimatedIndex = safeIndex.value;
  if (trackEl.value && slideCount.value > 0) {
    const pct = -(safeIndex.value * 100) / slideCount.value;
    gsap.set(trackEl.value, { xPercent: pct, force3D: true });
  }
});

onBeforeUnmount(() => {
  killTrackAnimations();
  killMetaAnimations();
});
</script>

<template>
  <section
    v-if="slides.length > 0 && displayedSlide"
    ref="containerEl"
    class="home-hero"
    :class="{ 'is-draggable': hasMultiple, 'is-dragging': isDragging }"
    tabindex="0"
    aria-roledescription="carousel"
    aria-label="Sorotan event lari"
    @keydown="onKeydown"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="finishDrag"
    @pointercancel="finishDrag"
    @click.capture="onClickCapture"
  >
    <div
      ref="trackEl"
      class="hero-track"
      :style="{ width: `${slides.length * 100}%` }"
    >
      <div
        v-for="(slide, idx) in slides"
        :key="slide.key"
        class="hero-slide"
        :aria-hidden="idx !== safeIndex"
      >
        <img
          v-if="slideImageSrc(slide)"
          :src="slideImageSrc(slide)!"
          :alt="slide.kind === 'agenda' ? slide.agenda.title : slide.event.name"
          class="home-hero__media"
          :style="{ '--hero-focus': slideFocusPoint(slide) }"
          :loading="idx <= 1 ? 'eager' : 'lazy'"
          :fetchpriority="idx === 0 ? 'high' : 'auto'"
          draggable="false"
          @error="failedImages[slide.key] = true"
        />
        <div
          v-else
          class="hero-fallback-surface"
          :style="{
            '--fallback-accent': (slide.kind === 'event' ? slide.event.accentColor : slide.event?.accentColor) || '#FF5365',
          }"
        ></div>
      </div>
    </div>

    <div class="hero-scrim" aria-hidden="true"></div>

    <div class="home-hero__copy">
      <div class="hero-copy-inner">
        <div ref="metaEl" class="hero-meta-block">
          <div data-hero-stagger class="hero-pill-row">
            <span class="status-pill" :class="statusPillFor(displayedSlide).tone">
              {{ statusPillFor(displayedSlide).label }}
            </span>
            <span v-if="displayedSlide.kind === 'event'" class="terrain-chip">
              {{ displayedSlide.event.terrainLabel }}
            </span>
          </div>

          <template v-if="displayedSlide.kind === 'agenda'">
            <h1 data-hero-stagger class="hero-title" data-page-heading tabindex="-1">
              {{ displayedSlide.agenda.title }}
            </h1>
            <p data-hero-stagger class="hero-subtitle tabular-nums">
              {{ displayedSlide.agenda.subtitle }}
            </p>
            <p data-hero-stagger class="hero-detail-line tabular-nums">
              {{ displayedSlide.announcementBody || displayedSlide.agenda.detailLine }}
            </p>

            <div data-hero-stagger class="hero-action-row">
              <button
                v-if="displayedSlide.agenda.canQuickQr"
                type="button"
                class="hero-primary-btn"
                @click="emit('open-quick-qr')"
              >
                <AppIcon name="qr" :size="20" />
                <span>Buka QR tiket</span>
              </button>
              <Link
                v-else
                :href="displayedSlide.agenda.ctaHref"
                class="hero-primary-btn"
              >
                <span>{{ displayedSlide.agenda.ctaLabel }}</span>
                <AppIcon name="chevron-right" :size="19" />
              </Link>

              <Link
                :href="displayedSlide.agenda.ctaHref"
                class="hero-secondary-pill"
              >
                Detail tiket
              </Link>
            </div>
          </template>

          <template v-else>
            <h1 data-hero-stagger class="hero-title" data-page-heading tabindex="-1">
              {{ displayedSlide.event.name }}
            </h1>
            <p data-hero-stagger class="hero-subtitle tabular-nums">
              {{ displayedSlide.event.sessionDateLabel }} &middot; {{ displayedSlide.event.city }} &middot;
              {{ displayedSlide.event.categorySummary }}
            </p>
            <p data-hero-stagger class="hero-detail-line tabular-nums">
              {{ displayedSlide.event.organizerName }} &middot; {{ displayedSlide.event.lowestPriceLabel }}
            </p>

            <div data-hero-stagger class="hero-action-row">
              <Link
                :href="`/event/${displayedSlide.event.slug}`"
                class="hero-primary-btn"
              >
                <span>Lihat event</span>
              </Link>

              <button
                type="button"
                class="hero-save-btn"
                :class="{ 'is-saved': displayedSlide.event.saved }"
                :aria-label="displayedSlide.event.saved ? `Hapus simpanan ${displayedSlide.event.name}` : `Simpan ${displayedSlide.event.name}`"
                :aria-pressed="displayedSlide.event.saved"
                @click="(e) => onToggleBookmark(e, displayedSlide.kind === 'event' ? displayedSlide.event.id : 0)"
              >
                <AppIcon :name="displayedSlide.event.saved ? 'bookmark-filled' : 'bookmark'" :size="20" />
              </button>
            </div>
          </template>
        </div>

        <div v-if="hasMultiple" class="hero-slider-controls">
          <div class="slider-dots" role="tablist" aria-label="Pilih sorotan event">
            <button
              v-for="(slide, idx) in slides"
              :key="`dot-${slide.key}`"
              type="button"
              role="tab"
              class="slider-dot"
              :class="{ 'is-active': idx === safeIndex }"
              :aria-selected="idx === safeIndex"
              :aria-label="`Event ${idx + 1} dari ${slides.length}`"
              @click="selectSlide(idx)"
            ></button>
            <span class="slider-count tabular-nums" aria-live="polite">
              {{ safeIndex + 1 }} / {{ slides.length }}
            </span>
          </div>

          <div class="slider-arrows">
            <button
              type="button"
              class="slider-arrow-btn"
              aria-label="Event sebelumnya"
              @click="onPrev"
            >
              <AppIcon name="chevron-left" :size="18" />
            </button>
            <button
              type="button"
              class="slider-arrow-btn"
              aria-label="Event berikutnya"
              @click="onNext"
            >
              <AppIcon name="chevron-right" :size="18" />
            </button>
          </div>
        </div>
      </div>
    </div>
  </section>

  <section v-else class="hero-empty-fallback surface-card">
    <h1 class="hero-empty-title" data-page-heading tabindex="-1">
      {{
        emptyCityLabel
          ? `Belum ada event di ${emptyCityLabel}`
          : 'Belum ada event terpublikasi saat ini'
      }}
    </h1>
    <p class="hero-empty-copy">
      {{
        emptyCityLabel
          ? 'Kota tetap dipertahankan agar tidak berubah diam-diam. Pilih kota lain atau ubah tanggal.'
          : 'Lihat daftar event mendatang di Jelajah atau sesuaikan pilihan kotamu.'
      }}
    </p>
    <div class="hero-action-row">
      <button type="button" class="hero-primary-btn" @click="emit('choose-city')">
        Pilih kota
      </button>
      <Link href="/jelajah" class="hero-secondary-pill">Ubah tanggal di Jelajah</Link>
    </div>
  </section>
</template>

<style scoped>
.home-hero {
  position: relative;
  isolation: isolate;
  overflow: clip;
  width: 100%;
  min-height: clamp(380px, 60svh, 660px);
  display: grid;
  align-items: end;
  background: var(--canvas);
  touch-action: pan-y pinch-zoom;
  outline: none;
}

.home-hero.is-draggable {
  cursor: grab;
}

.home-hero.is-dragging {
  cursor: grabbing;
}

@media (max-height: 640px) {
  .home-hero {
    min-height: 340px;
  }
}

.hero-track {
  position: absolute;
  top: 0;
  left: 0;
  height: 100%;
  display: flex;
  z-index: -2;
  will-change: transform;
}

.hero-slide {
  flex: 1 0 0%;
  position: relative;
  width: 100%;
  height: 100%;
  overflow: hidden;
}

.home-hero__media {
  position: absolute;
  inset: -4% 0;
  width: 100%;
  height: 108%;
  object-fit: cover;
  object-position: var(--hero-focus, 50% 30%);
  pointer-events: none;
  user-select: none;
  will-change: transform;
}

.hero-fallback-surface {
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 72% 24%, color-mix(in srgb, var(--fallback-accent, #ff5365) 36%, transparent), transparent 55%),
    linear-gradient(155deg, #1f1b28 0%, #0d0d12 72%, #09090c 100%);
}

.hero-scrim {
  position: absolute;
  inset: 0;
  z-index: -1;
  pointer-events: none;
  background:
    linear-gradient(to bottom, rgb(0 0 0 / 0.62), transparent 32%),
    linear-gradient(
      to bottom,
      transparent 28%,
      rgb(9 9 12 / 0.48) 52%,
      rgb(9 9 12 / 0.90) 82%,
      var(--canvas) 100%
    );
}

.home-hero__copy {
  position: relative;
  width: 100%;
  padding: calc(82px + var(--safe-top)) var(--gutter) 14px;
}

.hero-copy-inner {
  max-width: 1200px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.hero-meta-block {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 8px;
  max-width: 560px;
  will-change: transform, opacity;
}

.hero-pill-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.terrain-chip {
  font-size: 12px;
  font-weight: 700;
  padding: 4px 10px;
  border-radius: 999px;
  background: rgba(9, 9, 12, 0.65);
  border: 1px solid rgba(250, 250, 252, 0.18);
  color: var(--ink);
}

.hero-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(32px, 8.2vw, 40px);
  font-weight: 800;
  line-height: 1.08;
  letter-spacing: -0.025em;
  color: var(--ink);
  text-shadow: 0 2px 16px rgb(0 0 0 / 45%);
}

.hero-subtitle {
  margin: 0;
  font-size: 15px;
  font-weight: 600;
  line-height: 21px;
  color: var(--ink);
}

.hero-detail-line {
  margin: 0;
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.hero-action-row {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  margin-top: 4px;
}

.hero-primary-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 54px;
  padding: 0 24px;
  border: none;
  border-radius: 999px;
  background: #fafafc;
  color: #09090c;
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 800;
  text-decoration: none;
  cursor: pointer;
  box-shadow: 0 8px 24px rgb(0 0 0 / 35%);
  transition: transform 140ms var(--ease-enter), background-color 140ms ease;
}

.hero-primary-btn:hover {
  background: #ffffff;
}

.hero-primary-btn:active {
  transform: scale(0.975);
}

.hero-secondary-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 54px;
  padding: 0 18px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.24);
  background: rgba(23, 23, 28, 0.72);
  color: var(--ink);
  font-size: 15px;
  font-weight: 700;
  text-decoration: none;
  transition: transform 140ms var(--ease-enter), background-color 140ms ease;
}

.hero-secondary-pill:active {
  transform: scale(0.975);
}

.hero-save-btn {
  display: grid;
  place-items: center;
  width: 54px;
  height: 54px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.24);
  background: rgba(23, 23, 28, 0.72);
  color: var(--ink);
  cursor: pointer;
  transition: border-color 140ms ease, color 140ms ease;
}

.hero-save-btn.is-saved {
  color: var(--accent);
  border-color: rgba(255, 83, 101, 0.55);
}

.hero-slider-controls {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 48px;
}

.slider-dots {
  display: flex;
  align-items: center;
  gap: 6px;
}

.slider-dot {
  position: relative;
  height: 6px;
  width: 8px;
  padding: 0;
  border: none;
  border-radius: 999px;
  background: rgba(250, 250, 252, 0.34);
  cursor: pointer;
  transition: width 240ms var(--ease-enter), background-color 180ms ease;
}

.slider-dot::after {
  content: "";
  position: absolute;
  inset: -14px -4px;
}

.slider-dot.is-active {
  width: 22px;
  background: var(--ink);
}

.slider-count {
  margin-left: 8px;
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}

.slider-arrows {
  display: flex;
  align-items: center;
  gap: 6px;
}

.slider-arrow-btn {
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.16);
  background: rgba(23, 23, 28, 0.65);
  color: var(--ink);
  cursor: pointer;
  transition: transform 140ms var(--ease-enter), background-color 140ms ease;
}

.slider-arrow-btn:hover {
  background: rgba(36, 36, 44, 0.9);
}

.slider-arrow-btn:active {
  transform: scale(0.95);
}

.hero-empty-fallback {
  margin: calc(74px + var(--safe-top)) var(--gutter) 0;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.hero-empty-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 26px;
  font-weight: 800;
}

.hero-empty-copy {
  margin: 0;
  font-size: 14px;
  color: var(--muted);
}

@media (min-width: 960px) {
  .home-hero {
    min-height: clamp(460px, 64svh, 620px);
    margin: 16px 16px 0 0;
    border-radius: 28px;
    border: 1px solid rgba(250, 250, 252, 0.08);
  }

  .home-hero__media {
    object-position: 68% 30%;
  }

  .hero-scrim {
    background:
      linear-gradient(to right, rgb(9 9 12 / 0.88) 0%, rgb(9 9 12 / 0.54) 44%, transparent 74%),
      linear-gradient(
        to bottom,
        rgb(0 0 0 / 0.42),
        transparent 32%,
        rgb(9 9 12 / 0.72) 78%,
        var(--canvas) 100%
      );
  }
}
</style>
