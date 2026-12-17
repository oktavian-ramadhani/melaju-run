<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import { prefersReducedMotion } from '../composables/useGsapMotion';
import AppIcon from '../components/AppIcon.vue';
import gsap from 'gsap';

const slides = [
  {
    title: 'Mulai dari kotamu.',
    body: 'Pilih kota, tanggal, dan jarak yang kamu suka.',
    cover: '/images/covers/solo-pagi.png',
    kicker: 'Jalan kota di pagi hari',
  },
  {
    title: 'Siap sebelum start.',
    body: 'Cek jadwal pengambilan race pack dan buka tiketmu.',
    cover: '/images/covers/testrun-bandung.png',
    kicker: 'BIB & QR race pack',
  },
  {
    title: 'Simpan cerita larimu.',
    body: 'Lihat kembali event yang pernah kamu ikuti.',
    cover: '/images/covers/merbabu-trail.png',
    kicker: 'Jejak lintasan',
  },
];

const index = ref(0);
const displayedIndex = ref(0);
const currentSlide = computed(() => slides[displayedIndex.value] ?? slides[0]);

const viewportEl = ref<HTMLElement | null>(null);
const trackEl = ref<HTMLElement | null>(null);
const copyBlockEl = ref<HTMLElement | null>(null);

let pointerId = -1;
let startX = 0;
let startY = 0;
let lastX = 0;
let lastTime = 0;
let velocity = 0;
let dragAxis: 'none' | 'x' | 'y' = 'none';
let currentDx = 0;
let trackTween: gsap.core.Tween | null = null;
let copyTl: gsap.core.Timeline | null = null;

function skipToHome() {
  router.post('/intro/selesai', { next: '/home' });
}

function animateToIndex(nextIdx: number) {
  if (!trackEl.value) return;
  const pct = -(nextIdx * 100) / slides.length;
  trackTween?.kill();
  copyTl?.kill();

  if (prefersReducedMotion()) {
    displayedIndex.value = nextIdx;
    gsap.set(trackEl.value, { xPercent: pct, force3D: true });
    if (copyBlockEl.value) {
      gsap.set(copyBlockEl.value, { opacity: 1, y: 0, clearProps: 'transform,opacity' });
    }
    return;
  }

  trackTween = gsap.to(trackEl.value, {
    xPercent: pct,
    duration: 0.36,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });

  if (copyBlockEl.value) {
    copyTl = gsap.timeline();
    copyTl.to(copyBlockEl.value, {
      opacity: 0,
      y: -4,
      duration: 0.08,
      ease: 'power2.in',
      onComplete: () => {
        displayedIndex.value = nextIdx;
        void nextTick(() => {
          if (!copyBlockEl.value) return;
          gsap.fromTo(
            copyBlockEl.value,
            { opacity: 0, y: 8 },
            {
              opacity: 1,
              y: 0,
              duration: 0.24,
              ease: 'power3.out',
              force3D: true,
              clearProps: 'transform,opacity',
            },
          );
        });
      },
    });
  } else {
    displayedIndex.value = nextIdx;
  }
}

function goNext() {
  if (index.value < slides.length - 1) {
    index.value += 1;
  }
}

function goBack() {
  if (index.value > 0) {
    index.value -= 1;
  }
}

function onPointerDown(ev: PointerEvent) {
  if (ev.pointerType === 'mouse' && ev.button !== 0) return;
  if (typeof window !== 'undefined' && (ev.clientX < 24 || ev.clientX > window.innerWidth - 24)) {
    return;
  }
  pointerId = ev.pointerId;
  startX = ev.clientX;
  startY = ev.clientY;
  lastX = ev.clientX;
  lastTime = performance.now();
  velocity = 0;
  dragAxis = 'none';
  currentDx = 0;
}

function onPointerMove(ev: PointerEvent) {
  if (pointerId !== ev.pointerId || !trackEl.value || !viewportEl.value) return;
  const dx = ev.clientX - startX;
  const dy = ev.clientY - startY;

  if (dragAxis === 'none') {
    if (Math.abs(dx) < 8 && Math.abs(dy) < 8) return;
    if (Math.abs(dx) > Math.abs(dy) * 1.25) {
      dragAxis = 'x';
      trackTween?.kill();
      try {
        viewportEl.value.setPointerCapture?.(ev.pointerId);
      } catch {
        // Ignore synthetic event failure
      }
    } else {
      dragAxis = 'y';
      pointerId = -1;
      return;
    }
  }

  if (dragAxis !== 'x') return;
  const now = performance.now();
  const dt = now - lastTime;
  if (dt > 4) {
    velocity = Math.abs(ev.clientX - lastX) / dt;
    lastX = ev.clientX;
    lastTime = now;
  }

  currentDx = dx;
  const width = Math.max(viewportEl.value.clientWidth, 1);
  const basePct = -(index.value * 100) / slides.length;
  const atEdge = (index.value === 0 && dx > 0) || (index.value === slides.length - 1 && dx < 0);
  const damp = atEdge ? 0.28 : 1;
  const deltaPct = ((dx * damp) / width) * (100 / slides.length);
  gsap.set(trackEl.value, { xPercent: basePct + deltaPct, force3D: true });
}

function onPointerUp(ev: PointerEvent) {
  if (pointerId !== ev.pointerId) return;
  pointerId = -1;
  if (dragAxis === 'x') {
    try {
      if (viewportEl.value?.hasPointerCapture?.(ev.pointerId)) {
        viewportEl.value.releasePointerCapture(ev.pointerId);
      }
    } catch {
      // Ignore release failure
    }
  } else {
    dragAxis = 'none';
    return;
  }

  dragAxis = 'none';
  const width = Math.max(viewportEl.value?.clientWidth || 390, 1);
  const committed = Math.abs(currentDx) > width * 0.18 || (Math.abs(currentDx) > 24 && velocity > 0.36);
  const dx = currentDx;
  currentDx = 0;

  if (committed && dx < 0 && index.value < slides.length - 1) {
    index.value += 1;
  } else if (committed && dx > 0 && index.value > 0) {
    index.value -= 1;
  } else {
    animateToIndex(index.value);
  }
}

watch(index, (nextIdx) => {
  animateToIndex(nextIdx);
});

onMounted(() => {
  if (trackEl.value) {
    gsap.set(trackEl.value, { xPercent: -(index.value * 100) / slides.length, force3D: true });
  }
});

onBeforeUnmount(() => {
  trackTween?.kill();
  copyTl?.kill();
});
</script>

<template>
  <div class="intro-stage">
    <div class="intro-inner">
      <header class="intro-top">
        <button
          v-if="index > 0"
          type="button"
          class="icon-btn"
          aria-label="Halaman sebelumnya"
          @click="goBack"
        >
          <AppIcon name="back" :size="20" />
        </button>
        <span v-else class="intro-spacer"></span>

        <button type="button" class="btn-ghost" @click="skipToHome">Lewati</button>
      </header>

      <div
        ref="viewportEl"
        class="intro-photo-frame"
        @pointerdown="onPointerDown"
        @pointermove="onPointerMove"
        @pointerup="onPointerUp"
        @pointercancel="onPointerUp"
      >
        <div
          ref="trackEl"
          class="intro-track"
          :style="{ width: `${slides.length * 100}%` }"
        >
          <div
            v-for="s in slides"
            :key="s.title"
            class="intro-slide"
          >
            <img :src="s.cover" :alt="s.kicker" class="intro-photo" draggable="false" />
          </div>
        </div>
        <div class="intro-photo-scrim"></div>
        <div class="intro-photo-caption">{{ currentSlide.kicker }}</div>
      </div>

      <div class="intro-indicators" role="tablist" aria-label="Urutan pengenalan">
        <button
          v-for="(s, idx) in slides"
          :key="s.title"
          type="button"
          role="tab"
          class="intro-dot"
          :class="{ 'is-active': idx === index }"
          :aria-label="`Langkah ${idx + 1}: ${s.title}`"
          :aria-selected="idx === index"
          @click="index = idx"
        ></button>
      </div>

      <div ref="copyBlockEl" class="intro-copy-block">
        <h1 class="screen-title" data-page-heading tabindex="-1">{{ currentSlide.title }}</h1>
        <p class="intro-body">{{ currentSlide.body }}</p>
      </div>

      <div class="intro-actions">
        <template v-if="index < slides.length - 1">
          <button type="button" class="btn-primary full-btn" @click="goNext">
            <span>Lanjut</span>
            <AppIcon name="chevron-right" :size="20" />
          </button>
        </template>
        <template v-else>
          <Link href="/daftar" class="btn-primary full-btn">Buat akun</Link>
          <button type="button" class="btn-secondary full-btn" @click="skipToHome">
            Jelajah dulu
          </button>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.intro-stage {
  min-height: 100dvh;
  background: var(--canvas);
  display: flex;
  flex-direction: column;
}

.intro-inner {
  flex: 1;
  width: 100%;
  max-width: 540px;
  margin-inline: auto;
  padding: max(12px, var(--safe-top)) var(--gutter) max(24px, var(--safe-bottom));
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.intro-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 48px;
}

.intro-spacer {
  width: 48px;
}

.intro-photo-frame {
  position: relative;
  height: clamp(240px, 52dvh, 440px);
  border-radius: var(--radius-photo);
  overflow: hidden;
  background: var(--surface);
  border: 1px solid var(--border);
  touch-action: pan-y pinch-zoom;
  cursor: grab;
}

.intro-photo-frame:active {
  cursor: grabbing;
}

.intro-track {
  position: relative;
  height: 100%;
  display: flex;
  will-change: transform;
}

.intro-slide {
  flex: 1 0 0%;
  height: 100%;
}

.intro-photo {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 28%;
  display: block;
  pointer-events: none;
  user-select: none;
}

.intro-photo-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, transparent 50%, rgba(9, 9, 12, 0.78) 100%);
  pointer-events: none;
}

.intro-photo-caption {
  position: absolute;
  left: 18px;
  bottom: 14px;
  font-size: 13px;
  font-weight: 600;
  color: var(--muted);
  pointer-events: none;
}

.intro-indicators {
  display: flex;
  align-items: center;
  gap: 8px;
}

.intro-dot {
  position: relative;
  width: 10px;
  height: 5px;
  padding: 0;
  border: none;
  border-radius: 999px;
  background: rgba(183, 183, 194, 0.32);
  cursor: pointer;
  transition: width 240ms var(--ease-enter), background-color 180ms ease;
}

.intro-dot::after {
  content: "";
  position: absolute;
  inset: -14px -4px;
}

.intro-dot.is-active {
  width: 26px;
  background: var(--accent);
}

.intro-copy-block {
  min-height: 92px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  will-change: transform, opacity;
}

.intro-body {
  margin: 0;
  font-size: 16px;
  line-height: 24px;
  color: var(--muted);
}

.intro-actions {
  margin-top: auto;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.full-btn {
  width: 100%;
}
</style>
