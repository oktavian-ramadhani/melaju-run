<script setup lang="ts">
import type { RouteGeoJson } from '../types';
import ShellModal from './ShellModal.vue';
import EventRouteMap from './EventRouteMap.vue';
import AppIcon from './AppIcon.vue';

defineProps<{
  open: boolean;
  eventName: string;
  routeSummary: string;
  routeRevisionLabel: string;
  geojson: RouteGeoJson | null;
  rpcLocation: string;
  rpcLat: number | null;
  rpcLng: number | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'open-rpc'): void;
}>();
</script>

<template>
  <ShellModal
    :open="open"
    :title="`Peta rute · ${eventName}`"
    variant="fullscreen"
    @close="emit('close')"
  >
    <div class="map-sheet-stack">
      <div class="map-meta-row">
        <span class="status-pill neutral">{{ routeRevisionLabel }}</span>
        <button type="button" class="btn-secondary compact-rpc-btn" @click="emit('open-rpc')">
          <AppIcon name="pin" :size="15" />
          <span>Lokasi race pack</span>
        </button>
      </div>

      <p class="map-summary-text">{{ routeSummary }}</p>

      <EventRouteMap
        :geojson="geojson"
        :rpc-location="rpcLocation"
        :rpc-lat="rpcLat"
        :rpc-lng="rpcLng"
        :preview="false"
        @select-rpc="emit('open-rpc')"
      />

      <div v-if="geojson?.features?.length" class="legend-card">
        <div class="legend-heading">Titik panduan di rute</div>
        <div
          v-for="(feat, i) in geojson.features.filter((f) => f.geometry.type === 'Point')"
          :key="i"
          class="legend-item"
        >
          <span class="legend-code">{{ feat.properties.code }}</span>
          <div>
            <div class="legend-label">{{ feat.properties.label }}</div>
            <div v-if="feat.properties.note" class="legend-note">{{ feat.properties.note }}</div>
          </div>
        </div>
      </div>
    </div>
  </ShellModal>
</template>

<style scoped>
.map-sheet-stack {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.map-meta-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.compact-rpc-btn {
  min-height: 44px;
  padding: 0 14px;
  font-size: 13px;
}

.map-summary-text {
  margin: 0;
  font-size: 14px;
  line-height: 1.5;
  color: var(--muted);
}

.legend-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 14px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.legend-heading {
  font-size: 12px;
  font-weight: 700;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.legend-item {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

.legend-code {
  min-width: 54px;
  text-align: center;
  padding: 4px 8px;
  border-radius: 8px;
  background: var(--raised);
  border: 1px solid var(--border-strong);
  color: var(--ink);
  font-size: 11px;
  font-weight: 800;
}

.legend-label {
  font-size: 14px;
  font-weight: 700;
  color: var(--ink);
}

.legend-note {
  font-size: 12px;
  color: var(--muted);
}
</style>
