<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import gsap from 'gsap';
import AppIcon from '../AppIcon.vue';
import BrandMark from '../BrandMark.vue';
import { prefersReducedMotion } from '../../composables/useGsapMotion';
import {
  consumeAuthTransition,
  getAuthOriginUrl,
  getSessionAuthArtwork,
  prepareAuthSwitch,
} from '../../composables/useAuthFlow';

const props = withDefaults(
  defineProps<{
    artworkVariant?: 'login' | 'compact';
    mode?: 'login' | 'register' | 'recover';
    heroPhoto?: string;
    heroEyebrow?: string;
    heroHeadline?: string;
    heroCaption?: string;
    showModeTabs?: boolean;
    loginHref?: string;
    registerHref?: string;
    fallbackBackHref?: string;
    backHref?: string;
    backLabel?: string;
  }>(),
  {
    artworkVariant: 'login',
    mode: 'login',
    heroPhoto: undefined,
    heroEyebrow: 'MELAJU RUNNER ID',
    heroHeadline: 'SETIAP LANGKAH PUNYA CERITA.',
    heroCaption: 'Simpan tiket QR, nomor BIB, dan perjalanan larimu di satu tempat.',
    showModeTabs: false,
    loginHref: '/masuk',
    registerHref: '/daftar',
    fallbackBackHref: '/home',
    backHref: undefined,
    backLabel: 'Kembali',
  },
);

const headerLockupRef = ref<HTMLElement | null>(null);
const contentWrapRef = ref<HTMLElement | null>(null);
const heroStage = ref<'primary' | 'fallback' | 'none'>('primary');
const fallbackArtwork = getSessionAuthArtwork();

const primaryHeroPhoto = computed(() => {
  if (props.heroPhoto) return props.heroPhoto;
  if (props.mode === 'register') return '/images/covers/merbabu-trail.png';
  if (props.mode === 'recover') return '/images/covers/testrun-bandung.png';
  return '/images/covers/solo-pagi.png';
});

const resolvedHeroPhoto = computed(() => {
  if (heroStage.value === 'none') return '';
  if (heroStage.value === 'primary') return primaryHeroPhoto.value;
  return fallbackArtwork || '';
});

function handleHeroError() {
  if (heroStage.value === 'primary' && fallbackArtwork) {
    heroStage.value = 'fallback';
    return;
  }
  heroStage.value = 'none';
}

let ctx: gsap.Context | null = null;

function handleBack() {
  if (props.backHref) {
    router.visit(props.backHref);
    return;
  }
  const origin = getAuthOriginUrl();
  if (origin) {
    router.visit(origin);
    return;
  }
  router.visit(props.fallbackBackHref || '/home');
}

onMounted(() => {
  const { intent, rect } = consumeAuthTransition();
  if (prefersReducedMotion()) return;

  ctx = gsap.context(() => {
    if (intent === 'welcome-to-auth' && rect && headerLockupRef.value) {
      const targetRect = headerLockupRef.value.getBoundingClientRect();
      if (targetRect.width > 0) {
        const dx = rect.left + rect.width / 2 - (targetRect.left + targetRect.width / 2);
        const dy = rect.top + rect.height / 2 - (targetRect.top + targetRect.height / 2);
        const scaleFrom = Math.max(0.65, Math.min(1.85, rect.width / targetRect.width));

        gsap.fromTo(
          headerLockupRef.value,
          { x: dx, y: dy, scale: scaleFrom },
          {
            x: 0,
            y: 0,
            scale: 1,
            duration: 0.32,
            ease: 'power3.out',
            force3D: true,
            clearProps: 'transform',
          },
        );
      }
      if (contentWrapRef.value) {
        gsap.fromTo(
          contentWrapRef.value,
          { opacity: 0.01 },
          { opacity: 1, duration: 0.2, ease: 'power2.out', clearProps: 'opacity' },
        );
      }
      return;
    }

    if (intent === 'auth-switch' && contentWrapRef.value) {
      gsap.fromTo(
        contentWrapRef.value,
        { opacity: 0, y: 10 },
        {
          opacity: 1,
          y: 0,
          duration: 0.22,
          ease: 'power3.out',
          force3D: true,
          clearProps: 'transform,opacity',
        },
      );
      return;
    }

    if (contentWrapRef.value) {
      gsap.fromTo(
        contentWrapRef.value,
        { opacity: 0, y: 12 },
        {
          opacity: 1,
          y: 0,
          duration: 0.32,
          ease: 'power3.out',
          force3D: true,
          clearProps: 'transform,opacity',
        },
      );
    }
  });
});

onBeforeUnmount(() => {
  ctx?.revert();
  ctx = null;
});
</script>

<template>
  <div class="auth-canvas" :class="[`is-${props.artworkVariant}`, `mode-${props.mode}`]">
    <aside class="auth-editorial-aside" aria-label="Suasana melaju.run">
      <div class="auth-editorial-frame">
        <img
          v-if="resolvedHeroPhoto"
          :src="resolvedHeroPhoto"
          alt=""
          aria-hidden="true"
          class="auth-editorial-photo"
          decoding="async"
          @error="handleHeroError"
        />
        <div class="auth-editorial-scrim" aria-hidden="true"></div>
        <span class="auth-editorial-watermark" aria-hidden="true">MELAJU</span>

        <div class="auth-editorial-top">
          <BrandMark variant="lockup" size="auth" />
        </div>

        <div class="auth-editorial-bottom">
          <span class="auth-editorial-eyebrow">
            <span class="auth-editorial-dot" aria-hidden="true"></span>
            <span>{{ props.heroEyebrow }}</span>
          </span>
          <h2 class="auth-editorial-headline">{{ props.heroHeadline }}</h2>
          <p class="auth-editorial-caption">{{ props.heroCaption }}</p>
          <div class="auth-editorial-corridor" aria-hidden="true">
            <span>Surakarta</span>
            <span>·</span>
            <span>Yogyakarta</span>
            <span>·</span>
            <span>Bandung</span>
          </div>
        </div>
      </div>
    </aside>

    <div class="auth-form-stage">
      <div class="auth-mobile-hero" :class="{ 'no-photo': !resolvedHeroPhoto }">
        <img
          v-if="resolvedHeroPhoto"
          :src="resolvedHeroPhoto"
          alt=""
          aria-hidden="true"
          class="auth-mobile-photo"
          decoding="async"
          @error="handleHeroError"
        />
        <div class="auth-mobile-scrim" aria-hidden="true"></div>

        <header class="auth-header">
          <button
            type="button"
            class="auth-back-btn"
            :aria-label="props.backLabel"
            @click="handleBack"
          >
            <AppIcon name="back" :size="20" />
          </button>

          <div ref="headerLockupRef" class="auth-lockup-slot">
            <BrandMark variant="lockup" size="auth" />
          </div>

          <span class="auth-header-spacer" aria-hidden="true"></span>
        </header>
      </div>

      <div class="auth-column">
        <div class="auth-desktop-topbar">
          <button
            type="button"
            class="auth-desktop-back-btn"
            :aria-label="props.backLabel"
            @click="handleBack"
          >
            <AppIcon name="back" :size="18" />
            <span>{{ props.backLabel }}</span>
          </button>
        </div>

        <div ref="contentWrapRef" class="auth-body">
          <nav v-if="props.showModeTabs" class="auth-mode-tabs" aria-label="Pilih mode akses">
            <Link
              :href="props.loginHref"
              replace
              class="auth-mode-tab"
              :class="{ 'is-active': props.mode === 'login' }"
              :aria-current="props.mode === 'login' ? 'page' : undefined"
              @click="props.mode !== 'login' && prepareAuthSwitch()"
            >
              Masuk
            </Link>
            <Link
              :href="props.registerHref"
              replace
              class="auth-mode-tab"
              :class="{ 'is-active': props.mode === 'register' }"
              :aria-current="props.mode === 'register' ? 'page' : undefined"
              @click="props.mode !== 'register' && prepareAuthSwitch()"
            >
              Buat akun
            </Link>
          </nav>

          <slot />
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.auth-canvas {
  min-height: 100vh;
  min-height: 100dvh;
  width: 100%;
  background: var(--canvas);
  color: var(--ink);
  display: flex;
  flex-direction: column;
}

.auth-editorial-aside {
  display: none;
}

.auth-form-stage {
  flex: 1 0 auto;
  display: flex;
  flex-direction: column;
  padding-bottom: calc(36px + var(--safe-bottom));
}

.auth-mobile-hero {
  position: relative;
  width: 100%;
  height: 152px;
  overflow: hidden;
  background: linear-gradient(166deg, #1b2232 0%, #10121a 70%, var(--canvas) 100%);
  flex-shrink: 0;
}

.auth-canvas.is-compact .auth-mobile-hero {
  height: 114px;
}

.auth-mobile-hero.no-photo {
  height: auto;
  background: var(--canvas);
}

.auth-mobile-photo {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 24%;
  filter: brightness(0.76) saturate(1.06);
  pointer-events: none;
}

.auth-mobile-scrim {
  position: absolute;
  inset: 0;
  background:
    linear-gradient(180deg, rgba(9, 9, 12, 0.56) 0%, rgba(9, 9, 12, 0.25) 45%, var(--canvas) 100%);
  pointer-events: none;
}

.auth-header {
  position: relative;
  z-index: 3;
  height: calc(56px + var(--safe-top));
  padding: var(--safe-top) 20px 0;
  display: grid;
  grid-template-columns: 48px minmax(0, 1fr) 48px;
  align-items: center;
}

@media (max-width: 359px) {
  .auth-header {
    padding-inline: 16px;
  }
}

.auth-back-btn {
  width: 48px;
  height: 48px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.18);
  background: rgba(9, 9, 12, 0.72);
  color: var(--ink);
  display: grid;
  place-items: center;
  cursor: pointer;
  transition: transform 90ms var(--ease-enter), background-color 140ms ease;
}

.auth-back-btn:hover {
  background: var(--raised);
}

.auth-back-btn:active {
  transform: scale(0.96);
}

.auth-lockup-slot {
  display: flex;
  align-items: center;
  justify-content: center;
}

.auth-header-spacer {
  width: 48px;
  height: 48px;
}

.auth-column {
  --auth-gutter: 20px;
  width: 100%;
  max-width: 440px;
  margin-inline: auto;
  padding-inline: var(--auth-gutter);
  display: flex;
  flex-direction: column;
}

@media (max-width: 359px) {
  .auth-column {
    --auth-gutter: 16px;
  }
}

.auth-desktop-topbar {
  display: none;
}

.auth-body {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  padding-top: 8px;
}

/* Collapse top photographic banner on short viewports / open virtual keyboards */
@media (max-width: 959px) and (max-height: 600px) {
  .auth-mobile-hero {
    height: auto;
    min-height: 60px;
    background: var(--canvas);
  }

  .auth-mobile-photo,
  .auth-mobile-scrim {
    display: none;
  }

  .auth-body {
    padding-top: 6px;
  }
}

@media (min-width: 960px) {
  .auth-canvas {
    display: grid;
    grid-template-columns: minmax(420px, 1.04fr) minmax(440px, 1fr);
    align-items: stretch;
  }

  .auth-editorial-aside {
    display: block;
    position: sticky;
    top: 0;
    height: 100vh;
    height: 100dvh;
    padding: 18px 0 18px 18px;
  }

  .auth-editorial-frame {
    position: relative;
    width: 100%;
    height: 100%;
    border-radius: 28px;
    overflow: hidden;
    border: 1px solid rgba(250, 250, 252, 0.12);
    background: linear-gradient(166deg, #1b2232 0%, #10121a 78%, var(--canvas) 100%);
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    padding: 28px;
  }

  .auth-editorial-photo {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    object-position: 50% 25%;
    filter: brightness(0.74) saturate(1.06);
    z-index: 0;
    pointer-events: none;
  }

  .auth-editorial-scrim {
    position: absolute;
    inset: 0;
    z-index: 1;
    background:
      linear-gradient(180deg, rgba(9, 9, 12, 0.56) 0%, rgba(9, 9, 12, 0.18) 40%, rgba(9, 9, 12, 0.88) 88%, #09090c 100%);
    pointer-events: none;
  }

  .auth-editorial-watermark {
    position: absolute;
    left: 24px;
    right: 24px;
    top: 18%;
    z-index: 1;
    font-family: 'Barlow Condensed', var(--font-display), sans-serif;
    font-weight: 800;
    font-size: clamp(5rem, 11vw, 8.5rem);
    line-height: 0.85;
    letter-spacing: -0.02em;
    color: rgba(250, 250, 252, 0.08);
    pointer-events: none;
    user-select: none;
  }

  .auth-editorial-top {
    position: relative;
    z-index: 2;
  }

  .auth-editorial-bottom {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: column;
    gap: 12px;
    max-width: 460px;
  }

  .auth-editorial-eyebrow {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.11em;
    color: rgba(250, 250, 252, 0.88);
  }

  .auth-editorial-dot {
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: var(--accent);
    flex-shrink: 0;
  }

  .auth-editorial-headline {
    margin: 0;
    font-family: 'Barlow Condensed', var(--font-display), sans-serif;
    font-weight: 800;
    font-size: clamp(2.6rem, 4.1vw, 3.7rem);
    line-height: 0.94;
    letter-spacing: -0.015em;
    color: var(--ink);
  }

  .auth-editorial-caption {
    margin: 0;
    font-size: 15px;
    line-height: 23px;
    color: rgba(250, 250, 252, 0.78);
  }

  .auth-editorial-corridor {
    margin-top: 6px;
    padding-top: 14px;
    border-top: 1px solid rgba(250, 250, 252, 0.14);
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 12px;
    font-weight: 600;
    color: var(--muted);
  }

  .auth-form-stage {
    justify-content: center;
    padding: 36px 28px 48px;
  }

  .auth-mobile-hero {
    display: none;
  }

  .auth-column {
    padding-inline: 0;
  }

  .auth-desktop-topbar {
    display: flex;
    align-items: center;
    margin-bottom: 24px;
  }

  .auth-desktop-back-btn {
    min-height: 44px;
    padding: 0 14px 0 10px;
    border-radius: 999px;
    border: 1px solid rgba(250, 250, 252, 0.14);
    background: #141419;
    color: var(--ink);
    font-size: 14px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    cursor: pointer;
    transition: background-color 140ms ease, border-color 140ms ease, transform 90ms var(--ease-enter);
  }

  .auth-desktop-back-btn:hover {
    background: var(--raised);
    border-color: rgba(250, 250, 252, 0.24);
  }

  .auth-desktop-back-btn:active {
    transform: scale(0.97);
  }

  .auth-body {
    padding-top: 0;
  }
}
</style>
