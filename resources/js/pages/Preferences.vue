<script setup lang="ts">
import { computed, ref } from 'vue';
import { useForm } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  cities: string[];
  currentCity: string | null;
  currentDistances: string[];
  currentTerrain: string;
}>();

const step = ref(1);
const citySearch = ref(props.currentCity || '');
const geoStatus = ref<string | null>(null);
const distanceOptions = ['3K', '5K', '10K', '21,1K', '42,2K'];

const form = useForm({
  city: props.currentCity || '',
  distances: [...props.currentDistances],
  terrain: props.currentTerrain || 'both',
});

const filteredCities = computed(() => {
  const q = citySearch.value.trim().toLowerCase();
  if (!q) return props.cities;
  return props.cities.filter((c) => c.toLowerCase().includes(q));
});

function toggleDistance(dist: string) {
  if (dist === 'Bebas') {
    form.distances = [];
    return;
  }
  const idx = form.distances.indexOf(dist);
  if (idx >= 0) {
    form.distances.splice(idx, 1);
  } else {
    form.distances.push(dist);
  }
}

function requestGeolocation() {
  if (!navigator.geolocation) {
    geoStatus.value = 'Perangkat tidak mendukung lokasi. Pilih kota secara manual di bawah.';
    return;
  }
  geoStatus.value = 'Memeriksa posisi perkiraan...';
  navigator.geolocation.getCurrentPosition(
    () => {
      const matched = props.cities[0] || 'Surakarta';
      form.city = matched;
      citySearch.value = matched;
      geoStatus.value = `Kota terdekat dipilih: ${matched}. Bisa kamu ubah kapan saja.`;
    },
    () => {
      geoStatus.value = 'Izin lokasi ditolak. Pencarian kota manual tetap aktif.';
    },
    { timeout: 5000 },
  );
}

function skipAll() {
  form.city = '';
  form.distances = [];
  form.terrain = 'both';
  submitPrefs();
}

function submitPrefs() {
  form.post('/preferensi');
}
</script>

<template>
  <div class="prefs-stage">
    <div class="prefs-inner">
      <header class="prefs-top">
        <button
          v-if="step > 1"
          type="button"
          class="icon-btn"
          aria-label="Langkah sebelumnya"
          @click="step -= 1"
        >
          <AppIcon name="back" :size="20" />
        </button>
        <span v-else class="step-label">Langkah {{ step }} dari 3</span>

        <button type="button" class="btn-ghost" @click="skipAll">Lewati semua</button>
      </header>

      <div class="step-bars" aria-hidden="true">
        <span class="step-bar" :class="{ 'is-on': step >= 1 }"></span>
        <span class="step-bar" :class="{ 'is-on': step >= 2 }"></span>
        <span class="step-bar" :class="{ 'is-on': step >= 3 }"></span>
      </div>

      <section v-if="step === 1" class="step-card">
        <h1 class="screen-title" data-page-heading tabindex="-1">Biasanya lari di mana?</h1>
        <p class="step-copy">Ketik nama kota atau pilih lokasi event yang ingin diprioritaskan.</p>

        <input
          v-model="citySearch"
          type="search"
          placeholder="Cari kota, contoh: Surakarta"
          class="field-input"
          aria-label="Cari kota"
        />

        <button type="button" class="btn-secondary geo-btn" @click="requestGeolocation">
          <AppIcon name="locate" :size="18" />
          <span>Gunakan lokasi saya</span>
        </button>
        <p v-if="geoStatus" class="meta-text">{{ geoStatus }}</p>

        <div class="city-list">
          <button
            type="button"
            class="city-pill"
            :class="{ 'is-selected': form.city === '' }"
            @click="form.city = ''; citySearch = ''"
          >
            Semua kota
          </button>
          <button
            v-for="c in filteredCities"
            :key="c"
            type="button"
            class="city-pill"
            :class="{ 'is-selected': form.city === c }"
            @click="form.city = c; citySearch = c"
          >
            {{ c }}
          </button>
        </div>

        <div class="step-footer">
          <button type="button" class="btn-primary full-btn" @click="step = 2">Lanjut</button>
        </div>
      </section>

      <section v-else-if="step === 2" class="step-card">
        <h1 class="screen-title" data-page-heading tabindex="-1">Jarak favoritmu?</h1>
        <p class="step-copy">Boleh pilih lebih dari satu, atau pilih Bebas agar semua jarak tampil.</p>

        <div class="chip-grid">
          <button
            v-for="d in distanceOptions"
            :key="d"
            type="button"
            class="choice-chip"
            :class="{ 'is-selected': form.distances.includes(d) }"
            @click="toggleDistance(d)"
          >
            {{ d }}
          </button>
          <button
            type="button"
            class="choice-chip"
            :class="{ 'is-selected': form.distances.length === 0 }"
            @click="toggleDistance('Bebas')"
          >
            Bebas
          </button>
        </div>

        <div class="step-footer">
          <button type="button" class="btn-primary full-btn" @click="step = 3">Lanjut</button>
        </div>
      </section>

      <section v-else class="step-card">
        <h1 class="screen-title" data-page-heading tabindex="-1">Lebih suka rute seperti apa?</h1>
        <p class="step-copy">Pilihan ini masih bisa kamu ubah nanti lewat Pengaturan di Profil.</p>

        <div class="terrain-stack">
          <button
            v-for="opt in [
              { val: 'road', title: 'Jalan raya', desc: 'Rute datar perkotaan dan loop cepat.' },
              { val: 'trail', title: 'Trail', desc: 'Lintasan alam, bukit, dan tanjakan sabana.' },
              { val: 'both', title: 'Keduanya', desc: 'Tampilkan event jalan raya maupun trail.' },
            ]"
            :key="opt.val"
            type="button"
            class="terrain-option"
            :class="{ 'is-selected': form.terrain === opt.val }"
            @click="form.terrain = opt.val"
          >
            <div class="terrain-title">{{ opt.title }}</div>
            <div class="terrain-desc">{{ opt.desc }}</div>
          </button>
        </div>

        <div class="step-footer">
          <button
            type="button"
            class="btn-primary full-btn"
            :disabled="form.processing"
            @click="submitPrefs"
          >
            {{ form.processing ? 'Menyimpan...' : 'Lihat event' }}
          </button>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.prefs-stage {
  min-height: 100dvh;
  background: var(--canvas);
}

.prefs-inner {
  max-width: 540px;
  margin-inline: auto;
  padding: max(12px, var(--safe-top)) var(--gutter) max(28px, var(--safe-bottom));
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.prefs-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 48px;
}

.step-label {
  font-size: 13px;
  font-weight: 700;
  color: var(--muted);
}

.step-bars {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}

.step-bar {
  height: 4px;
  border-radius: 999px;
  background: var(--raised);
}

.step-bar.is-on {
  background: var(--accent);
}

.step-card {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.step-copy {
  margin: 0;
  font-size: 15px;
  color: var(--muted);
}

.geo-btn,
.full-btn {
  width: 100%;
}

.city-list,
.chip-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.city-pill,
.choice-chip {
  min-height: 48px;
  padding: 8px 18px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
}

.city-pill.is-selected,
.choice-chip.is-selected {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--on-accent);
  font-weight: 800;
}

.terrain-stack {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.terrain-option {
  width: 100%;
  padding: 16px;
  border-radius: 18px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  text-align: left;
  cursor: pointer;
}

.terrain-option.is-selected {
  border-color: var(--accent);
  background: rgba(255, 83, 101, 0.12);
}

.terrain-title {
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 800;
  color: var(--ink);
}

.terrain-desc {
  margin-top: 2px;
  font-size: 14px;
  color: var(--muted);
}

.step-footer {
  padding-top: 12px;
}
</style>
