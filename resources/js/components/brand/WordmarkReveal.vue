<script setup lang="ts">
import { ref } from 'vue';

const props = withDefaults(
  defineProps<{
    alt?: string;
    showClippedWordmark?: boolean;
  }>(),
  {
    alt: 'melaju.run',
    showClippedWordmark: true,
  },
);

const wordmarkOnlyEl = ref<HTMLDivElement | null>(null);
const fullLockupEl = ref<HTMLImageElement | null>(null);

defineExpose({
  wordmarkOnlyEl,
  fullLockupEl,
});
</script>

<template>
  <div class="wordmark-reveal-stage" :aria-label="props.alt">
    <div v-if="props.showClippedWordmark" ref="wordmarkOnlyEl" class="wordmark-only-layer">
      <img
        src="/images/melaju-lockup.png"
        alt=""
        aria-hidden="true"
        class="lockup-img"
        decoding="sync"
      />
    </div>
    <img
      ref="fullLockupEl"
      src="/images/melaju-lockup.png"
      :alt="props.alt"
      class="lockup-img lockup-full-layer"
      decoding="sync"
    />
  </div>
</template>

<style scoped>
.wordmark-reveal-stage {
  position: relative;
  width: 100%;
  aspect-ratio: 821 / 181;
  user-select: none;
  -webkit-user-select: none;
}

.wordmark-only-layer,
.lockup-full-layer {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
}

.wordmark-only-layer {
  clip-path: inset(0 0 0 30.33%);
  -webkit-clip-path: inset(0 0 0 30.33%);
}

.lockup-img {
  width: 100%;
  height: 100%;
  display: block;
  object-fit: contain;
}
</style>
