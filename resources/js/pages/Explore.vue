<script setup lang="ts">
import { computed, onBeforeUnmount, reactive, ref, watch } from 'vue';
import { router } from '@inertiajs/vue3';
import type { EventListItem } from '../types';
import EventCard from '../components/EventCard.vue';
import FilterSheet, { type ExploreFilterState } from '../components/FilterSheet.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  events: EventListItem[];
  totalCount: number;
  cities: string[];
  filters: {
    q: string;
    city: string;
    date: string;
    distance: string;
    terrain: string;
    price: string;
    status: string;
    saved: string;
    organizer: string;
    sort: string;
  };
  savedEventIds: number[];
  userTicketEventIds: number[];
}>();

const searchText = ref(props.filters.q || '');
const activeCity = ref(props.filters.city || '');
const savedOnly = ref(props.filters.saved === '1');
const organizerSlug = ref(props.filters.organizer || '');
const filterOpen = ref(false);
const networkFailed = ref(false);

const appliedFilters = reactive<ExploreFilterState>({
  date: props.filters.date || 'all',
  distance: props.filters.distance || 'all',
  terrain: props.filters.terrain || 'all',
  price: props.filters.price || 'all',
  status: props.filters.status || 'all',
  sort: props.filters.sort || 'date',
});

const activeFilterCount = computed(() => {
  let count = 0;
  if (appliedFilters.date !== 'all') count += 1;
  if (appliedFilters.distance !== 'all') count += 1;
  if (appliedFilters.terrain !== 'all') count += 1;
  if (appliedFilters.price !== 'all') count += 1;
  if (appliedFilters.status !== 'all') count += 1;
  return count;
});

const activeFilterLabels = computed(() => {
  const labels: string[] = [];
  if (activeCity.value) labels.push(`Kota: ${activeCity.value}`);
  if (appliedFilters.distance !== 'all') labels.push(`Jarak: ${appliedFilters.distance}`);
  if (appliedFilters.terrain === 'road') labels.push('Jalan raya');
  if (appliedFilters.terrain === 'trail') labels.push('Trail');
  if (appliedFilters.price === 'free') labels.push('Gratis');
  if (appliedFilters.price === 'paid') labels.push('Berbayar');
  if (appliedFilters.status === 'open') labels.push('Dibuka');
  if (appliedFilters.status === 'sold_out') labels.push('Kuota habis');
  if (appliedFilters.date !== 'all') labels.push(`Tanggal: ${appliedFilters.date}`);
  if (organizerSlug.value) labels.push(`Penyelenggara: ${organizerSlug.value}`);
  if (savedOnly.value) labels.push('Tersimpan');
  return labels;
});

let debounceHandle: ReturnType<typeof setTimeout> | null = null;
let requestCounter = 0;

function runSearch(immediate = false) {
  if (debounceHandle) clearTimeout(debounceHandle);
  const execute = () => {
    const seq = ++requestCounter;
    networkFailed.value = false;
    router.get(
      '/jelajah',
      {
        q: searchText.value.trim() || undefined,
        city: activeCity.value || undefined,
        date: appliedFilters.date !== 'all' ? appliedFilters.date : undefined,
        distance: appliedFilters.distance !== 'all' ? appliedFilters.distance : undefined,
        terrain: appliedFilters.terrain !== 'all' ? appliedFilters.terrain : undefined,
        price: appliedFilters.price !== 'all' ? appliedFilters.price : undefined,
        status: appliedFilters.status !== 'all' ? appliedFilters.status : undefined,
        saved: savedOnly.value ? '1' : undefined,
        organizer: organizerSlug.value || undefined,
        sort: appliedFilters.sort !== 'date' ? appliedFilters.sort : undefined,
      },
      {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        onBefore: () => seq === requestCounter,
        onError: () => {
          if (seq === requestCounter) networkFailed.value = true;
        },
      },
    );
  };

  if (immediate) {
    execute();
  } else {
    debounceHandle = setTimeout(execute, 250);
  }
}

watch(searchText, () => {
  runSearch(false);
});

onBeforeUnmount(() => {
  if (debounceHandle) clearTimeout(debounceHandle);
});

function applySheetFilters(next: ExploreFilterState) {
  appliedFilters.date = next.date;
  appliedFilters.distance = next.distance;
  appliedFilters.terrain = next.terrain;
  appliedFilters.price = next.price;
  appliedFilters.status = next.status;
  appliedFilters.sort = next.sort;
  runSearch(true);
}

function selectCity(nextCity: string) {
  activeCity.value = nextCity;
  runSearch(true);
}

function toggleSavedFilter() {
  savedOnly.value = !savedOnly.value;
  runSearch(true);
}

function resetAll() {
  searchText.value = '';
  activeCity.value = '';
  savedOnly.value = false;
  organizerSlug.value = '';
  applySheetFilters({
    date: 'all',
    distance: 'all',
    terrain: 'all',
    price: 'all',
    status: 'all',
    sort: 'date',
  });
}

function toggleSave(eventId: number) {
  router.post(`/me/saved/${eventId}`, {}, { preserveScroll: true });
}
</script>

<template>
  <div class="explore-page">
    <header class="explore-head">
      <h1 class="display-title" data-page-heading tabindex="-1">Jelajah</h1>
      <p class="meta-text tabular-nums">Menampilkan {{ totalCount }} event terpublikasi</p>
    </header>

    <div class="search-controls">
      <div class="search-wrap">
        <AppIcon name="search" :size="18" class="search-ico" />
        <input
          id="explore-search"
          v-model="searchText"
          name="q"
          type="search"
          class="field-input search-input"
          placeholder="Cari nama lomba, kota, atau penyelenggara"
          aria-label="Cari event"
        />
      </div>
      <button type="button" class="btn-secondary filter-open-btn" @click="filterOpen = true">
        <AppIcon name="filter" :size="18" />
        <span>Filter</span>
        <span v-if="activeFilterCount > 0" class="filter-count">{{ activeFilterCount }}</span>
      </button>
    </div>

    <div class="chip-rail" role="group" aria-label="Filter cepat">
      <button
        type="button"
        class="quick-chip"
        :class="{ 'is-selected': savedOnly }"
        @click="toggleSavedFilter"
      >
        <AppIcon :name="savedOnly ? 'bookmark-filled' : 'bookmark'" :size="15" />
        <span>Tersimpan</span>
      </button>

      <button
        type="button"
        class="quick-chip"
        :class="{ 'is-selected': activeCity === '' && !savedOnly }"
        @click="selectCity('')"
      >
        Semua kota
      </button>

      <button
        v-for="city in cities"
        :key="city"
        type="button"
        class="quick-chip"
        :class="{ 'is-selected': activeCity === city }"
        @click="selectCity(city)"
      >
        {{ city }}
      </button>
    </div>

    <div v-if="activeFilterLabels.length > 0 || searchText.trim()" class="active-filter-bar">
      <div class="active-badges">
        <span v-for="lbl in activeFilterLabels" :key="lbl" class="status-pill neutral">
          {{ lbl }}
        </span>
      </div>
      <button type="button" class="clear-filters-btn" @click="resetAll">
        Hapus filter
      </button>
    </div>

    <div v-if="networkFailed" class="error-retry surface-card">
      <span>Gagal memuat pembaruan daftar. Hasil sebelumnya masih ditampilkan.</span>
      <button type="button" class="btn-secondary" @click="runSearch(true)">Coba lagi</button>
    </div>

    <div v-if="events.length === 0" class="empty-box surface-card">
      <div class="section-title">Belum ada event yang cocok</div>
      <p class="meta-text">Coba ubah kata kunci atau bersihkan filter agar lebih banyak lomba muncul.</p>
      <button type="button" class="btn-primary" @click="resetAll">Reset filter</button>
    </div>

    <div v-else class="events-grid">
      <EventCard
        v-for="ev in events"
        :key="ev.id"
        :event="ev"
        variant="hero"
        @toggle-save="toggleSave"
      />
    </div>

    <FilterSheet
      :open="filterOpen"
      :applied="appliedFilters"
      :total-count="totalCount"
      @close="filterOpen = false"
      @apply="applySheetFilters"
    />
  </div>
</template>

<style scoped>
.explore-page {
  padding: 16px var(--gutter) 28px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.explore-head {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.search-controls {
  display: flex;
  gap: 10px;
}

.active-filter-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
}

.active-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.clear-filters-btn {
  min-height: 40px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid rgba(255, 83, 101, 0.45);
  background: rgba(255, 83, 101, 0.12);
  color: #ff8793;
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
}

.search-wrap {
  position: relative;
  flex: 1;
}

.search-ico {
  position: absolute;
  left: 16px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--muted);
  pointer-events: none;
}

.search-input {
  padding-left: 44px;
}

.filter-open-btn {
  flex-shrink: 0;
  min-height: 52px;
}

.filter-count {
  min-width: 22px;
  height: 22px;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  font-size: 12px;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.chip-rail {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.quick-chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 6px 14px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.quick-chip.is-selected {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--on-accent);
  font-weight: 800;
}

.events-grid {
  display: grid;
  gap: 16px;
  grid-template-columns: minmax(0, 1fr);
}

@media (min-width: 600px) {
  .events-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (min-width: 1040px) {
  .events-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

.empty-box,
.error-retry {
  padding: 20px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}
</style>
