<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import type { EventListItem } from '../../types';
import { prefersReducedMotion } from '../../composables/useGsapMotion';
import {
  buildMonthFilters,
  detectCrossYearMonths,
  parseEventCivilDate,
} from './calendarFormat';
import RunCalendarRow from './RunCalendarRow.vue';

const CALENDAR_V3_STATE_KEY = 'melaju_calendar_v3_state';
const MOTION_EASE = 'cubic-bezier(0.22, 1, 0.36, 1)';

const props = withDefaults(
  defineProps<{
    events: EventListItem[];
    loading?: boolean;
    error?: boolean;
  }>(),
  {
    loading: false,
    error: false,
  },
);

const emit = defineEmits<{
  (e: 'retry'): void;
}>();

const frameEl = ref<HTMLElement | null>(null);
const navEl = ref<HTMLElement | null>(null);
const barEl = ref<HTMLElement | null>(null);
const listEl = ref<HTMLElement | null>(null);

const activeFilterKey = ref<string>('all');
const expandedIds = reactive(new Set<number>());
const pendingEventIds = reactive(new Set<number>());
const errorByEventId = reactive<Record<number, string>>({});

const filters = computed(() => buildMonthFilters(props.events));

const parsedById = computed(() => {
  const map = new Map<number, ReturnType<typeof parseEventCivilDate>>();
  for (const ev of props.events) {
    map.set(ev.id, parseEventCivilDate(ev.sessionDateLabel));
  }
  return map;
});

const crossYearMonths = computed(() =>
  detectCrossYearMonths(Array.from(parsedById.value.values())),
);

const filteredEntries = computed(() => {
  const key = activeFilterKey.value;
  return props.events
    .map((event) => ({
      event,
      parsedDate: parsedById.value.get(event.id)!,
    }))
    .filter((entry) => key === 'all' || entry.parsedDate.groupKey === key);
});

let listHeightAnim: Animation | null = null;
let rowAnims: Animation[] = [];
let introObserver: IntersectionObserver | null = null;
let navResizeObserver: ResizeObserver | null = null;
let removeStartListener: (() => void) | null = null;
let restoredFromNav = false;
let hasPlayedIntro = false;

function cancelActiveAnimations() {
  if (listHeightAnim) {
    listHeightAnim.cancel();
    listHeightAnim = null;
  }
  for (const anim of rowAnims) {
    anim.cancel();
  }
  rowAnims = [];
  if (listEl.value) {
    listEl.value.style.height = '';
  }
}

function positionBar(animateWidth = true) {
  const nav = navEl.value;
  const bar = barEl.value;
  if (!nav || !bar) return;

  const activeBtn = nav.querySelector<HTMLButtonElement>('button[aria-pressed="true"]');
  if (!activeBtn) return;

  if (!animateWidth || prefersReducedMotion()) {
    bar.style.transition = 'none';
  } else {
    bar.style.transition = '';
  }

  bar.style.width = `${activeBtn.offsetWidth}px`;
  bar.style.transform = `translateX(${activeBtn.offsetLeft}px)`;

  if (!animateWidth || prefersReducedMotion()) {
    void bar.offsetWidth;
    bar.style.transition = '';
  }

  activeBtn.scrollIntoView({ behavior: 'auto', block: 'nearest', inline: 'nearest' });
}

function saveCalendarState() {
  if (typeof window === 'undefined') return;
  try {
    sessionStorage.setItem(
      CALENDAR_V3_STATE_KEY,
      JSON.stringify({
        activeFilterKey: activeFilterKey.value,
        expandedIds: Array.from(expandedIds),
      }),
    );
  } catch {
    // Ignore storage quota errors
  }
}

function restoreCalendarState() {
  if (typeof window === 'undefined') return;
  try {
    const raw = sessionStorage.getItem(CALENDAR_V3_STATE_KEY);
    if (!raw) return;
    const parsed = JSON.parse(raw) as {
      activeFilterKey?: string;
      expandedIds?: number[];
    };
    if (
      parsed.activeFilterKey &&
      filters.value.some((f) => f.key === parsed.activeFilterKey)
    ) {
      activeFilterKey.value = parsed.activeFilterKey;
    }
    if (Array.isArray(parsed.expandedIds)) {
      for (const id of parsed.expandedIds) {
        if (props.events.some((ev) => ev.id === id)) {
          expandedIds.add(id);
        }
      }
    }
    restoredFromNav = true;
  } catch {
    // Ignore malformed state
  }
}

function playInitialEnter() {
  if (hasPlayedIntro || restoredFromNav || prefersReducedMotion()) return;
  const list = listEl.value;
  if (!list) return;
  hasPlayedIntro = true;

  const rows = Array.from(list.children).slice(0, 3) as HTMLElement[];
  for (let i = 0; i < rows.length; i += 1) {
    const el = rows[i];
    if (typeof el.animate !== 'function') continue;
    const anim = el.animate(
      [
        { opacity: 0, transform: 'translateY(10px)' },
        { opacity: 1, transform: 'none' },
      ],
      {
        duration: 320,
        delay: i * 45,
        fill: 'backwards',
        easing: MOTION_EASE,
      },
    );
    rowAnims.push(anim);
  }
}

async function selectFilter(nextKey: string) {
  if (nextKey === activeFilterKey.value) return;

  const prevIdx = filters.value.findIndex((f) => f.key === activeFilterKey.value);
  const nextIdx = filters.value.findIndex((f) => f.key === nextKey);
  const dir = nextIdx >= prevIdx ? 1 : -1;

  const list = listEl.value;
  const oldHeight = list ? list.getBoundingClientRect().height : 0;

  cancelActiveAnimations();
  activeFilterKey.value = nextKey;

  await nextTick();
  positionBar(true);

  if (!list || prefersReducedMotion()) return;

  const newHeight = list.offsetHeight;
  if (oldHeight > 0 && newHeight !== oldHeight && typeof list.animate === 'function') {
    const hAnim = list.animate(
      [{ height: `${oldHeight}px` }, { height: `${newHeight}px` }],
      { duration: 320, easing: MOTION_EASE },
    );
    listHeightAnim = hAnim;
    hAnim.onfinish = () => {
      if (listHeightAnim === hAnim) {
        list.style.height = '';
        listHeightAnim = null;
      }
    };
    hAnim.oncancel = () => {
      if (listHeightAnim === hAnim) {
        list.style.height = '';
        listHeightAnim = null;
      }
    };
  }

  const visibleRows = Array.from(list.children).slice(0, 8) as HTMLElement[];
  for (let i = 0; i < visibleRows.length; i += 1) {
    const row = visibleRows[i];
    if (typeof row.animate !== 'function') continue;
    const anim = row.animate(
      [
        { opacity: 0, transform: `translateX(${dir * 14}px)` },
        { opacity: 1, transform: 'none' },
      ],
      {
        duration: 320,
        delay: i * 45,
        fill: 'backwards',
        easing: MOTION_EASE,
      },
    );
    rowAnims.push(anim);
  }
}

function toggleExpand(eventId: number) {
  if (listHeightAnim) {
    listHeightAnim.cancel();
    listHeightAnim = null;
  }
  if (listEl.value) {
    listEl.value.style.height = '';
  }

  const willExpand = !expandedIds.has(eventId);
  if (willExpand) {
    expandedIds.add(eventId);
  } else {
    expandedIds.delete(eventId);
  }

  if (willExpand && typeof window !== 'undefined') {
    const delay = prefersReducedMotion() ? 20 : 340;
    window.setTimeout(() => {
      const row = listEl.value?.querySelector<HTMLElement>(`[data-event-id="${eventId}"]`);
      if (!row) return;
      const dock = document.querySelector<HTMLElement>('.dock-wrap');
      const dockTop = dock && dock.offsetHeight > 0 ? dock.getBoundingClientRect().top : window.innerHeight - 16;
      const rect = row.getBoundingClientRect();
      if (rect.bottom > dockTop - 8) {
        window.scrollBy({
          top: rect.bottom - (dockTop - 16),
          behavior: prefersReducedMotion() ? 'auto' : 'smooth',
        });
      }
    }, delay);
  }
}

function handleToggleSave(eventId: number) {
  if (!eventId || pendingEventIds.has(eventId)) return;
  pendingEventIds.add(eventId);
  delete errorByEventId[eventId];

  router.post(
    `/me/saved/${eventId}`,
    {},
    {
      preserveScroll: true,
      preserveState: true,
      onError: () => {
        errorByEventId[eventId] = 'Belum bisa menyimpan event. Coba lagi.';
      },
      onFinish: () => {
        pendingEventIds.delete(eventId);
      },
    },
  );
}

watch(
  () => [props.events.length, activeFilterKey.value, props.loading, props.error],
  () => {
    if (!filters.value.some((f) => f.key === activeFilterKey.value)) {
      activeFilterKey.value = 'all';
    }
    void nextTick().then(() => positionBar(false));
  },
);

onMounted(() => {
  restoreCalendarState();
  void nextTick().then(() => positionBar(false));

  if (typeof window !== 'undefined') {
    window.addEventListener('resize', handleResize);
  }

  if (navEl.value && typeof ResizeObserver !== 'undefined') {
    navResizeObserver = new ResizeObserver(() => positionBar(false));
    navResizeObserver.observe(navEl.value);
  }

  if (frameEl.value && typeof IntersectionObserver !== 'undefined' && !restoredFromNav) {
    introObserver = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            playInitialEnter();
            introObserver?.disconnect();
            introObserver = null;
            break;
          }
        }
      },
      { threshold: 0.15 },
    );
    introObserver.observe(frameEl.value);
  }

  removeStartListener = router.on('start', () => {
    saveCalendarState();
  });
});

function handleResize() {
  positionBar(false);
}

onBeforeUnmount(() => {
  cancelActiveAnimations();
  introObserver?.disconnect();
  introObserver = null;
  navResizeObserver?.disconnect();
  navResizeObserver = null;
  removeStartListener?.();
  if (typeof window !== 'undefined') {
    window.removeEventListener('resize', handleResize);
  }
});
</script>

<template>
  <div class="calendar-section-wrap">
    <section ref="frameEl" class="rc-frame" aria-labelledby="calendar-title">
      <div class="rc-top">
        <h2 id="calendar-title" class="rc-heading-title">Kalender lari</h2>
        <Link href="/jelajah" class="rc-see-all" aria-label="Lihat semua event">
          Lihat semua
        </Link>
      </div>

      <nav
        v-if="!loading && !error && filters.length > 1"
        ref="navEl"
        class="rc-nav"
        aria-label="Filter bulan"
      >
        <button
          v-for="tab in filters"
          :key="tab.key"
          type="button"
          class="rc-tab"
          :aria-pressed="activeFilterKey === tab.key"
          @click="selectFilter(tab.key)"
        >
          {{ tab.label }}
        </button>
        <span ref="barEl" class="rc-bar" aria-hidden="true"></span>
      </nav>

      <div
        v-if="loading"
        class="rc-skeleton-list"
        aria-busy="true"
        aria-label="Memuat kalender lari"
      >
        <div v-for="idx in 3" :key="idx" class="rc-skeleton-row">
          <div class="rc-skeleton-date"></div>
          <div class="rc-skeleton-lines">
            <div class="rc-skeleton-line is-long"></div>
            <div class="rc-skeleton-line is-short"></div>
          </div>
        </div>
      </div>

      <div v-else-if="error" class="rc-state-block">
        <p class="rc-state-copy">Kalender belum bisa dimuat.</p>
        <button type="button" class="btn-secondary rc-state-btn" @click="emit('retry')">
          Coba lagi
        </button>
      </div>

      <div v-else-if="events.length === 0" class="rc-state-block">
        <p class="rc-state-copy">Belum ada jadwal lari.</p>
        <Link href="/jelajah" class="btn-secondary rc-state-btn">Jelajahi event</Link>
      </div>

      <div v-else-if="filteredEntries.length === 0" class="rc-state-block">
        <p class="rc-state-copy">Tidak ada event pada bulan ini.</p>
        <button type="button" class="btn-secondary rc-state-btn" @click="selectFilter('all')">
          Kembali ke Semua
        </button>
      </div>

      <div v-else ref="listEl" class="rc-list">
        <RunCalendarRow
          v-for="entry in filteredEntries"
          :key="entry.event.id"
          :event="entry.event"
          :parsed-date="entry.parsedDate"
          :show-year-suffix="entry.parsedDate.valid && crossYearMonths.has(entry.parsedDate.month)"
          :expanded="expandedIds.has(entry.event.id)"
          :save-pending="pendingEventIds.has(entry.event.id)"
          :save-error="errorByEventId[entry.event.id] ?? null"
          @toggle-expand="toggleExpand"
          @toggle-save="handleToggleSave"
        />
      </div>
    </section>
  </div>
</template>

<style scoped>
.calendar-section-wrap {
  padding-inline: var(--gutter);
}

.rc-frame {
  --rc-ease: cubic-bezier(0.22, 1, 0.36, 1);
  container: raceAgenda / inline-size;
  box-sizing: border-box;
  min-inline-size: 0;
  overflow: hidden;
  padding: 20px 16px 0;
  border-radius: 26px;
  border: 1px solid transparent;
  background:
    linear-gradient(157deg, #202026, #141418 60%) padding-box,
    linear-gradient(150deg, #515158, #24242b 47%, #333339) border-box;
  box-shadow:
    0 18px 45px #0005,
    inset 0 1px #ffffff06;
}

@media (max-width: 639px) {
  .rc-frame {
    border-radius: 20px;
  }
}

.rc-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.rc-heading-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(1.4375rem, 4.5vw, 1.625rem);
  line-height: 1.15;
  font-weight: 700;
  letter-spacing: -0.045em;
  color: var(--ink);
}

.rc-see-all {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  padding: 0 4px;
  font-size: 0.875rem;
  font-weight: 700;
  color: #ff657a;
  text-decoration: none;
  white-space: nowrap;
  border-radius: 8px;
}

.rc-see-all:focus-visible {
  outline: 2px solid #9ccfff;
  outline-offset: 2px;
}

.rc-nav {
  position: relative;
  isolation: isolate;
  display: flex;
  align-items: center;
  gap: 4px;
  margin: 14px 0 0;
  border-bottom: 1px solid #ffffff14;
  overflow-x: auto;
  scrollbar-width: none;
}

.rc-nav::-webkit-scrollbar {
  display: none;
}

.rc-tab {
  flex-shrink: 0;
  min-height: 44px;
  padding: 0 10px;
  border: none;
  background: none;
  font-size: 0.8125rem;
  line-height: 1.38;
  font-weight: 600;
  color: var(--muted);
  cursor: pointer;
  white-space: nowrap;
  transition: color 180ms ease;
}

.rc-tab[aria-pressed='true'] {
  color: #ffffff;
}

.rc-tab:focus-visible {
  outline: 2px solid #9ccfff;
  outline-offset: -2px;
  border-radius: 8px;
}

.rc-bar {
  position: absolute;
  left: 0;
  bottom: 0;
  height: 2px;
  border-radius: 3px;
  background: #ff657a;
  pointer-events: none;
  transition:
    transform 320ms var(--rc-ease),
    width 320ms var(--rc-ease);
}

.rc-list {
  margin-inline: -16px;
  overflow: clip;
}

.rc-skeleton-list {
  padding-top: 8px;
}

.rc-skeleton-row {
  display: grid;
  grid-template-columns: 3rem minmax(0, 1fr);
  align-items: center;
  gap: 12px;
  padding: 19px 0;
}

.rc-skeleton-row + .rc-skeleton-row {
  border-top: 1px solid #ffffff12;
}

.rc-skeleton-date {
  width: 3rem;
  height: 2.75rem;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.08);
}

.rc-skeleton-lines {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.rc-skeleton-line {
  height: 12px;
  border-radius: 6px;
  background: rgba(255, 255, 255, 0.08);
}

.rc-skeleton-line.is-long {
  width: 68%;
  height: 15px;
}

.rc-skeleton-line.is-short {
  width: 44%;
}

.rc-state-block {
  padding: 20px 0 18px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
}

.rc-state-copy {
  margin: 0;
  color: var(--muted);
  font-size: 0.875rem;
}

.rc-state-btn {
  min-height: 44px;
}

@container raceAgenda (width < 370px) {
  .rc-frame {
    padding-inline: 12px;
  }

  .rc-list {
    margin-inline: -12px;
  }

  .rc-tab {
    padding-inline: 6px;
  }
}

@container raceAgenda (width >= 900px) {
  .rc-frame {
    padding: 22px 24px 0;
  }

  .rc-list {
    margin-inline: -24px;
  }
}

[data-motion='reduced'] .rc-tab,
[data-motion='reduced'] .rc-bar {
  transition: none !important;
}

@media (prefers-reduced-motion: reduce) {
  .rc-tab,
  .rc-bar {
    transition: none !important;
  }
}
</style>
