<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Link } from '@inertiajs/vue3';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';
import AppIcon from '../AppIcon.vue';
import BrandMark from '../BrandMark.vue';
import RunnerPosterStage from './RunnerPosterStage.vue';
import { prefersReducedMotion } from '../../composables/useGsapMotion';
import { extractDynamicPalette } from '../../services/journey/colorExtract';
import type {
  DynamicColorPalette,
  JourneySummary,
  MediaAssetRecord,
  ProfilePosterConfig,
  RunnerIdentityProfile,
} from '../../services/journey/types';

gsap.registerPlugin(ScrollTrigger);

const props = withDefaults(
  defineProps<{
    identity: RunnerIdentityProfile;
    poster: ProfilePosterConfig;
    media?: MediaAssetRecord | null;
    subjectUrl?: string | null;
    summary: JourneySummary;
    visitorPreview: boolean;
    compactStickyOnly?: boolean;
  }>(),
  {
    media: null,
    subjectUrl: null,
    compactStickyOnly: false,
  },
);

const emit = defineEmits<{
  (e: 'toggle-visitor-preview'): void;
}>();

const heroRootEl = ref<HTMLElement | null>(null);
const stageRef = ref<InstanceType<typeof RunnerPosterStage> | null>(null);
const showCompactNav = ref(props.compactStickyOnly);
const dynamicPalette = ref<DynamicColorPalette | null>(null);

let gsapCtx: gsap.Context | null = null;

const effectiveMedia = computed<MediaAssetRecord | null>(() => {
  if (props.media) return props.media;
  if (!props.subjectUrl) return null;
  return {
    id: 'fallback-avatar',
    ownerId: props.identity.ownerId,
    eventId: 'profile',
    eventName: 'Profil pelari',
    title: props.identity.displayName,
    url: props.subjectUrl,
    cutoutUrl: null,
    source: 'local_upload',
    confirmed: true,
    privateAllowed: true,
    exportAllowed: true,
  };
});

const identityPartsLine = computed(() => {
  const parts = [
    props.identity.runningType,
    props.identity.city,
    props.identity.favoriteCategory,
  ].filter(Boolean);
  return parts.join(' \u00B7 ');
});

watch(
  () => effectiveMedia.value?.url,
  async (url) => {
    dynamicPalette.value = await extractDynamicPalette(url ?? null);
  },
  { immediate: true },
);

function setupGsapParallax() {
  gsapCtx?.revert();
  gsapCtx = null;

  if (typeof window === 'undefined' || !heroRootEl.value) return;

  const root = heroRootEl.value;
  gsapCtx = gsap.context(() => {
    ScrollTrigger.create({
      trigger: root,
      start: 'bottom 112px',
      onEnter: () => {
        showCompactNav.value = true;
      },
      onLeaveBack: () => {
        showCompactNav.value = props.compactStickyOnly;
      },
      onRefresh: (self) => {
        showCompactNav.value = props.compactStickyOnly || self.progress > 0.99;
      },
    });

    if (props.poster.motion === 'static' || prefersReducedMotion()) {
      return;
    }

    const stage = stageRef.value;
    if (!stage) return;

    const layersToSettle = [stage.subjectLayerEl, stage.typoLayerEl].filter(Boolean);
    if (layersToSettle.length > 0) {
      gsap.from(layersToSettle, {
        y: 12,
        opacity: 0.85,
        duration: 0.48,
        ease: 'power3.out',
        force3D: true,
        stagger: 0.04,
        clearProps: 'transform,opacity',
      });
    }

    const scrollCfg = {
      trigger: root,
      start: 'top top',
      end: 'bottom top',
      scrub: 0.25,
    };

    if (stage.bgLayerEl) {
      gsap.to(stage.bgLayerEl, {
        y: 44,
        ease: 'none',
        force3D: true,
        scrollTrigger: scrollCfg,
      });
    }

    if (stage.typoLayerEl) {
      gsap.to(stage.typoLayerEl, {
        y: 82,
        opacity: 0.35,
        ease: 'none',
        force3D: true,
        scrollTrigger: scrollCfg,
      });
    }

    if (stage.subjectLayerEl) {
      gsap.to(stage.subjectLayerEl, {
        y: 16,
        scale: 1.03,
        ease: 'none',
        force3D: true,
        scrollTrigger: scrollCfg,
      });
    }

    const stickerNodes = root.querySelectorAll<HTMLElement>('.poster-sticker-node');
    if (stickerNodes.length > 0) {
      gsap.to(stickerNodes, {
        y: -22,
        ease: 'none',
        force3D: true,
        scrollTrigger: scrollCfg,
      });
    }
  }, root);
}

watch(
  () => [props.poster.motion, props.poster.depthEffect, props.poster.background.kind, effectiveMedia.value?.id],
  () => {
    requestAnimationFrame(() => setupGsapParallax());
  },
);

onMounted(() => {
  requestAnimationFrame(() => setupGsapParallax());
});

onBeforeUnmount(() => {
  gsapCtx?.revert();
  gsapCtx = null;
});
</script>

<template>
  <div class="poster-hero-wrap">
    <div
      class="compact-sticky-bar"
      :class="{ 'is-visible': showCompactNav }"
      :aria-hidden="!showCompactNav"
    >
      <div class="compact-bar-inner">
        <div class="compact-brand" aria-hidden="true">
          <BrandMark variant="mark" size="sm" />
        </div>
        <div class="compact-title" :aria-hidden="!showCompactNav">
          {{ identity.displayName }}
        </div>
        <div class="compact-actions">
          <Link
            v-if="!visitorPreview"
            href="/profile/appearance"
            class="icon-btn compact-btn"
            aria-label="Edit tampilan poster"
            :tabindex="showCompactNav ? 0 : -1"
          >
            <AppIcon name="sliders" :size="18" />
          </Link>
        </div>
      </div>
    </div>

    <header ref="heroRootEl" class="poster-hero-shell">
      <RunnerPosterStage
        ref="stageRef"
        :poster="poster"
        :identity="identity"
        :media="effectiveMedia"
        :dynamic-palette="dynamicPalette"
        class="poster-hero-stage"
      >
        <template #topbar>
          <div class="hero-topbar">
            <div class="topbar-left">
              <button
                type="button"
                class="ctrl-pill"
                :class="{ 'is-active': visitorPreview }"
                :aria-pressed="visitorPreview"
                @click="emit('toggle-visitor-preview')"
              >
                <AppIcon name="eye" :size="15" />
                <span>{{ visitorPreview ? 'Keluar pratinjau' : 'Pratinjau' }}</span>
              </button>
            </div>

            <div v-if="!visitorPreview" class="topbar-right">
              <Link href="/profile/appearance" class="ctrl-pill">
                <AppIcon name="sliders" :size="15" />
                <span>Edit poster</span>
              </Link>
              <Link href="/pengaturan" class="icon-btn ctrl-icon" aria-label="Pengaturan akun">
                <AppIcon name="settings" :size="18" />
              </Link>
            </div>
          </div>
        </template>

        <template #bottom>
          <div class="hero-bottom-stack">
            <div class="hero-identity-block">
              <div class="hero-badges-row">
                <span v-if="identity.isDemoData" class="status-pill pending">Data contoh</span>
              </div>

              <h1
                class="runner-full-name"
                data-page-heading
                tabindex="-1"
              >
                {{ identity.displayName }}
              </h1>

              <p v-if="identityPartsLine" class="runner-meta-line">{{ identityPartsLine }}</p>
              <p v-if="identity.bio" class="runner-bio">{{ identity.bio }}</p>
            </div>

            <div
              class="hero-stats-strip"
              aria-label="Ringkasan sepanjang masa"
            >
              <div class="stat-col">
                <strong class="stat-num tabular-nums">{{ summary.finishesCount }}</strong>
                <span class="stat-lbl">Finis</span>
              </div>
              <div class="stat-sep" aria-hidden="true"></div>
              <div class="stat-col">
                <strong class="stat-num tabular-nums">
                  {{ summary.totalDistanceKmLabel }}<span class="stat-unit"> km</span>
                </strong>
                <span class="stat-lbl">Jarak</span>
              </div>
              <div class="stat-sep" aria-hidden="true"></div>
              <div class="stat-col">
                <strong class="stat-num tabular-nums">{{ summary.medalsCount }}</strong>
                <span class="stat-lbl">Medali</span>
              </div>
            </div>

            <div class="hero-cta-row">
              <Link
                v-if="summary.finishesCount > 0 || summary.upcomingResults.length > 0"
                href="/profile/journey"
                class="btn-primary journey-cta"
              >
                <span>Lihat perjalanan</span>
                <AppIcon name="chevron-right" :size="18" />
              </Link>
              <Link v-else href="/jelajah" class="btn-primary journey-cta">
                <span>Jelajahi event</span>
                <AppIcon name="chevron-right" :size="18" />
              </Link>
            </div>
          </div>
        </template>
      </RunnerPosterStage>
    </header>
  </div>
</template>

<style scoped>
.poster-hero-wrap {
  position: relative;
}

.compact-sticky-bar {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  z-index: 32;
  padding: max(10px, var(--safe-top)) var(--gutter) 10px;
  background: rgba(9, 9, 12, 0.92);
  border-bottom: 1px solid var(--border);
  opacity: 0;
  transform: translateY(-6px);
  transition: opacity 0.2s ease, transform 0.2s ease;
  pointer-events: none;
}

.compact-sticky-bar.is-visible {
  opacity: 1;
  transform: translateY(0);
  pointer-events: auto;
}

@media (min-width: 960px) {
  .compact-sticky-bar {
    left: var(--sidebar-track);
  }
}

.compact-bar-inner {
  max-width: 1160px;
  margin-inline: auto;
  display: flex;
  align-items: center;
  gap: 10px;
}

.compact-brand {
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}

.compact-title {
  flex: 1;
  min-width: 0;
  font-family: var(--font-display);
  font-size: 1rem;
  font-weight: 700;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.compact-btn {
  min-width: 44px;
  min-height: 44px;
}

.poster-hero-shell {
  position: relative;
  width: 100%;
}

.poster-hero-stage {
  min-height: clamp(540px, 76dvh, 660px);
}

@media (min-width: 900px) {
  .poster-hero-stage {
    min-height: 610px;
  }
}

@media (max-width: 359px) {
  .poster-hero-stage {
    min-height: 500px;
  }
}

.hero-topbar {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.topbar-left,
.topbar-right {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ctrl-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.22);
  background: rgba(9, 9, 12, 0.72);
  color: #fafafc;
  font-size: 13px;
  font-weight: 700;
  text-decoration: none;
  cursor: pointer;
}

.ctrl-pill.is-active {
  background: #fafafc;
  color: #09090c;
}

.ctrl-icon {
  min-width: 44px;
  min-height: 44px;
  background: rgba(9, 9, 12, 0.72);
  border-color: rgba(250, 250, 252, 0.22);
}

.hero-bottom-stack {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding-top: 220px;
}

@media (max-width: 359px) {
  .hero-bottom-stack {
    padding-top: 190px;
  }
}

.hero-identity-block {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
}

.hero-badges-row {
  display: flex;
  align-items: center;
  gap: 6px;
}

.runner-full-name {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(1.5rem, 6.2vw, 2rem);
  line-height: 1.1;
  font-weight: 800;
  letter-spacing: -0.03em;
  color: #fafafc;
  text-shadow: 0 4px 18px rgba(0, 0, 0, 0.55);
  overflow-wrap: anywhere;
}

.runner-meta-line {
  margin: 0;
  font-size: 0.875rem;
  line-height: 1.4;
  font-weight: 600;
  color: rgba(250, 250, 252, 0.82);
}

.runner-bio {
  margin: 2px 0 0;
  max-width: 32ch;
  font-size: 0.875rem;
  line-height: 1.4;
  color: rgba(250, 250, 252, 0.9);
}

.hero-stats-strip {
  margin-top: 16px;
  width: min(100%, 340px);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px 18px;
  padding: 12px 18px;
  border-radius: 20px;
  background: rgba(19, 19, 24, 0.88);
  border: 1px solid rgba(255, 255, 255, 0.14);
}

.stat-col {
  display: flex;
  flex-direction: column;
  align-items: center;
  min-width: 58px;
}

.stat-num {
  font-family: var(--font-display);
  font-size: 1.5rem;
  line-height: 1.15;
  font-weight: 700;
  color: #fafafc;
}

.stat-unit {
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--muted);
}

.stat-lbl {
  font-size: 0.75rem;
  line-height: 1.4;
  font-weight: 500;
  color: var(--muted);
}

.stat-sep {
  width: 1px;
  height: 26px;
  background: var(--border);
}

.hero-empty-stats {
  margin-top: 14px;
}

.hero-cta-row {
  margin-top: 16px;
  width: min(100%, 340px);
}

.journey-cta {
  width: 100%;
  min-height: 50px;
}

@media (prefers-reduced-motion: reduce) {
  .compact-sticky-bar {
    transition: none;
  }
}
</style>
