<script setup lang="ts">
import { reactive, watch } from 'vue';
import ShellModal from './ShellModal.vue';

export interface ExploreFilterState {
  date: string;
  distance: string;
  terrain: string;
  price: string;
  status: string;
  sort: string;
}

const props = defineProps<{
  open: boolean;
  applied: ExploreFilterState;
  totalCount: number;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'apply', next: ExploreFilterState): void;
}>();

const draft = reactive<ExploreFilterState>({
  date: 'all',
  distance: 'all',
  terrain: 'all',
  price: 'all',
  status: 'all',
  sort: 'date',
});

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      draft.date = props.applied.date || 'all';
      draft.distance = props.applied.distance || 'all';
      draft.terrain = props.applied.terrain || 'all';
      draft.price = props.applied.price || 'all';
      draft.status = props.applied.status || 'all';
      draft.sort = props.applied.sort || 'date';
    }
  },
  { immediate: true },
);

function resetDraft() {
  draft.date = 'all';
  draft.distance = 'all';
  draft.terrain = 'all';
  draft.price = 'all';
  draft.status = 'all';
  draft.sort = 'date';
}

function submitApply() {
  emit('apply', { ...draft });
  emit('close');
}
</script>

<template>
  <ShellModal :open="open" title="Filter event" variant="sheet" @close="emit('close')">
    <div class="filter-sheet-stack">
      <div class="filter-group">
        <div class="filter-label">Tanggal</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'all', label: 'Semua' },
              { val: 'weekend', label: 'Akhir pekan ini' },
              { val: 'month', label: 'Bulan ini' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.date === opt.val }"
            @click="draft.date = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="filter-group">
        <div class="filter-label">Jarak</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'all', label: 'Semua' },
              { val: '5K', label: '5K' },
              { val: '10K', label: '10K' },
              { val: '15K', label: '15K' },
              { val: '21K', label: '21K' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.distance === opt.val }"
            @click="draft.distance = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="filter-group">
        <div class="filter-label">Jenis rute</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'all', label: 'Semua' },
              { val: 'road', label: 'Jalan raya' },
              { val: 'trail', label: 'Trail' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.terrain === opt.val }"
            @click="draft.terrain = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="filter-group">
        <div class="filter-label">Harga</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'all', label: 'Semua' },
              { val: 'free', label: 'Gratis' },
              { val: 'paid', label: 'Berbayar' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.price === opt.val }"
            @click="draft.price = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="filter-group">
        <div class="filter-label">Status</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'all', label: 'Semua' },
              { val: 'open', label: 'Pendaftaran dibuka' },
              { val: 'sold_out', label: 'Kuota habis' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.status === opt.val }"
            @click="draft.status = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="filter-group">
        <div class="filter-label">Urutkan</div>
        <div class="chip-grid">
          <button
            v-for="opt in [
              { val: 'date', label: 'Terdekat waktunya' },
              { val: 'price', label: 'Harga terendah' },
            ]"
            :key="opt.val"
            type="button"
            class="filter-chip"
            :class="{ 'is-selected': draft.sort === opt.val }"
            @click="draft.sort = opt.val"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div class="sheet-actions">
        <button type="button" class="btn-secondary" @click="resetDraft">Reset</button>
        <button type="button" class="btn-primary apply-btn" @click="submitApply">
          Terapkan filter
        </button>
      </div>
    </div>
  </ShellModal>
</template>

<style scoped>
.filter-sheet-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.filter-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.filter-label {
  font-size: 13px;
  font-weight: 700;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.chip-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.filter-chip {
  min-height: 44px;
  padding: 6px 16px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
}

.filter-chip.is-selected {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--on-accent);
  font-weight: 700;
}

.sheet-actions {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 10px;
  padding-top: 8px;
}

.apply-btn {
  width: 100%;
}
</style>
