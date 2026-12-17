<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import type { AgendaCardData, EventListItem, OrganizerChipData, SharedPageProps } from '../types';
import { useHeroScrollEffects, useSectionReveal } from '../composables/useGsapMotion';
import { resolveOrganizerLogo } from '../utils/covers';
import BrandMark from '../components/BrandMark.vue';
import AppIcon from '../components/AppIcon.vue';
import HeroSlider, { type HeroSlide } from '../components/HeroSlider.vue';
import CategoryMenu from '../components/CategoryMenu.vue';
import EventCard from '../components/EventCard.vue';
import RunCalendar from '../components/calendar/RunCalendar.vue';
import ShellModal from '../components/ShellModal.vue';
import TicketQrModal from '../components/TicketQrModal.vue';

const HOME_STATE_KEY = 'melaju_home_state_v2';

const props = defineProps<{
  selectedCity: string;
  cities: string[];
  emptyForCity: boolean;
  agendaCard: AgendaCardData | null;
  announcement: {
    eventName: string;
    eventSlug: string;
    body: string;
    dateLabel: string;
  } | null;
  heroEvent: EventListItem | null;
  weekendEvents: EventListItem[];
  organizers: OrganizerChipData[];
  upcomingEvents: EventListItem[];
  savedEventIds: number[];
}>();

const page = usePage<SharedPageProps>();
const homeRootEl = ref<HTMLElement | null>(null);
const topbarEl = ref<HTMLElement | null>(null);
const heroSliderRef = ref<{ containerEl: HTMLElement | null; trackEl: HTMLElement | null } | null>(null);
const citySheetOpen = ref(false);
const quickQrOpen = ref(false);
const activeSlideIndex = ref(0);
const railEl = ref<HTMLElement | null>(null);
const headerBrandRef = ref<InstanceType<typeof BrandMark> | null>(null);
const failedOrgLogos = ref<Record<number, boolean>>({});

const heroHostEl = computed(() => heroSliderRef.value?.containerEl ?? null);
const heroTrackEl = computed(() => heroSliderRef.value?.trackEl ?? null);

const { refreshHeroScroll } = useHeroScrollEffects(heroHostEl, topbarEl, heroTrackEl);
const { refreshReveals } = useSectionReveal(homeRootEl);

const qrCenterLogoUrl = computed(() => {
  if (typeof window !== 'undefined') {
    const q = new URLSearchParams(window.location.search).get('qr_logo');
    if (q !== null) return q;
  }
  return '/images/melaju-icon.png';
});

const allCatalogEvents = computed<EventListItem[]>(() => {
  const map = new Map<number, EventListItem>();
  if (props.heroEvent) map.set(props.heroEvent.id, props.heroEvent);
  for (const ev of props.weekendEvents) map.set(ev.id, ev);
  for (const ev of props.upcomingEvents) map.set(ev.id, ev);
  return Array.from(map.values());
});

const heroSlides = computed<HeroSlide[]>(() => {
  const list: HeroSlide[] = [];
  const usedEventIds = new Set<number>();

  if (props.agendaCard) {
    const matched = allCatalogEvents.value.find(
      (ev) => ev.name.toLowerCase() === props.agendaCard?.title.toLowerCase(),
    ) ?? null;
    if (matched) usedEventIds.add(matched.id);

    list.push({
      kind: 'agenda',
      key: `agenda-${props.agendaCard.ticketId ?? 'current'}`,
      agenda: props.agendaCard,
      event: matched,
      announcementBody: props.announcement?.body ?? null,
    });
  }

  if (props.heroEvent && !usedEventIds.has(props.heroEvent.id)) {
    usedEventIds.add(props.heroEvent.id);
    list.push({
      kind: 'event',
      key: `event-${props.heroEvent.id}`,
      event: props.heroEvent,
    });
  }

  for (const ev of allCatalogEvents.value) {
    if (list.length >= 5) break;
    if (usedEventIds.has(ev.id)) continue;
    usedEventIds.add(ev.id);
    list.push({
      kind: 'event',
      key: `event-${ev.id}`,
      event: ev,
    });
  }

  return list;
});

const primaryHeroEventId = computed<number | null>(() => {
  const firstEventSlide = heroSlides.value.find((s) => s.kind === 'event');
  return firstEventSlide?.kind === 'event' ? firstEventSlide.event.id : null;
});

const nearbyHeading = computed(() =>
  props.selectedCity ? `Di sekitar ${props.selectedCity}` : 'Event mendatang',
);

const nearbyEvents = computed<EventListItem[]>(() => {
  const cityLower = props.selectedCity.toLowerCase();
  const pool = props.selectedCity
    ? allCatalogEvents.value.filter((ev) => ev.city.toLowerCase() === cityLower)
    : allCatalogEvents.value;
  const deduped = pool.filter((ev) => ev.id !== primaryHeroEventId.value);
  return deduped.length > 0 ? deduped : pool;
});

const singleCityEventOnly = computed(
  () => Boolean(props.selectedCity) && nearbyEvents.value.length <= 1,
);

const soonOpeningEvents = computed(() =>
  allCatalogEvents.value.filter((ev) => ev.serverStatus === 'upcoming').slice(0, 3),
);

const preferredDistances = computed(() => page.props.uiPrefs?.distances || []);

const distanceMatchedEvents = computed<EventListItem[]>(() => {
  if (preferredDistances.value.length === 0) return [];
  const wanted = new Set(preferredDistances.value.map((d) => d.toUpperCase()));
  return allCatalogEvents.value.filter((ev) =>
    ev.id !== primaryHeroEventId.value &&
    ev.categories.some((c) => wanted.has(c.code.toUpperCase())),
  );
});

const calendarEvents = computed(() => {
  const deduped = allCatalogEvents.value.filter((ev) => ev.id !== primaryHeroEventId.value);
  return deduped.length > 0 ? deduped : allCatalogEvents.value;
});

const quickDistanceOptions = ['5K', '10K', '21,1K', '42,2K'];

function saveHomeState() {
  if (typeof window === 'undefined') return;
  const activeKey = heroSlides.value[activeSlideIndex.value]?.key || '';
  sessionStorage.setItem(
    HOME_STATE_KEY,
    JSON.stringify({
      activeKey,
      scrollY: window.scrollY,
      railScrollLeft: railEl.value?.scrollLeft || 0,
    }),
  );
}

function restoreHomeState() {
  if (typeof window === 'undefined') return;
  const raw = sessionStorage.getItem(HOME_STATE_KEY);
  if (!raw) return;
  try {
    const parsed = JSON.parse(raw) as {
      activeKey?: string;
      scrollY?: number;
      railScrollLeft?: number;
    };
    if (parsed.activeKey) {
      const idx = heroSlides.value.findIndex((s) => s.key === parsed.activeKey);
      if (idx >= 0) activeSlideIndex.value = idx;
    }
    requestAnimationFrame(() => {
      if (typeof parsed.scrollY === 'number' && parsed.scrollY > 0) {
        window.scrollTo({ top: parsed.scrollY, behavior: 'auto' });
      }
      if (railEl.value && typeof parsed.railScrollLeft === 'number') {
        railEl.value.scrollLeft = parsed.railScrollLeft;
      }
      refreshHeroScroll();
    });
  } catch {
    // Ignore malformed state
  }
}

let removeStartListener: (() => void) | null = null;

onMounted(() => {
  restoreHomeState();
  void nextTick().then(() => {
    refreshHeroScroll();
    refreshReveals();
  });
  removeStartListener = router.on('start', () => {
    saveHomeState();
  });
});

onBeforeUnmount(() => {
  removeStartListener?.();
});

function chooseCity(nextCity: string) {
  citySheetOpen.value = false;
  activeSlideIndex.value = 0;
  router.get(
    '/home',
    nextCity ? { city: nextCity } : { all_cities: '1' },
    { preserveScroll: true },
  );
}

function toggleSave(eventId: number) {
  if (!eventId) return;
  router.post(`/me/saved/${eventId}`, {}, { preserveScroll: true });
}

function remindEvent(eventId: number) {
  router.post(`/me/reminders/${eventId}`, {}, { preserveScroll: true });
}
</script>

<template>
  <div ref="homeRootEl" class="home-page">
    <header ref="topbarEl" class="home-topbar">
      <div class="topbar-inner">
        <div class="mobile-only-brand">
          <button
            type="button"
            class="brand-easter-btn"
            aria-label="Melaju - ketuk untuk animasi logo"
            @click="headerBrandRef?.playPillBurst('easter-egg')"
          >
            <BrandMark
              ref="headerBrandRef"
              variant="lockup"
              size="sm"
              :ident-ambient="true"
              :ident-delay-ms="5000"
              data-brand-lockup-target
            />
          </button>
        </div>
        <div class="topbar-spacer"></div>

        <div class="topbar-actions">
          <button
            v-if="agendaCard && activeSlideIndex > 0"
            type="button"
            class="ticket-shortcut-btn"
            @click="agendaCard.canQuickQr ? (quickQrOpen = true) : router.visit(agendaCard.ctaHref)"
          >
            <AppIcon name="ticket" :size="16" />
            <span>Tiket</span>
          </button>

          <Link href="/jelajah" class="icon-btn is-glass" aria-label="Cari event">
            <AppIcon name="search" :size="20" />
          </Link>

          <Link href="/kabar" class="icon-btn is-glass bell-btn" aria-label="Pemberitahuan dan kabar event">
            <AppIcon name="bell" :size="20" />
            <span
              v-if="page.props.unreadNotificationCount > 0"
              class="bell-dot"
              aria-hidden="true"
            ></span>
          </Link>
        </div>
      </div>
    </header>

    <HeroSlider
      ref="heroSliderRef"
      :slides="heroSlides"
      :active-index="activeSlideIndex"
      :empty-city-label="emptyForCity ? selectedCity : ''"
      @update:active-index="activeSlideIndex = $event"
      @toggle-save="toggleSave"
      @open-quick-qr="quickQrOpen = true"
      @choose-city="citySheetOpen = true"
    />

    <CategoryMenu :selected-city="selectedCity" />

    <section v-if="nearbyEvents.length > 0" class="home-section" aria-label="Event sekitar">
      <div class="section-head">
        <div class="city-heading-group">
          <button type="button" class="city-heading-btn" @click="citySheetOpen = true">
            <h2 class="section-title">{{ nearbyHeading }}</h2>
            <AppIcon name="chevron-down" :size="18" />
          </button>
          <button
            v-if="!selectedCity"
            type="button"
            class="choose-city-pill"
            @click="citySheetOpen = true"
          >
            Pilih kota
          </button>
        </div>

        <Link
          :href="selectedCity ? `/jelajah?city=${encodeURIComponent(selectedCity)}` : '/jelajah'"
          class="see-all-link"
        >
          Lihat semua
        </Link>
      </div>

      <div ref="railEl" class="horizontal-rail">
        <div v-for="ev in nearbyEvents" :key="ev.id" class="rail-item">
          <EventCard :event="ev" variant="rail" @toggle-save="toggleSave" />
        </div>
      </div>

      <div v-if="singleCityEventOnly" class="expand-region-row">
        <button type="button" class="expand-region-btn" @click="chooseCity('')">
          Hanya 1 event di {{ selectedCity }}. Tampilkan semua kota
        </button>
      </div>
    </section>

    <section v-if="soonOpeningEvents.length > 0" class="home-section" aria-label="Pendaftaran segera dibuka">
      <div class="section-head">
        <h2 class="section-title">Pendaftaran segera dibuka</h2>
      </div>
      <div class="opening-list surface-card">
        <div v-for="ev in soonOpeningEvents" :key="ev.id" class="opening-row">
          <div class="opening-date tabular-nums">{{ ev.sessionDateLabel }}</div>
          <Link :href="`/event/${ev.slug}`" class="opening-mid">
            <div class="opening-title">{{ ev.name }}</div>
            <div class="opening-sub tabular-nums">Buka {{ ev.opensAtLabel }}</div>
          </Link>
          <button type="button" class="btn-secondary remind-btn" @click="remindEvent(ev.id)">
            Ingatkan
          </button>
        </div>
      </div>
    </section>

    <section data-reveal class="home-section" aria-label="Sesuai jarakmu">
      <div class="section-head">
        <h2 class="section-title">
          {{ preferredDistances.length > 0 ? 'Sesuai jarakmu' : 'Pilih jarak' }}
        </h2>
        <Link href="/preferensi" class="see-all-link">Atur preferensi</Link>
      </div>

      <div v-if="preferredDistances.length > 0 && distanceMatchedEvents.length > 0" class="horizontal-rail">
        <div v-for="ev in distanceMatchedEvents" :key="ev.id" class="rail-item">
          <EventCard :event="ev" variant="rail" @toggle-save="toggleSave" />
        </div>
      </div>

      <div v-else class="distance-pill-grid">
        <Link
          v-for="dist in quickDistanceOptions"
          :key="dist"
          :href="`/jelajah?distance=${encodeURIComponent(dist.replace(',', ''))}${selectedCity ? `&city=${encodeURIComponent(selectedCity)}` : ''}`"
          class="distance-pill surface-card"
        >
          <strong class="tabular-nums">{{ dist }}</strong>
          <span>Lihat di Jelajah</span>
        </Link>
      </div>
    </section>

    <section v-if="organizers.length > 0" data-reveal class="home-section" aria-label="Kenali penyelenggara">
      <div class="org-frame">
        <div class="org-frame-head">
          <h2 class="org-frame-title">Kenali penyelenggara</h2>
          <Link href="/jelajah" class="see-all-link">Lihat event</Link>
        </div>

        <div class="org-frame-list">
          <Link
            v-for="org in organizers"
            :key="org.id"
            :href="`/jelajah?organizer=${encodeURIComponent(org.slug)}`"
            class="org-frame-row"
          >
            <div
              v-if="resolveOrganizerLogo(org.slug) && !failedOrgLogos[org.id]"
              class="org-logo-stage"
            >
              <img
                :src="resolveOrganizerLogo(org.slug)!"
                :alt="org.name"
                class="org-logo-img"
                decoding="async"
                @error="failedOrgLogos[org.id] = true"
              />
            </div>
            <span v-else class="org-emblem-fallback">{{ org.initials }}</span>

            <div class="org-row-meta">
              <div class="org-name">{{ org.name }}</div>
              <div class="org-city">{{ org.city }} &middot; {{ org.eventCount }} event</div>
            </div>

            <span class="org-row-arrow" aria-hidden="true">
              <AppIcon name="chevron-right" :size="18" />
            </span>
          </Link>
        </div>
      </div>
    </section>

    <RunCalendar v-if="calendarEvents.length > 0" :events="calendarEvents" />

    <ShellModal :open="citySheetOpen" title="Pilih kota" variant="sheet" @close="citySheetOpen = false">
      <div class="city-sheet-list">
        <button
          type="button"
          class="city-row"
          :class="{ 'is-selected': selectedCity === '' }"
          @click="chooseCity('')"
        >
          <span>Semua kota</span>
          <AppIcon v-if="selectedCity === ''" name="check" :size="18" />
        </button>
        <button
          v-for="city in cities"
          :key="city"
          type="button"
          class="city-row"
          :class="{ 'is-selected': selectedCity.toLowerCase() === city.toLowerCase() }"
          @click="chooseCity(city)"
        >
          <span>{{ city }}</span>
          <AppIcon
            v-if="selectedCity.toLowerCase() === city.toLowerCase()"
            name="check"
            :size="18"
          />
        </button>
      </div>
    </ShellModal>

    <TicketQrModal
      :open="quickQrOpen"
      :event-name="agendaCard?.title || ''"
      :participant-name="agendaCard?.participantName || ''"
      :category-code="agendaCard?.categoryCode || ''"
      :bib-number="agendaCard?.bibNumber || null"
      :rpc-token="agendaCard?.rpcToken || null"
      :center-logo-url="qrCenterLogoUrl"
      @close="quickQrOpen = false"
    />
  </div>
</template>

<style scoped>
.home-page {
  display: flex;
  flex-direction: column;
  gap: 22px;
  padding-bottom: 24px;
}

.home-topbar {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  z-index: 25;
  padding: max(8px, var(--safe-top)) var(--gutter) 8px;
  background-color: rgba(9, 9, 12, var(--hdr-alpha, 0));
  border-bottom: 1px solid rgba(250, 250, 252, var(--hdr-border-alpha, 0));
  will-change: background-color;
}

@media (min-width: 960px) {
  .home-topbar {
    left: var(--sidebar-track);
    padding-top: 24px;
    padding-right: 32px;
  }

  .mobile-only-brand {
    display: none;
  }
}

.brand-easter-btn {
  padding: 0;
  border: none;
  background: transparent;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  border-radius: 999px;
  transition: transform 110ms var(--ease-enter);
}

.brand-easter-btn:active {
  transform: scale(0.95);
}

.topbar-inner {
  max-width: 1200px;
  margin-inline: auto;
  min-height: 48px;
  display: flex;
  align-items: center;
  gap: 10px;
}

.topbar-spacer {
  flex: 1;
}

.topbar-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ticket-shortcut-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid rgba(250, 250, 252, 0.22);
  background: rgba(9, 9, 12, 0.72);
  color: var(--ink);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
}

.bell-btn {
  position: relative;
}

.bell-dot {
  position: absolute;
  top: 11px;
  right: 11px;
  width: 9px;
  height: 9px;
  border-radius: 999px;
  background: var(--accent);
  border: 2px solid var(--surface);
}

.home-section {
  padding-inline: var(--gutter);
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.city-heading-group {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}

.city-heading-btn {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  padding: 0;
  min-height: 44px;
  border: none;
  background: transparent;
  color: var(--ink);
  cursor: pointer;
}

.choose-city-pill {
  min-height: 36px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.see-all-link {
  font-size: 14px;
  font-weight: 700;
  color: var(--accent);
  text-decoration: none;
  white-space: nowrap;
}

.horizontal-rail {
  display: flex;
  gap: 12px;
  margin-inline: calc(var(--gutter) * -1);
  padding-inline: var(--gutter);
  overflow-x: auto;
  scroll-snap-type: x mandatory;
  scrollbar-width: none;
}

.horizontal-rail::-webkit-scrollbar {
  display: none;
}

.rail-item {
  flex: 0 0 72%;
  scroll-snap-align: start;
}

@media (min-width: 600px) {
  .rail-item {
    flex: 0 0 45%;
  }
}

@media (min-width: 960px) {
  .horizontal-rail {
    margin-inline: 0;
    padding-inline: 0;
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    overflow: visible;
  }

  .rail-item {
    flex: auto;
  }
}

.expand-region-row {
  display: flex;
}

.expand-region-btn {
  padding: 8px 0;
  border: none;
  background: transparent;
  color: var(--accent);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  text-decoration: underline;
  text-underline-offset: 3px;
}

.opening-list {
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.opening-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
}

.opening-row:last-child {
  border-bottom: none;
}

.opening-date {
  width: 72px;
  flex-shrink: 0;
  font-size: 12px;
  font-weight: 700;
  color: var(--pending);
}

.opening-mid {
  flex: 1;
  min-width: 0;
  text-decoration: none;
  color: var(--ink);
}

.opening-title {
  font-size: 15px;
  font-weight: 700;
}

.opening-sub {
  font-size: 13px;
  color: var(--muted);
}

.remind-btn {
  min-height: 44px;
  padding: 0 14px;
  font-size: 13px;
}

.distance-pill-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

@media (min-width: 600px) {
  .distance-pill-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.distance-pill {
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  gap: 2px;
  text-decoration: none;
  color: var(--ink);
}

.distance-pill strong {
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 800;
}

.distance-pill span {
  font-size: 12px;
  color: var(--muted);
}

.org-frame {
  container: organizerWidget / inline-size;
  box-sizing: border-box;
  min-inline-size: 0;
  overflow: hidden;
  padding: 20px 18px 8px;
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
  .org-frame {
    border-radius: 20px;
  }
}

.org-frame-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 12px;
}

.org-frame-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(1.3125rem, 4.2vw, 1.5625rem);
  line-height: 1.15;
  font-weight: 700;
  letter-spacing: -0.04em;
  color: var(--ink);
}

.org-frame-list {
  display: flex;
  flex-direction: column;
}

.org-frame-row {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 14px;
  padding: 14px 4px;
  border-top: 1px solid rgba(250, 250, 252, 0.09);
  border-radius: 12px;
  text-decoration: none;
  color: var(--ink);
  transition: background-color 140ms ease;
}

.org-frame-row:hover {
  background: rgba(250, 250, 252, 0.03);
}

.org-logo-stage {
  height: 40px;
  width: auto;
  max-width: 150px;
  padding: 0;
  border-radius: 0;
  background: transparent;
  border: none;
  box-shadow: none;
  display: inline-flex;
  align-items: center;
  justify-content: flex-start;
  flex-shrink: 0;
}

.org-logo-img {
  height: 100%;
  width: auto;
  max-width: 100%;
  object-fit: contain;
  display: block;
  filter: brightness(0) invert(1);
}

.org-emblem-fallback {
  width: 54px;
  height: 54px;
  border-radius: 14px;
  background: var(--raised);
  border: 1px solid var(--border-strong);
  display: grid;
  place-items: center;
  font-family: var(--font-display);
  font-weight: 800;
  font-size: 16px;
  color: var(--accent);
  flex-shrink: 0;
}

.org-row-meta {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.org-name {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 700;
  line-height: 20px;
  color: var(--ink);
}

.org-city {
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.org-row-arrow {
  color: var(--muted);
  display: inline-grid;
  place-items: center;
  flex-shrink: 0;
}

@container organizerWidget (min-width: 520px) {
  .org-logo-stage {
    height: 46px;
    max-width: 190px;
    padding: 0;
  }
}

@container organizerWidget (max-width: 360px) {
  .org-frame-row {
    grid-template-columns: minmax(0, 1fr) auto;
    row-gap: 10px;
  }

  .org-logo-stage,
  .org-emblem-fallback {
    grid-column: 1 / -1;
    justify-self: start;
  }
}

.city-sheet-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.city-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 52px;
  padding: 0 16px;
  border-radius: 16px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink);
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
}

.city-row.is-selected {
  border-color: var(--accent);
  color: var(--accent);
}
</style>
