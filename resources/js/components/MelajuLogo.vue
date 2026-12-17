<script setup lang="ts">
import { computed } from 'vue';

const props = withDefaults(
    defineProps<{
        variant?: 'icon' | 'lockup';
        tone?: 'navy' | 'white' | 'cobalt';
        height?: number;
        decorative?: boolean;
        label?: string;
    }>(),
    {
        variant: 'lockup',
        tone: 'navy',
        height: 22,
        decorative: false,
        label: 'melaju.run',
    },
);

const maskSrc = computed(() =>
    props.variant === 'icon' ? '/images/melaju-icon.png' : '/images/melaju-lockup.png',
);

const aspectRatio = computed(() => (props.variant === 'icon' ? '2034 / 1147' : '821 / 181'));

const colorValue = computed(() => {
    if (props.tone === 'white') return '#FFFFFF';
    if (props.tone === 'cobalt') return '#1554F5';
    return '#101A42';
});
</script>

<template>
    <span
        class="melaju-logo"
        :role="decorative ? undefined : 'img'"
        :aria-label="decorative ? undefined : label"
        :aria-hidden="decorative ? 'true' : undefined"
        :style="{
            height: `${height}px`,
            aspectRatio,
            backgroundColor: colorValue,
            WebkitMaskImage: `url('${maskSrc}')`,
            maskImage: `url('${maskSrc}')`,
        }"
    />
</template>

<style scoped>
.melaju-logo {
    display: inline-block;
    flex-shrink: 0;
    -webkit-mask-repeat: no-repeat;
    mask-repeat: no-repeat;
    -webkit-mask-position: center;
    mask-position: center;
    -webkit-mask-size: contain;
    mask-size: contain;
}
</style>
