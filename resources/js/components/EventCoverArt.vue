<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    title: string;
    subtitle?: string;
    variant?: string;
    isDemoData?: boolean;
    compact?: boolean;
  }>(),
  { variant: 'cobalt-stride', isDemoData: false, compact: false, subtitle: '' },
);

const variantBg: Record<string, string> = {
  'cobalt-stride': 'linear-gradient(135deg, #1554F5 0%, #101A42 100%)',
  'navy-horizon': 'linear-gradient(135deg, #101A42 0%, #1E3A8A 100%)',
  'slate-track': 'linear-gradient(135deg, #1E293B 0%, #334155 100%)',
};
</script>

<template>
  <div
    class="cover-art-frame"
    :class="{ 'is-compact': compact }"
    data-parallax-card
  >
    <div
      class="cover-art-overscan"
      data-parallax-media
      :style="{ background: variantBg[props.variant] || variantBg['cobalt-stride'] }"
    >
      <div class="cover-m-mask" aria-hidden="true"></div>
      <div class="cover-stripe" aria-hidden="true"></div>
    </div>

    <div class="cover-overlay-content">
      <span v-if="isDemoData" class="demo-corner-pill">Visual demo</span>
      <div class="cover-text-stack">
        <div v-if="subtitle" class="cover-subtitle">{{ subtitle }}</div>
        <div class="cover-title race-display">{{ title }}</div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cover-art-frame {
  position: relative;
  height: 176px;
  border-radius: 14px;
  overflow: hidden;
  background: var(--brand-navy);
}

.cover-art-frame.is-compact {
  height: 148px;
}

.cover-art-overscan {
  position: absolute;
  inset: -14px;
  will-change: transform;
}

.cover-m-mask {
  position: absolute;
  right: -12px;
  bottom: -10px;
  width: 196px;
  height: 112px;
  background: rgba(255, 255, 255, 0.18);
  -webkit-mask-image: url('/images/melaju-icon.png');
  mask-image: url('/images/melaju-icon.png');
  -webkit-mask-size: contain;
  mask-size: contain;
  -webkit-mask-repeat: no-repeat;
  mask-repeat: no-repeat;
  -webkit-mask-position: center;
  mask-position: center;
}

.cover-stripe {
  position: absolute;
  left: -24px;
  top: 24px;
  width: 92px;
  height: 6px;
  background: var(--accent-lime);
  transform: rotate(-16deg);
}

.cover-overlay-content {
  position: relative;
  z-index: 2;
  height: 100%;
  padding: 14px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: linear-gradient(180deg, rgba(16, 26, 66, 0.12) 0%, rgba(16, 26, 66, 0.72) 100%);
}

.demo-corner-pill {
  align-self: flex-start;
  padding: 4px 8px;
  border-radius: 6px;
  background: rgba(16, 26, 66, 0.78);
  color: #ffffff;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.02em;
}

.cover-text-stack {
  color: #ffffff;
}

.cover-subtitle {
  font-size: 12px;
  font-weight: 600;
  color: #e6eeff;
  margin-bottom: 2px;
}

.cover-title {
  font-size: 28px;
  line-height: 0.98;
  color: #ffffff;
}
</style>
