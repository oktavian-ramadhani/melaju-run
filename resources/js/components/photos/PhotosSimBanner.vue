<script setup lang="ts">
import AppIcon from '../AppIcon.vue';

withDefaults(
  defineProps<{
    compact?: boolean;
    message?: string;
  }>(),
  {
    compact: false,
    message: 'Mode demo: hasil memakai foto contoh. Selfie tidak dikirim ke server.',
  },
);
</script>

<template>
  <div class="sim-banner" :class="{ 'is-compact': compact }" role="status">
    <span class="sim-pill">Simulasi</span>
    <span v-if="!compact" class="sim-copy">{{ message }}</span>
    <AppIcon v-else name="alert" :size="14" class="sim-ico" />
  </div>
</template>

<style scoped>
.sim-banner {
  display: inline-flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 10px;
  padding: 6px 12px 6px 8px;
  border-radius: var(--radius-pill);
  background: var(--pending-bg);
  border: 1px solid rgba(255, 209, 124, 0.36);
  color: var(--pending);
  font-size: 13px;
  line-height: 1.35;
}

.sim-banner.is-compact {
  padding: 5px 10px;
  gap: 6px;
}

.sim-pill {
  display: inline-flex;
  align-items: center;
  padding: 3px 9px;
  border-radius: var(--radius-pill);
  background: rgba(255, 209, 124, 0.22);
  color: var(--pending);
  font-weight: 800;
  font-size: 11px;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

.sim-copy {
  color: var(--ink);
  font-weight: 500;
}

.sim-ico {
  flex-shrink: 0;
}
</style>
