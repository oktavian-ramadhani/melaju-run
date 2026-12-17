<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { usePage } from '@inertiajs/vue3';
import L from 'leaflet';
import type { GeoJsonFeature, RouteGeoJson, SharedPageProps } from '../types';
import AppIcon from './AppIcon.vue';

const props = withDefaults(
  defineProps<{
    geojson: RouteGeoJson | null;
    rpcLocation?: string;
    rpcLat?: number | null;
    rpcLng?: number | null;
    preview?: boolean;
  }>(),
  { preview: false, rpcLocation: '', rpcLat: null, rpcLng: null },
);

const emit = defineEmits<{
  (e: 'select-rpc'): void;
  (e: 'open-full'): void;
}>();

const page = usePage<SharedPageProps>();
const mapEl = ref<HTMLElement | null>(null);
const tileFailed = ref(false);
const locationMessage = ref<string | null>(null);
const locating = ref(false);

let map: L.Map | null = null;
let routeLayer: L.LayerGroup | null = null;
let userMarker: L.CircleMarker | null = null;
let resizeObserver: ResizeObserver | null = null;
let boundCoordinates: L.LatLngExpression[] = [];

const pointFeatures = computed<GeoJsonFeature[]>(() => {
  if (!props.geojson?.features) return [];
  return props.geojson.features.filter((f) => f.geometry.type === 'Point');
});

function buildPinIcon(code: string, kind: string): L.DivIcon {
  const isStart = kind === 'start';
  const isFinish = kind === 'finish';
  const isRpc = kind === 'rpc';

  let bg = '#FF5365';
  let fg = '#16090C';
  let border = '#FAFAFC';

  if (isStart) {
    bg = '#70E6AC';
    fg = '#09090C';
    border = '#09090C';
  } else if (isFinish) {
    bg = '#17171C';
    fg = '#FAFAFC';
    border = '#FAFAFC';
  } else if (isRpc) {
    bg = '#FAFAFC';
    fg = '#09090C';
    border = '#FF5365';
  }

  return L.divIcon({
    className: 'melaju-map-pin',
    html: `<span style="display:inline-flex;align-items:center;justify-content:center;padding:3px 9px;border-radius:999px;background:${bg};color:${fg};border:2px solid ${border};font-family:Inter,system-ui,sans-serif;font-size:11px;font-weight:800;white-space:nowrap;box-shadow:0 3px 10px rgba(0,0,0,0.45);">${code}</span>`,
    iconSize: [54, 24],
    iconAnchor: [27, 12],
  });
}

function fitRouteBounds() {
  if (!map || boundCoordinates.length === 0) return;
  const bounds = L.latLngBounds(boundCoordinates);
  map.fitBounds(bounds, { padding: [26, 26], maxZoom: 16 });
}

function renderRouteFeatures() {
  if (!map || !routeLayer) return;
  routeLayer.clearLayers();
  boundCoordinates = [];

  const features = props.geojson?.features || [];
  for (const feature of features) {
    if (feature.geometry.type === 'LineString') {
      const coords = feature.geometry.coordinates as number[][];
      const latLngs: L.LatLngExpression[] = coords.map((pt) => [pt[1], pt[0]]);
      boundCoordinates.push(...latLngs);
      L.polyline(latLngs, {
        color: '#FF5365',
        weight: 4,
        opacity: 0.94,
      }).addTo(routeLayer);
    } else if (feature.geometry.type === 'Point') {
      const coords = feature.geometry.coordinates as number[];
      const latLng: L.LatLngExpression = [coords[1], coords[0]];
      boundCoordinates.push(latLng);
      const kind = feature.properties.kind || 'point';
      const code = feature.properties.code || kind.toUpperCase();
      const label = feature.properties.label || code;
      const note = feature.properties.note || '';

      const marker = L.marker(latLng, { icon: buildPinIcon(code, kind) });
      marker.bindTooltip(`${label}${note ? ' · ' + note : ''}`, {
        direction: 'top',
      });
      if (kind === 'rpc') {
        marker.on('click', () => emit('select-rpc'));
      }
      marker.addTo(routeLayer);
    }
  }

  if (boundCoordinates.length === 0 && props.rpcLat != null && props.rpcLng != null) {
    boundCoordinates.push([props.rpcLat, props.rpcLng]);
  }

  fitRouteBounds();
}

function locateParticipant() {
  if (!navigator.geolocation) {
    locationMessage.value = 'Browser ini tidak mendukung akses lokasi perangkat.';
    return;
  }
  locating.value = true;
  locationMessage.value = null;
  navigator.geolocation.getCurrentPosition(
    (pos) => {
      locating.value = false;
      if (!map) return;
      const latLng: L.LatLngExpression = [pos.coords.latitude, pos.coords.longitude];
      if (userMarker) {
        userMarker.setLatLng(latLng);
      } else {
        userMarker = L.circleMarker(latLng, {
          radius: 8,
          fillColor: '#FF5365',
          color: '#FAFAFC',
          weight: 3,
          fillOpacity: 1,
        }).addTo(map);
      }
      map.setView(latLng, 15);
    },
    () => {
      locating.value = false;
      locationMessage.value = 'Akses lokasi ditolak atau belum tersedia.';
    },
    { enableHighAccuracy: false, timeout: 6000 },
  );
}

onMounted(() => {
  if (!mapEl.value) return;

  const fallbackCenter: L.LatLngExpression =
    props.rpcLat != null && props.rpcLng != null
      ? [props.rpcLat, props.rpcLng]
      : [-7.5686, 110.8141];

  map = L.map(mapEl.value, {
    center: fallbackCenter,
    zoom: 14,
    attributionControl: false,
    zoomControl: !props.preview,
    dragging: !props.preview,
    scrollWheelZoom: false,
    doubleClickZoom: !props.preview,
    touchZoom: !props.preview,
  });

  const tileUrl =
    page.props.mapConfig?.osmTileUrl || 'https://tile.openstreetmap.org/{z}/{x}/{y}.png';

  const tileLayer = L.tileLayer(tileUrl, {
    maxZoom: 19,
  }).addTo(map);

  let errorCount = 0;
  let loadedCount = 0;

  tileLayer.on('tileload', () => {
    loadedCount += 1;
    tileFailed.value = false;
  });

  tileLayer.on('tileerror', () => {
    errorCount += 1;
    if (errorCount >= 3 && loadedCount === 0) {
      tileFailed.value = true;
    }
  });

  routeLayer = L.layerGroup().addTo(map);
  renderRouteFeatures();

  if (typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => {
      map?.invalidateSize();
      fitRouteBounds();
    });
    resizeObserver.observe(mapEl.value);
  }
});

watch(
  () => props.geojson,
  () => {
    renderRouteFeatures();
  },
);

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
  resizeObserver = null;
  map?.remove();
  map = null;
  routeLayer = null;
  userMarker = null;
});
</script>

<template>
  <div class="route-map-wrapper" :class="{ 'is-preview': preview }">
    <div ref="mapEl" class="leaflet-canvas"></div>

    <div v-if="!preview" class="map-floating-controls">
      <button type="button" class="map-pill-btn" @click="fitRouteBounds">
        <AppIcon name="route" :size="15" />
        <span>Seluruh rute</span>
      </button>
      <button type="button" class="map-pill-btn" :disabled="locating" @click="locateParticipant">
        <AppIcon name="locate" :size="15" />
        <span>{{ locating ? 'Mencari...' : 'Lokasi saya' }}</span>
      </button>
    </div>

    <div v-if="preview" class="map-preview-tap">
      <button type="button" class="map-pill-btn" @click="emit('open-full')">
        <AppIcon name="map" :size="15" />
        <span>Buka peta</span>
      </button>
    </div>

    <div class="osm-attribution">
      <a
        href="https://www.openstreetmap.org/copyright"
        target="_blank"
        rel="noopener noreferrer"
      >
        © OpenStreetMap contributors
      </a>
    </div>

    <div v-if="locationMessage" class="map-notice">{{ locationMessage }}</div>

    <div v-if="tileFailed" class="tile-fallback-box">
      <div class="tile-fallback-head">Daftar titik rute resmi (mode teks)</div>
      <ul v-if="pointFeatures.length" class="tile-fallback-list">
        <li v-for="(feat, i) in pointFeatures" :key="i">
          <strong>{{ feat.properties.code || feat.properties.kind }}</strong> ·
          {{ feat.properties.label }}
          <span v-if="feat.properties.note">({{ feat.properties.note }})</span>
        </li>
      </ul>
    </div>
  </div>
</template>

<style scoped>
.route-map-wrapper {
  position: relative;
  z-index: 0;
  isolation: isolate;
  border-radius: 20px;
  overflow: hidden;
  border: 1px solid var(--border);
  background: var(--surface);
  height: 360px;
}

.route-map-wrapper.is-preview {
  height: 204px;
}

.leaflet-canvas {
  width: 100%;
  height: 100%;
}

.map-floating-controls {
  position: absolute;
  top: 10px;
  right: 10px;
  z-index: 500;
  display: flex;
  gap: 8px;
}

.map-preview-tap {
  position: absolute;
  right: 10px;
  top: 10px;
  z-index: 500;
}

.map-pill-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: rgba(23, 23, 28, 0.94);
  color: var(--ink);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  box-shadow: 0 6px 16px rgb(0 0 0 / 40%);
}

.osm-attribution {
  position: absolute;
  left: 8px;
  bottom: 8px;
  z-index: 500;
  padding: 4px 10px;
  border-radius: 8px;
  background: rgba(23, 23, 28, 0.92);
  border: 1px solid var(--border);
  font-size: 11px;
  font-weight: 600;
}

.osm-attribution a {
  color: var(--ink);
  text-decoration: none;
}

.map-notice {
  position: absolute;
  left: 8px;
  right: 8px;
  bottom: 40px;
  z-index: 500;
  padding: 8px 12px;
  border-radius: 10px;
  background: var(--raised);
  color: var(--pending);
  border: 1px solid var(--border);
  font-size: 12px;
  font-weight: 600;
}

.tile-fallback-box {
  position: absolute;
  left: 8px;
  right: 8px;
  top: 58px;
  z-index: 490;
  background: var(--surface);
  color: var(--ink);
  border: 1px solid var(--border-strong);
  border-radius: 14px;
  padding: 12px;
  max-height: 68%;
  overflow-y: auto;
}

.tile-fallback-head {
  font-size: 12px;
  font-weight: 700;
  color: var(--ink);
  margin-bottom: 6px;
}

.tile-fallback-list {
  margin: 0;
  padding-left: 16px;
  font-size: 12px;
  color: var(--muted);
  line-height: 1.45;
}
</style>
