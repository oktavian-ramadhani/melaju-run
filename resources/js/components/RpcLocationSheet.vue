<script setup lang="ts">
import { computed } from 'vue';
import ShellModal from './ShellModal.vue';
import AppIcon from './AppIcon.vue';

const props = defineProps<{
  open: boolean;
  venueName: string;
  address: string;
  scheduleLabel: string;
  lat: number | null;
  lng: number | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const directionsHref = computed(() => {
  if (props.lat != null && props.lng != null) {
    return `https://www.openstreetmap.org/directions?to=${props.lat}%2C${props.lng}`;
  }
  const query = encodeURIComponent(props.address || props.venueName);
  return `https://www.openstreetmap.org/search?query=${query}`;
});
</script>

<template>
  <ShellModal :open="open" title="Lokasi race pack" variant="sheet" @close="emit('close')">
    <div class="rpc-sheet-stack">
      <div class="rpc-info-card">
        <div class="rpc-venue">{{ venueName }}</div>
        <div v-if="address" class="rpc-row">
          <AppIcon name="pin" :size="18" />
          <span>{{ address }}</span>
        </div>
        <div class="rpc-row">
          <AppIcon name="clock" :size="18" />
          <span>{{ scheduleLabel }}</span>
        </div>
        <div v-if="lat != null && lng != null" class="rpc-coords tabular-nums">
          Koordinat terverifikasi: {{ lat.toFixed(5) }}, {{ lng.toFixed(5) }}
        </div>
      </div>

      <a
        :href="directionsHref"
        target="_blank"
        rel="noopener noreferrer"
        class="btn-primary rpc-directions-btn"
      >
        <AppIcon name="external" :size="18" />
        <span>Petunjuk arah ke lokasi</span>
      </a>
    </div>
  </ShellModal>
</template>

<style scoped>
.rpc-sheet-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.rpc-info-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.rpc-venue {
  font-size: 16px;
  font-weight: 700;
  color: var(--ink);
}

.rpc-row {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  font-size: 14px;
  line-height: 1.5;
  color: var(--muted);
}

.rpc-coords {
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
}

.rpc-directions-btn {
  width: 100%;
}
</style>
