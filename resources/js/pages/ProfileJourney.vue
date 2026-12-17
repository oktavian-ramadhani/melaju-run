<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import { prefersReducedMotion } from '../composables/useGsapMotion';
import {
  aggregateJourney,
  formatDistanceLabelFromMeters,
  formatDuration,
  formatPace,
  parseCivilResultDate,
} from '../services/journey/aggregation';
import {
  getJourneyRevisionTick,
  resolveActiveJourneyContext,
} from '../services/journey/posterStore';
import type { SharedPageProps } from '../types';

const JOURNEY_SCROLL_KEY = 'melaju_journey_scroll_v1';

const props = defineProps<{
  initialYear: string | null;
  demoEnabled: boolean;
}>();

const page = usePage<SharedPageProps>();
const selectedYear = ref<string>(props.initialYear || 'all');
const timelineDistanceFilter = ref<number | null>(null);

const pbModalOpen = ref(false);
const medalsModalOpen = ref(false);
const citiesModalOpen = ref(false);

const context = computed(() => {
  void getJourneyRevisionTick();
  return resolveActiveJourneyContext({
    authUser: page.props.auth.user,
    demoEnabled: props.demoEnabled,
  });
});

const summary = computed(() =>
  aggregateJourney(
    context.value.results,
    context.value.mediaRegistry,
    context.value.identity.ownerId,
    {
      yearFilter: selectedYear.value,
      distanceFilterM: timelineDistanceFilter.value,
    },
  ),
);

const yearOptions = computed(() => ['all', ...summary.value.availableYears]);

const animatedKmText = ref<string>(summary.value.totalDistanceKmLabel);
let counterRaf = 0;
let removeStartHook: (() => void) | null = null;

function runHeroCounter(targetMeters: number) {
  if (counterRaf) cancelAnimationFrame(counterRaf);
  const targetKm = targetMeters / 1000;
  if (targetKm <= 0 || prefersReducedMotion() || typeof performance === 'undefined') {
    animatedKmText.value = summary.value.totalDistanceKmLabel;
    return;
  }
  const duration = 650;
  const start = performance.now();
  const step = (now: number) => {
    const t = Math.min(1, (now - start) / duration);
    const eased = 1 - Math.pow(1 - t, 3);
    const current = targetKm * eased;
    animatedKmText.value = current.toLocaleString('id-ID', {
      minimumFractionDigits: targetKm % 1 === 0 ? 0 : 1,
      maximumFractionDigits: 1,
    });
    if (t < 1) {
      counterRaf = requestAnimationFrame(step);
    } else {
      animatedKmText.value = summary.value.totalDistanceKmLabel;
    }
  };
  counterRaf = requestAnimationFrame(step);
}

function selectYear(yr: string) {
  selectedYear.value = yr;
  timelineDistanceFilter.value = null;
  animatedKmText.value = summary.value.totalDistanceKmLabel;
  if (typeof window !== 'undefined') {
    const nextUrl = yr === 'all' ? '/profile/journey' : `/profile/journey?year=${encodeURIComponent(yr)}`;
    window.history.replaceState(window.history.state, '', nextUrl);
  }
}

function toggleFavoriteDistanceFilter() {
  const fav = summary.value.favoriteDistanceM;
  if (!fav) return;
  timelineDistanceFilter.value = timelineDistanceFilter.value === fav ? null : fav;
}

const comparableBestResults = computed(() => {
  const pb = summary.value.personalBest;
  if (!pb) return [];
  return summary.value.finishedResults
    .filter(
      (r) =>
        r.distanceM === pb.distanceM &&
        (r.raceType ?? 'road') === pb.raceType &&
        (r.timingKind ?? 'net') === pb.timingKind &&
        typeof r.netSeconds === 'number',
    )
    .sort((a, b) => (a.netSeconds ?? 999999) - (b.netSeconds ?? 999999));
});

onMounted(() => {
  const rawSaved = typeof window !== 'undefined' ? sessionStorage.getItem(JOURNEY_SCROLL_KEY) : null;
  if (rawSaved) {
    try {
      const parsed = JSON.parse(rawSaved) as { y?: number; yr?: string };
      if (parsed.yr && yearOptions.value.includes(parsed.yr)) {
        selectedYear.value = parsed.yr;
      }
      if (typeof parsed.y === 'number' && parsed.y > 0) {
        requestAnimationFrame(() => window.scrollTo({ top: parsed.y!, behavior: 'auto' }));
      }
      sessionStorage.removeItem(JOURNEY_SCROLL_KEY);
    } catch {
      // Ignore malformed state
    }
    animatedKmText.value = summary.value.totalDistanceKmLabel;
  } else {
    runHeroCounter(summary.value.totalDistanceM);
  }

  removeStartHook = router.on('start', () => {
    if (typeof window !== 'undefined') {
      sessionStorage.setItem(
        JOURNEY_SCROLL_KEY,
        JSON.stringify({ y: window.scrollY, yr: selectedYear.value }),
      );
    }
  });
});

onBeforeUnmount(() => {
  if (counterRaf) cancelAnimationFrame(counterRaf);
  removeStartHook?.();
});
</script>

<template>
  <div class="journey-page">
    <header class="journey-topbar">
      <Link href="/profil" class="icon-btn top-back" aria-label="Kembali ke profil">
        <AppIcon name="back" :size="20" />
      </Link>
      <h1 class="topbar-title" data-page-heading tabindex="-1">Perjalanan</h1>
      <span v-if="context.isDemoData" class="status-pill pending top-demo-pill">Data contoh</span>
      <span v-else class="top-spacer"></span>
    </header>

    <nav class="year-pills" aria-label="Filter tahun perjalanan">
      <button
        v-for="yr in yearOptions"
        :key="yr"
        type="button"
        class="year-pill"
        :aria-pressed="selectedYear === yr"
        @click="selectYear(yr)"
      >
        {{ yr === 'all' ? 'Semua' : yr }}
      </button>
    </nav>

    <div class="journey-grid">
      <div class="journey-left-col">
        <section class="hero-metric" aria-label="Total jarak event">
          <div class="period-label">
            Jarak event &middot; {{ selectedYear === 'all' ? 'Sepanjang masa' : selectedYear }}
          </div>
          <div
            class="hero-distance tabular-nums"
            :aria-label="`${summary.totalDistanceKmLabel} kilometer`"
          >
            <strong class="hero-num" aria-hidden="true">{{ animatedKmText }}</strong>
            <span class="hero-unit" aria-hidden="true">km</span>
          </div>
          <p v-if="summary.finishesCount > 0" class="hero-sub">
            {{ summary.finishesCount }} kali finis di {{ summary.citiesCount }} kota
          </p>
          <p v-else class="hero-sub">Belum ada finis pada tahun ini.</p>
        </section>

        <div v-if="summary.finishesCount > 0" class="bento-pair">
          <button
            type="button"
            class="bento-card is-dark"
            :disabled="!summary.personalBest"
            @click="pbModalOpen = true"
          >
            <div class="bento-head">
              <span class="bento-title">
                Waktu terbaik {{ summary.personalBest?.distanceLabel || 'Event' }}
              </span>
              <AppIcon name="clock" :size="18" class="bento-ico" />
            </div>
            <strong class="bento-val tabular-nums">
              {{ summary.personalBest?.bestTimeLabel || '-' }}
            </strong>
            <span class="bento-foot">
              {{
                summary.personalBest?.improvementLabel ||
                (summary.personalBest ? `Pace ${summary.personalBest.paceLabel}` : 'Waktu belum tercatat')
              }}
            </span>
          </button>

          <button type="button" class="bento-card is-warm" @click="medalsModalOpen = true">
            <div class="bento-head">
              <span class="bento-title">Medali</span>
              <AppIcon name="trophy" :size="18" class="bento-ico is-gold" />
            </div>
            <strong class="bento-val tabular-nums">{{ summary.medalsCount }}</strong>
            <span class="bento-foot">Koleksi finisher resmi</span>
          </button>
        </div>

        <Link
          v-if="summary.finishesCount > 0"
          :href="`/profile/journey/rewind/${selectedYear === 'all' ? (summary.latestFinishedYear || '2026') : selectedYear}`"
          class="rewind-banner"
        >
          <div class="rewind-copy">
            <span class="status-pill accent">
              Melaju Rewind {{ selectedYear === 'all' ? (summary.latestFinishedYear || '2026') : selectedYear }}
            </span>
            <strong>Ingat garis finis pertamamu?</strong>
            <span class="meta-text">
              Putar cerita {{ summary.finishesCount }} finis &middot; {{ summary.totalDistanceKmLabel }} km
            </span>
          </div>
          <span class="rewind-cta" aria-hidden="true">
            <AppIcon name="play" :size="18" />
          </span>
        </Link>

        <div v-if="summary.finishesCount > 0" class="bento-pair is-reversed">
          <button type="button" class="bento-card is-sky" @click="citiesModalOpen = true">
            <div class="bento-head">
              <span class="bento-title">Kota dijelajahi</span>
              <AppIcon name="pin" :size="18" class="bento-ico" />
            </div>
            <strong class="bento-val tabular-nums">{{ summary.citiesCount }}</strong>
            <span class="bento-foot">
              {{ summary.cities.map((c) => c.city).join(' · ') }}
            </span>
          </button>

          <button
            v-if="summary.favoriteDistanceLabel && !summary.favoriteDistanceTie"
            type="button"
            class="bento-card is-track"
            :class="{ 'is-filtered': timelineDistanceFilter === summary.favoriteDistanceM }"
            @click="toggleFavoriteDistanceFilter"
          >
            <div class="bento-head">
              <span class="bento-title">Jarak favorit</span>
              <AppIcon name="route" :size="18" class="bento-ico" />
            </div>
            <strong class="bento-val tabular-nums">{{ summary.favoriteDistanceLabel }}</strong>
            <span class="bento-foot">
              {{
                timelineDistanceFilter === summary.favoriteDistanceM
                  ? 'Filter riwayat aktif'
                  : 'Ketuk untuk saring riwayat'
              }}
            </span>
          </button>
        </div>
      </div>

      <div class="journey-right-col">
        <section class="timeline-section" aria-labelledby="riwayat-title">
          <div class="timeline-head">
            <h2 id="riwayat-title" class="timeline-heading">Riwayat lomba</h2>
            <button
              v-if="timelineDistanceFilter"
              type="button"
              class="clear-filter-btn"
              @click="timelineDistanceFilter = null"
            >
              Hapus filter ({{ formatDistanceLabelFromMeters(timelineDistanceFilter) }})
            </button>
          </div>

          <div v-if="summary.timelineGroups.length === 0" class="surface-card empty-timeline">
            <p class="meta-text">
              {{
                summary.finishesCount === 0
                  ? 'Belum ada finis tercatat pada periode ini.'
                  : 'Tidak ada hasil pada filter jarak terpilih.'
              }}
            </p>
            <Link href="/jelajah" class="btn-secondary">Jelajahi event</Link>
          </div>

          <div v-else class="months-stack">
            <div v-for="grp in summary.timelineGroups" :key="grp.groupKey" class="month-block">
              <h3 class="month-title">{{ grp.groupLabel }}</h3>
              <div class="timeline-list surface-card">
                <Link
                  v-for="item in grp.items"
                  :key="item.id"
                  :href="`/profile/journey/races/${encodeURIComponent(item.id)}`"
                  class="timeline-row"
                >
                  <div class="tl-date tabular-nums">
                    {{ parseCivilResultDate(item.date).shortDate }}
                  </div>
                  <div class="tl-main">
                    <div class="tl-name">{{ item.name }}</div>
                    <div class="tl-meta">
                      {{ item.city }} &middot; {{ formatDistanceLabelFromMeters(item.distanceM) }}
                    </div>
                  </div>
                  <div class="tl-right tabular-nums">
                    <strong>{{ formatDuration(item.netSeconds) }}</strong>
                    <span class="tl-pace">{{ formatPace(item.netSeconds, item.distanceM) }}</span>
                  </div>
                </Link>
              </div>
            </div>
          </div>
        </section>

        <section v-if="summary.upcomingResults.length > 0" class="timeline-section" aria-label="Event mendatang">
          <h2 class="timeline-heading">Event mendatang</h2>
          <div class="timeline-list surface-card">
            <Link
              v-for="up in summary.upcomingResults"
              :key="up.id"
              :href="`/profile/journey/races/${encodeURIComponent(up.id)}`"
              class="timeline-row"
            >
              <div class="tl-date tabular-nums">{{ parseCivilResultDate(up.date).shortDate }}</div>
              <div class="tl-main">
                <div class="tl-name">{{ up.name }}</div>
                <div class="tl-meta">
                  {{ up.city }} &middot; {{ formatDistanceLabelFromMeters(up.distanceM) }}
                </div>
              </div>
              <span class="status-pill pending">Terdaftar</span>
            </Link>
          </div>
        </section>
      </div>
    </div>

    <ShellModal
      :open="pbModalOpen"
      :title="`Perbandingan ${summary.personalBest?.distanceLabel || 'Event'}`"
      @close="pbModalOpen = false"
    >
      <div class="modal-list">
        <p class="meta-text">
          Hanya menyandingkan lomba road dengan net time pada jarak yang sama.
        </p>
        <Link
          v-for="item in comparableBestResults"
          :key="item.id"
          :href="`/profile/journey/races/${encodeURIComponent(item.id)}`"
          class="surface-card modal-row"
        >
          <div>
            <strong>{{ item.name }}</strong>
            <div class="meta-text">{{ parseCivilResultDate(item.date).fullDate }} &middot; {{ item.city }}</div>
          </div>
          <strong class="tabular-nums">{{ formatDuration(item.netSeconds) }}</strong>
        </Link>
      </div>
    </ShellModal>

    <ShellModal :open="medalsModalOpen" title="Medal Vault" @close="medalsModalOpen = false">
      <div class="modal-list">
        <Link
          v-for="m in summary.medals"
          :key="m.medalId"
          :href="`/profile/journey/races/${encodeURIComponent(m.resultId)}`"
          class="surface-card modal-row"
        >
          <div>
            <strong>{{ m.medalName }}</strong>
            <div class="meta-text">{{ m.distanceLabel }} &middot; {{ m.year }}</div>
          </div>
          <span class="tabular-nums">{{ m.finishTimeLabel || 'Finis' }}</span>
        </Link>
      </div>
    </ShellModal>

    <ShellModal :open="citiesModalOpen" title="Kota yang dijelajahi" @close="citiesModalOpen = false">
      <div class="modal-list">
        <div v-for="city in summary.cities" :key="city.cityId" class="surface-card modal-row">
          <div>
            <strong>{{ city.city }}</strong>
            <div class="meta-text">{{ city.events.join(', ') }}</div>
          </div>
          <span class="status-pill neutral">{{ city.finishCount }}x finis</span>
        </div>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.journey-page {
  max-width: 1180px;
  margin: 0 auto;
  padding: calc(10px + var(--safe-top)) var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.journey-topbar {
  min-height: 52px;
  display: grid;
  grid-template-columns: 48px minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
}

.top-back {
  min-width: 44px;
  min-height: 44px;
}

.topbar-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
}

.top-spacer {
  width: 44px;
}

.year-pills {
  display: flex;
  gap: 8px;
  overflow-x: auto;
  scrollbar-width: none;
}

.year-pill {
  min-height: 44px;
  padding: 0 18px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--muted);
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}

.year-pill[aria-pressed='true'] {
  background: #fafafc;
  color: #09090c;
  border-color: #fafafc;
}

.journey-grid {
  display: grid;
  gap: 28px;
  grid-template-columns: minmax(0, 1fr);
}

@media (min-width: 960px) {
  .journey-grid {
    grid-template-columns: minmax(360px, 440px) minmax(0, 1fr);
    align-items: start;
    gap: 36px;
  }
}

.journey-left-col,
.journey-right-col {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.hero-metric {
  padding-block: 14px 10px;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 6px;
}

.period-label {
  font-size: 0.875rem;
  line-height: 1.4;
  font-weight: 600;
  color: var(--muted);
}

.hero-distance {
  display: flex;
  align-items: baseline;
  justify-content: center;
  gap: 6px;
}

.hero-num {
  font-family: var(--font-display);
  font-size: clamp(4rem, 18vw, 5.75rem);
  line-height: 1;
  font-weight: 800;
  letter-spacing: -0.055em;
  color: var(--ink);
}

.hero-unit {
  font-family: var(--font-display);
  font-size: 1.5rem;
  line-height: 1.15;
  font-weight: 700;
  color: var(--muted);
}

.hero-sub {
  margin: 4px 0 0;
  font-size: 0.9375rem;
  color: var(--muted);
}

.bento-pair {
  display: grid;
  gap: 12px;
  grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
}

.bento-pair.is-reversed {
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.1fr);
}

@media (max-width: 349px) {
  .bento-pair,
  .bento-pair.is-reversed {
    grid-template-columns: minmax(0, 1fr);
  }
}

.bento-card {
  min-height: 148px;
  padding: 16px;
  border-radius: 24px;
  border: 1px solid var(--border);
  text-align: left;
  color: var(--ink);
  cursor: pointer;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
  transition: transform 140ms var(--ease-enter);
}

.bento-card:active {
  transform: scale(0.98);
}

.bento-card.is-dark {
  background: linear-gradient(155deg, #212229, #15161b);
}

.bento-card.is-warm {
  background: linear-gradient(155deg, #2b2419, #181512);
  border-color: rgba(255, 209, 124, 0.22);
}

.bento-card.is-sky {
  background: linear-gradient(155deg, #172638, #11161f);
  border-color: rgba(142, 197, 255, 0.22);
}

.bento-card.is-track {
  background: linear-gradient(155deg, #281921, #161216);
  border-color: rgba(255, 83, 101, 0.24);
}

.bento-card.is-filtered {
  border-color: var(--accent);
}

.bento-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.bento-title {
  font-size: 0.875rem;
  line-height: 1.3;
  font-weight: 600;
  color: var(--muted);
}

.bento-ico {
  color: var(--muted);
}

.bento-ico.is-gold {
  color: var(--pending);
}

.bento-val {
  font-family: var(--font-display);
  font-size: clamp(1.875rem, 6vw, 2.375rem);
  line-height: 1.05;
  font-weight: 800;
  color: var(--ink);
}

.bento-foot {
  font-size: 0.75rem;
  line-height: 1.35;
  color: var(--muted);
}

.rewind-banner {
  padding: 18px;
  border-radius: 24px;
  background: linear-gradient(135deg, #2a1d32 0%, #17171f 100%);
  border: 1px solid rgba(255, 83, 101, 0.3);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  text-decoration: none;
  color: var(--ink);
}

.rewind-copy {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 5px;
}

.rewind-copy strong {
  font-family: var(--font-display);
  font-size: 1.125rem;
  font-weight: 800;
}

.rewind-cta {
  width: 46px;
  height: 46px;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.timeline-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.timeline-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.timeline-heading {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.3125rem;
  font-weight: 700;
}

.clear-filter-btn {
  border: 1px solid var(--accent);
  background: rgba(255, 83, 101, 0.14);
  color: var(--accent);
  border-radius: 999px;
  padding: 6px 12px;
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
}

.months-stack {
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.month-title {
  margin: 0 0 8px;
  font-size: 13px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
}

.timeline-list {
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.timeline-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 15px 16px;
  text-decoration: none;
  color: var(--ink);
  border-bottom: 1px solid var(--border);
}

.timeline-row:last-child {
  border-bottom: none;
}

.tl-date {
  width: 82px;
  flex-shrink: 0;
  font-size: 12px;
  color: var(--muted);
}

.tl-main {
  flex: 1;
  min-width: 0;
}

.tl-name {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 700;
}

.tl-meta {
  font-size: 13px;
  color: var(--muted);
}

.tl-right {
  text-align: right;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.tl-right strong {
  font-family: var(--font-display);
  font-size: 15px;
}

.tl-pace {
  font-size: 12px;
  color: var(--muted);
}

.empty-timeline {
  padding: 20px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
}

.empty-timeline p {
  margin: 0;
}

.modal-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.modal-list p {
  margin: 0;
}

.modal-row {
  padding: 14px 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  text-decoration: none;
  color: var(--ink);
}

[data-motion='reduced'] .bento-card {
  transition: none !important;
}

@media (prefers-reduced-motion: reduce) {
  .bento-card {
    transition: none !important;
  }
}
</style>
