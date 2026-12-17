<script setup lang="ts">
import { computed, ref } from 'vue';
import StickerGraphic from './StickerGraphic.vue';
import { POSTER_FILTERS, POSTER_THEMES } from '../../services/journey/demoFixture';
import type {
  DynamicColorPalette,
  MediaAssetRecord,
  ProfilePosterConfig,
  RunnerIdentityProfile,
} from '../../services/journey/types';

const props = withDefaults(
  defineProps<{
    poster: ProfilePosterConfig;
    identity: RunnerIdentityProfile;
    media: MediaAssetRecord | null;
    dynamicPalette: DynamicColorPalette | null;
    surfaceMode?: 'dark' | 'light';
    interactive?: boolean;
    selectedStickerIdx?: number;
  }>(),
  {
    surfaceMode: 'dark',
    interactive: false,
    selectedStickerIdx: -1,
  },
);

const emit = defineEmits<{
  (e: 'stage-pointerdown', ev: PointerEvent): void;
  (e: 'stage-pointermove', ev: PointerEvent): void;
  (e: 'stage-pointerup'): void;
  (e: 'sticker-pointerdown', idx: number, ev: PointerEvent): void;
  (e: 'sticker-select', idx: number): void;
}>();

const bgLayerEl = ref<HTMLElement | null>(null);
const typoLayerEl = ref<HTMLElement | null>(null);
const subjectLayerEl = ref<HTMLElement | null>(null);
const effectsLayerEl = ref<HTMLElement | null>(null);
const subjectFailed = ref(false);
const bgFailed = ref(false);

defineExpose({
  bgLayerEl,
  typoLayerEl,
  subjectLayerEl,
  effectsLayerEl,
});

const themePreset = computed(() => POSTER_THEMES[props.poster.theme] ?? POSTER_THEMES.asphalt);
const activeFilter = computed(
  () => POSTER_FILTERS.find((f) => f.key === props.poster.filter) ?? POSTER_FILTERS[0],
);

const cutoutSrc = computed(() => {
  if (!props.media?.cutoutUrl || subjectFailed.value) return null;
  return props.media.cutoutUrl;
});

const photoSrc = computed(() => {
  if (!props.media?.url || bgFailed.value) return null;
  return props.media.url;
});

const hasCutoutDepth = computed(() => Boolean(props.poster.depthEffect && cutoutSrc.value));
const isPhotoBg = computed(() => props.poster.background.kind === 'photo' && Boolean(photoSrc.value));

const bgStyle = computed(() => {
  if (isPhotoBg.value) {
    return { backgroundColor: '#0c0d12' };
  }
  if (props.poster.background.kind === 'dynamic' && props.dynamicPalette) {
    return {
      background: `linear-gradient(166deg, ${props.dynamicPalette.topColor} 0%, ${props.dynamicPalette.bottomColor} 78%, #09090C 100%)`,
    };
  }
  if (props.poster.background.kind === 'solid' && props.poster.background.solidColor) {
    return {
      background: `linear-gradient(180deg, ${props.poster.background.solidColor} 0%, #09090C 100%)`,
    };
  }
  return {
    background: `linear-gradient(166deg, ${themePreset.value.topColor} 0%, ${themePreset.value.bottomColor} 76%, #09090C 100%)`,
  };
});

const isLightBackdropTop = computed(() => {
  if (isPhotoBg.value) return false;
  if (props.poster.background.kind === 'dynamic' && props.dynamicPalette) {
    return props.dynamicPalette.isLight;
  }
  if (props.poster.background.kind === 'solid') return false;
  return themePreset.value.isLightHeader;
});

const displayHeadline = computed(() => {
  const custom = props.poster.headlineText?.trim();
  if (custom) return custom;
  const first = props.identity.displayName.trim().split(/\s+/)[0] || 'MELAJU';
  return first.toUpperCase();
});

const sharedFramingStyle = computed(() => {
  const xPct = Math.round((props.poster.subject.x ?? 0.5) * 100);
  const yPct = Math.round((props.poster.subject.y ?? 0.34) * 100);
  const scale = props.poster.subject.zoom || 1;
  return {
    objectPosition: `${xPct}% ${yPct}%`,
    transform: `scale(${scale})`,
  };
});

const subjectDropShadowStyle = computed(() => {
  if (!props.poster.effects.shadow || isPhotoBg.value) return undefined;
  return {
    filter: 'drop-shadow(0 18px 28px rgba(0, 0, 0, 0.56))',
  };
});

const glowColor = computed(() => {
  if (props.poster.background.kind === 'dynamic' && props.dynamicPalette) {
    return props.dynamicPalette.accentColor;
  }
  return themePreset.value.accentColor;
});

const scrimGradientStyle = computed(() => {
  const endHex = props.surfaceMode === 'light' ? '#F3F4F8' : '#09090C';
  return {
    background: `linear-gradient(180deg, rgba(9, 9, 12, 0) 44%, rgba(9, 9, 12, 0.52) 70%, ${endHex} 98%)`,
  };
});

const headlineTopStyle = computed(() => ({
  top: `${Math.min(44, Math.max(8, props.poster.headlineY * 100))}%`,
}));

const filterLayerStyle = computed(() => ({
  filter: activeFilter.value.cssFilter === 'none' ? undefined : activeFilter.value.cssFilter,
}));
</script>

<template>
  <div
    class="poster-stage-root"
    :class="{
      'is-interactive': interactive,
      'is-light-top': isLightBackdropTop,
      'is-monochrome': poster.filter === 'monochrome',
    }"
    @pointerdown="interactive && emit('stage-pointerdown', $event)"
    @pointermove="interactive && emit('stage-pointermove', $event)"
    @pointerup="interactive && emit('stage-pointerup')"
    @pointercancel="interactive && emit('stage-pointerup')"
  >
    <!-- Layer 1: Background -->
    <div ref="bgLayerEl" class="poster-layer layer-bg" :style="[bgStyle, filterLayerStyle]" aria-hidden="true">
      <img
        v-if="isPhotoBg && photoSrc"
        :src="photoSrc"
        alt=""
        class="poster-full-img"
        :class="{ 'is-soft-blur': Boolean(poster.background.blur && hasCutoutDepth) }"
        :style="sharedFramingStyle"
        draggable="false"
        @error="bgFailed = true"
      />
      <div v-if="isPhotoBg" class="bg-top-vignette"></div>
    </div>

    <!-- Layer 2: Typography (sits behind AI cutout when depthEffect is active) -->
    <div
      ref="typoLayerEl"
      class="poster-layer layer-typography"
      :class="{ 'is-above-photo': !hasCutoutDepth }"
      :style="headlineTopStyle"
      aria-hidden="true"
    >
      <div class="poster-headline" :class="`type-${poster.typeStyle}`">
        {{ displayHeadline }}
      </div>
    </div>

    <!-- Layer 3: Subject (AI Cutout PNG aligned 1:1 with background) -->
    <div
      ref="subjectLayerEl"
      class="poster-layer layer-subject"
      :style="filterLayerStyle"
    >
      <div v-if="poster.effects.glow && hasCutoutDepth" class="subject-rim-glow" :style="{ background: glowColor }" aria-hidden="true"></div>

      <img
        v-if="hasCutoutDepth && cutoutSrc"
        :src="cutoutSrc"
        :alt="`Potret ${identity.displayName}`"
        class="poster-full-img subject-cutout-img"
        :style="[sharedFramingStyle, subjectDropShadowStyle]"
        draggable="false"
        @error="subjectFailed = true"
      />

      <img
        v-else-if="!isPhotoBg && photoSrc"
        :src="photoSrc"
        :alt="`Potret ${identity.displayName}`"
        class="poster-full-img subject-masked-fallback"
        :style="sharedFramingStyle"
        draggable="false"
        @error="bgFailed = true"
      />

      <div v-else-if="!isPhotoBg && !photoSrc" class="subject-monogram-wrap" aria-hidden="true">
        <span class="subject-monogram">{{ identity.initials }}</span>
      </div>
    </div>

    <!-- Layer 4: Effects (Color grading, film grain, bottom scrim) -->
    <div ref="effectsLayerEl" class="poster-layer layer-effects" aria-hidden="true">
      <div
        v-if="activeFilter.tintCss !== 'none'"
        class="effect-tint"
        :style="{ background: activeFilter.tintCss }"
      ></div>
      <div v-if="poster.effects.grain" class="effect-grain"></div>
      <div class="effect-bottom-scrim" :style="scrimGradientStyle"></div>
    </div>

    <!-- Stickers floating in foreground depth plane -->
    <div class="poster-layer layer-stickers" :class="{ 'is-clickable': interactive }">
      <template v-for="(sticker, idx) in poster.stickers.slice(0, 2)" :key="`${sticker.key}-${idx}`">
        <button
          v-if="interactive"
          type="button"
          class="poster-sticker-btn"
          :class="{ 'is-selected': selectedStickerIdx === idx }"
          :style="{
            left: `${Math.min(86, Math.max(14, sticker.x * 100))}%`,
            top: `${Math.min(76, Math.max(16, sticker.y * 100))}%`,
            transform: `translate(-50%, -50%) scale(${sticker.scale}) rotate(${sticker.rotation}deg)`,
          }"
          :aria-label="`Pilih stiker ${sticker.key}`"
          @pointerdown.stop="emit('sticker-pointerdown', idx, $event)"
          @click.stop="emit('sticker-select', idx)"
        >
          <StickerGraphic :kind="sticker.key" :size="42" />
        </button>

        <div
          v-else
          class="poster-sticker-node"
          :style="{
            left: `${Math.min(86, Math.max(14, sticker.x * 100))}%`,
            top: `${Math.min(76, Math.max(16, sticker.y * 100))}%`,
            transform: `translate(-50%, -50%) scale(${sticker.scale}) rotate(${sticker.rotation}deg)`,
          }"
          aria-hidden="true"
        >
          <StickerGraphic :kind="sticker.key" :size="44" />
        </div>
      </template>
    </div>

    <!-- Layer 5: Foreground UI -->
    <div class="poster-layer layer-foreground">
      <div class="fg-top">
        <slot name="topbar" />
      </div>
      <div class="fg-bottom">
        <slot name="bottom" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.poster-stage-root {
  container-type: inline-size;
  position: relative;
  width: 100%;
  height: 100%;
  min-height: inherit;
  overflow: hidden;
  isolation: isolate;
  background: #09090c;
  user-select: none;
}

.poster-stage-root.is-interactive {
  touch-action: none;
  cursor: grab;
}

.poster-layer {
  position: absolute;
  inset: 0;
}

.layer-bg {
  z-index: 1;
  inset: -6% 0 -4%;
  will-change: transform;
}

.poster-full-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transform-origin: center 35%;
}

.poster-full-img.is-soft-blur {
  filter: blur(2.4px) brightness(0.9);
  transform: scale(1.06);
}

.bg-top-vignette {
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 50% 22%, rgba(9, 9, 12, 0.14) 0%, rgba(9, 9, 12, 0.54) 100%);
  pointer-events: none;
}

.layer-typography {
  z-index: 2;
  inset: auto 4% auto;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  pointer-events: none;
  will-change: transform, opacity;
}

.layer-typography.is-above-photo {
  z-index: 4;
}

.poster-headline {
  max-width: 100%;
  color: rgba(250, 250, 252, 0.96);
  text-shadow: 0 10px 30px rgba(0, 0, 0, 0.38);
  line-height: 0.88;
  word-break: keep-all;
  white-space: nowrap;
  overflow: hidden;
}

.poster-stage-root.is-light-top .poster-headline {
  color: #101420;
  text-shadow: none;
}

.poster-headline.type-condensed {
  font-family: 'Barlow Condensed', var(--font-display), sans-serif;
  font-weight: 800;
  font-size: clamp(3.5rem, 23cqi, 6.75rem);
  letter-spacing: -0.015em;
  text-transform: uppercase;
}

.poster-headline.type-bold {
  font-family: var(--font-display);
  font-weight: 800;
  font-size: clamp(2.5rem, 15.5cqi, 4.75rem);
  letter-spacing: -0.045em;
}

.poster-headline.type-rounded {
  font-family: ui-rounded, 'SF Pro Rounded', var(--font-display), sans-serif;
  font-weight: 800;
  font-size: clamp(2.5rem, 15.5cqi, 4.75rem);
  letter-spacing: -0.03em;
}

.poster-headline.type-serif {
  font-family: Georgia, 'Times New Roman', serif;
  font-weight: 700;
  font-size: clamp(2.4rem, 14.5cqi, 4.5rem);
  letter-spacing: -0.02em;
}

.layer-subject {
  z-index: 3;
  inset: -6% 0 -4%;
  pointer-events: none;
  will-change: transform;
}

.subject-rim-glow {
  position: absolute;
  left: 50%;
  top: 42%;
  width: 62cqi;
  height: 62cqi;
  transform: translate(-50%, -50%);
  border-radius: 999px;
  opacity: 0.24;
  filter: blur(42px);
  pointer-events: none;
}

.subject-masked-fallback {
  mask-image: radial-gradient(ellipse 84% 78% at 50% 42%, #000 58%, transparent 100%);
  -webkit-mask-image: radial-gradient(ellipse 84% 78% at 50% 42%, #000 58%, transparent 100%);
}

.subject-monogram-wrap {
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  padding-bottom: 18%;
}

.subject-monogram {
  font-family: 'Barlow Condensed', var(--font-display), sans-serif;
  font-size: 32cqi;
  font-weight: 800;
  letter-spacing: -0.04em;
  color: rgba(250, 250, 252, 0.22);
}

.layer-effects {
  z-index: 4;
  pointer-events: none;
}

.effect-tint {
  position: absolute;
  inset: 0;
  mix-blend-mode: soft-light;
}

.effect-grain {
  position: absolute;
  inset: 0;
  opacity: 0.055;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='140' height='140'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.85' numOctaves='2' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23n)' opacity='0.8'/%3E%3C/svg%3E");
  background-repeat: repeat;
}

.effect-bottom-scrim {
  position: absolute;
  inset: 0;
}

.layer-stickers {
  z-index: 4;
  pointer-events: none;
}

.layer-stickers.is-clickable {
  pointer-events: none;
}

.poster-sticker-node {
  position: absolute;
  pointer-events: none;
}

.poster-sticker-btn {
  position: absolute;
  pointer-events: auto;
  padding: 4px;
  border-radius: 12px;
  border: 2px solid transparent;
  background: transparent;
  cursor: grab;
}

.poster-sticker-btn.is-selected {
  border-color: var(--focus);
  background: rgba(9, 9, 12, 0.45);
}

.layer-foreground {
  z-index: 5;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: calc(14px + var(--safe-top)) var(--gutter) 22px;
  pointer-events: none;
}

.poster-stage-root.is-interactive .layer-foreground {
  padding: 14px 16px 18px;
}

.fg-top,
.fg-bottom {
  position: relative;
}

.fg-top :deep(*),
.fg-bottom :deep(a),
.fg-bottom :deep(button) {
  pointer-events: auto;
}
</style>
