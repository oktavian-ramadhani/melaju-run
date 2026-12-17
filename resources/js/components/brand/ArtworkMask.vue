<script setup lang="ts">
import { ref } from 'vue';
import type { ArtworkEntry } from '../../brand/artworkRegistry';

const props = withDefaults(
  defineProps<{
    artwork: ArtworkEntry | null;
    useSplashVariant?: boolean;
    animated?: boolean;
    showGuides?: boolean;
    blackOverlayVisible?: boolean;
    label?: string;
  }>(),
  {
    useSplashVariant: true,
    animated: false,
    showGuides: false,
    blackOverlayVisible: false,
    label: 'Melaju',
  },
);

const imageEl = ref<HTMLImageElement | null>(null);
const blackReturnEl = ref<HTMLImageElement | null>(null);

defineExpose({
  imageEl,
  blackReturnEl,
});
</script>

<template>
  <div class="brand-artwork-mask" :class="{ 'has-guides': props.showGuides }" :aria-label="props.label">
    <img
      src="/images/melaju-icon.png"
      alt=""
      aria-hidden="true"
      class="mask-fallback-icon"
      decoding="async"
    />

    <div v-if="props.artwork" class="artwork-mask-clip">
      <img
        ref="imageEl"
        :src="props.useSplashVariant ? props.artwork.splashSource : props.artwork.source"
        :alt="props.artwork.title"
        class="artwork-layer-img"
        :style="
          props.animated
            ? { objectPosition: props.artwork.focalPoint || '50% 50%' }
            : {
                objectPosition: props.artwork.focalPoint || '50% 50%',
                transform: `scale(${props.artwork.scale ?? 1.08})`,
              }
        "
        decoding="async"
      />
    </div>

    <img
      ref="blackReturnEl"
      src="/images/melaju-icon.png"
      alt=""
      aria-hidden="true"
      class="artwork-black-return"
      :class="{ 'is-visible': props.blackOverlayVisible }"
      decoding="async"
    />

    <div v-if="props.showGuides" class="mask-alignment-guides" aria-hidden="true">
      <span class="guide-cross-h" />
      <span class="guide-cross-v" />
    </div>
  </div>
</template>

<style scoped>
.brand-artwork-mask {
  position: relative;
  width: 100%;
  aspect-ratio: 2034 / 1147;
  overflow: visible;
  user-select: none;
  -webkit-user-select: none;
}

.mask-fallback-icon,
.artwork-mask-clip,
.artwork-black-return {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  display: block;
}

.mask-fallback-icon {
  object-fit: contain;
  pointer-events: none;
}

.artwork-mask-clip {
  display: none;
  overflow: hidden;
}

@supports ((-webkit-mask-image: url('')) or (mask-image: url(''))) {
  .artwork-mask-clip {
    display: block;
    -webkit-mask-image: url('/images/melaju-icon.png');
    mask-image: url('/images/melaju-icon.png');
    -webkit-mask-repeat: no-repeat;
    mask-repeat: no-repeat;
    -webkit-mask-position: center;
    mask-position: center;
    -webkit-mask-size: contain;
    mask-size: contain;
  }
}

.artwork-layer-img {
  width: 100%;
  height: 100%;
  display: block;
  object-fit: cover;
  will-change: transform;
  transform-origin: 50% 50%;
}

.artwork-black-return {
  object-fit: contain;
  opacity: 0;
  pointer-events: none;
}

.artwork-black-return.is-visible {
  opacity: 1;
}

.brand-artwork-mask.has-guides {
  outline: 1px dashed rgba(21, 84, 245, 0.55);
  outline-offset: 2px;
}

.mask-alignment-guides {
  position: absolute;
  inset: 0;
  pointer-events: none;
}

.guide-cross-h {
  position: absolute;
  left: -8px;
  right: -8px;
  top: 50%;
  height: 1px;
  background: rgba(255, 83, 101, 0.45);
}

.guide-cross-v {
  position: absolute;
  top: -8px;
  bottom: -8px;
  left: 50%;
  width: 1px;
  background: rgba(255, 83, 101, 0.45);
}
</style>
