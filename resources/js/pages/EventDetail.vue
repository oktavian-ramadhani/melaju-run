<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import type { EventDetailData, EventPhotosEntry } from '../types';
import { resolveEventCover, resolveEventLogo, resolveHeroFocalPoint } from '../utils/covers';
import { useCoverParallax } from '../composables/useGsapMotion';
import EventRouteMap from '../components/EventRouteMap.vue';
import MapSheet from '../components/MapSheet.vue';
import RpcLocationSheet from '../components/RpcLocationSheet.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  event: EventDetailData;
  existingTicketId: number | null;
  photosEntry?: EventPhotosEntry | null;
}>();

const coverHeroEl = ref<HTMLElement | null>(null);
const coverPhotoEl = ref<HTMLElement | null>(null);
const imgFailed = ref(false);
const mapSheetOpen = ref(false);
const rpcSheetOpen = ref(false);
const shareCopied = ref(false);

useCoverParallax(coverHeroEl, coverPhotoEl);

const defaultCategory = computed(
  () =>
    props.event.categories.find((c) => !c.isSoldOut) ||
    props.event.categories[0] ||
    null,
);

const selectedCategoryCode = ref<string>(defaultCategory.value?.code || '');
const selectedCategory = computed(() =>
  props.event.categories.find((c) => c.code === selectedCategoryCode.value),
);

const resolvedCover = computed(() => resolveEventCover(props.event.coverImageUrl));
const hasCoverImage = computed(() => Boolean(resolvedCover.value) && !imgFailed.value);
const heroFocusPoint = computed(() => resolveHeroFocalPoint(props.event.slug));
const eventLogoUrl = computed(() => resolveEventLogo(props.event.slug));
const logoFailed = ref(false);

function goBack() {
  if (typeof window !== 'undefined' && window.history.length > 1) {
    const refUrl = document.referrer || '';
    if (!refUrl || refUrl.includes(window.location.host)) {
      window.history.back();
      return;
    }
  }
  router.visit('/home');
}

const canRegister = computed(
  () => props.event.serverStatus === 'open' && !selectedCategory.value?.isSoldOut,
);

const ctaLabel = computed(() => {
  if (props.existingTicketId) return 'Buka tiket';
  if (props.event.serverStatus === 'upcoming') return 'Ingatkan saya';
  if (props.event.serverStatus === 'closed') return 'Pendaftaran ditutup';
  if (props.event.serverStatus === 'sold_out' || selectedCategory.value?.isSoldOut) {
    return 'Kuota habis';
  }
  return `Daftar ${selectedCategory.value?.code || ''}`.trim();
});

function toggleSave() {
  router.post(`/me/saved/${props.event.id}`, {}, { preserveScroll: true });
}

function toggleReminder() {
  router.post(`/me/reminders/${props.event.id}`, {}, { preserveScroll: true });
}

async function shareEvent() {
  const url = typeof window !== 'undefined' ? window.location.href : '';
  if (typeof navigator !== 'undefined' && navigator.share) {
    try {
      await navigator.share({ title: props.event.name, url });
      return;
    } catch {
      // Fallback to clipboard copy
    }
  }
  if (typeof navigator !== 'undefined' && navigator.clipboard && url) {
    await navigator.clipboard.writeText(url);
    shareCopied.value = true;
    setTimeout(() => {
      shareCopied.value = false;
    }, 2000);
  }
}
</script>

<template>
  <div
    class="detail-page"
    :style="{
      '--atmo': event.atmosphereColor || '#FF5365',
    }"
  >
    <div ref="coverHeroEl" class="cover-hero">
      <img
        v-if="hasCoverImage"
        ref="coverPhotoEl"
        :src="resolvedCover!"
        :alt="event.name"
        class="cover-photo"
        :style="{ objectPosition: heroFocusPoint }"
        @error="imgFailed = true"
      />
      <div v-else class="cover-fallback" aria-hidden="true">
        <span class="cover-fallback-tag">Lintasan {{ event.terrainLabel }}</span>
      </div>
      <div class="cover-atmo-glow" aria-hidden="true"></div>
      <div class="cover-scrim" aria-hidden="true"></div>

      <div class="floating-topbar">
        <button type="button" class="icon-btn is-glass" aria-label="Kembali" @click="goBack">
          <AppIcon name="back" :size="20" />
        </button>

        <div class="topbar-right">
          <button
            type="button"
            class="icon-btn is-glass"
            :aria-label="shareCopied ? 'Tautan disalin' : 'Bagikan event'"
            @click="shareEvent"
          >
            <AppIcon :name="shareCopied ? 'check' : 'share'" :size="19" />
          </button>
          <button
            type="button"
            class="icon-btn is-glass"
            :class="{ 'is-saved': event.saved }"
            :aria-label="event.saved ? 'Hapus dari simpanan' : 'Simpan event'"
            :aria-pressed="event.saved"
            @click="toggleSave"
          >
            <AppIcon :name="event.saved ? 'bookmark-filled' : 'bookmark'" :size="19" />
          </button>
        </div>
      </div>
    </div>

    <div class="detail-shell">
      <div class="emblem-row">
        <div v-if="eventLogoUrl && !logoFailed" class="eo-logo-plaque">
          <img
            :src="eventLogoUrl"
            :alt="event.name"
            class="eo-logo-img"
            decoding="async"
            @error="logoFailed = true"
          />
        </div>
        <div v-else class="eo-emblem">{{ event.organizerInitials }}</div>
        <span class="status-pill neutral">{{ event.terrainLabel }}</span>
        <span v-if="event.isDemoData" class="status-pill pending">Data simulasi</span>
      </div>

      <div class="detail-grid">
        <div class="detail-main-col">
          <header class="detail-head">
            <h1 class="event-title" data-page-heading tabindex="-1">{{ event.name }}</h1>
            <div class="eo-byline">Diselenggarakan oleh {{ event.organizerName }}</div>

            <div class="facts-stack">
              <div class="fact-item tabular-nums">
                <AppIcon name="calendar" :size="17" />
                <span>{{ event.sessionDateLabel }} ({{ event.timezone }})</span>
              </div>
              <div class="fact-item">
                <AppIcon name="pin" :size="17" />
                <span>{{ event.venue }} · {{ event.city }}</span>
              </div>
              <button type="button" class="inline-map-link" @click="mapSheetOpen = true">
                <AppIcon name="map" :size="16" />
                <span>Buka peta titik start</span>
              </button>
            </div>
          </header>

          <div v-if="event.organizerAnnouncement" class="ann-callout surface-card">
            <div class="ann-top">
              <span class="status-pill pending">Pemberitahuan penyelenggara</span>
              <span v-if="event.organizerAnnouncementAtLabel" class="meta-text">
                {{ event.organizerAnnouncementAtLabel }}
              </span>
            </div>
            <p class="ann-copy">{{ event.organizerAnnouncement }}</p>
          </div>

          <section class="detail-section">
            <h2 class="section-title">Tentang</h2>
            <p class="section-body">{{ event.summary }}</p>
          </section>

          <section class="detail-section">
            <div class="section-head">
              <h2 class="section-title">Rute dan elevasi</h2>
              <span class="status-pill neutral">{{ event.routeRevisionLabel }}</span>
            </div>
            <p class="section-body">{{ event.routeSummary }}</p>

            <EventRouteMap
              v-if="event.routePublished && event.routeGeojson"
              :geojson="event.routeGeojson"
              :rpc-location="event.rpcLocation"
              :rpc-lat="event.rpcLat"
              :rpc-lng="event.rpcLng"
              :preview="true"
              @open-full="mapSheetOpen = true"
              @select-rpc="rpcSheetOpen = true"
            />
            <div v-else class="surface-card pending-box">
              Peta rute lengkap akan diterbitkan panitia mendekati hari lomba.
            </div>

            <div class="guide-btn-row">
              <button
                v-if="event.routePublished && event.routeGeojson"
                type="button"
                class="btn-secondary"
                @click="mapSheetOpen = true"
              >
                <AppIcon name="map" :size="17" />
                <span>Buka peta</span>
              </button>
              <button type="button" class="btn-secondary" @click="rpcSheetOpen = true">
                <AppIcon name="pin" :size="17" />
                <span>Lokasi race pack</span>
              </button>
            </div>
          </section>

          <section v-if="event.facilities.length > 0" class="detail-section">
            <h2 class="section-title">Fasilitas peserta</h2>
            <ul class="facility-list">
              <li v-for="item in event.facilities" :key="item" class="facility-item">
                <AppIcon name="check" :size="16" class="ok-ico" />
                <span>{{ item }}</span>
              </li>
            </ul>
          </section>

          <section class="detail-section">
            <h2 class="section-title">Jadwal pengambilan race pack &amp; syarat</h2>
            <div class="surface-card info-box">
              <div><strong>Lokasi:</strong> {{ event.rpcLocation }}</div>
              <div><strong>Jadwal:</strong> {{ event.rpcScheduleLabel }}</div>
              <div v-if="event.rpcAddress"><strong>Alamat:</strong> {{ event.rpcAddress }}</div>
              <div v-if="event.requirementsText" class="req-divider">
                <strong>Syarat peserta:</strong> {{ event.requirementsText }}
              </div>
            </div>
          </section>

          <section v-if="event.cancellationPolicy" class="detail-section">
            <h2 class="section-title">Kebijakan pembatalan</h2>
            <p class="section-body">{{ event.cancellationPolicy }}</p>
          </section>

          <section v-if="event.faq.length > 0" class="detail-section">
            <h2 class="section-title">Pertanyaan umum</h2>
            <div class="faq-stack">
              <details v-for="item in event.faq" :key="item.q" class="surface-card faq-item">
                <summary class="faq-q">{{ item.q }}</summary>
                <p class="faq-a">{{ item.a }}</p>
              </details>
            </div>
          </section>

          <section v-if="photosEntry?.enabled" class="detail-section">
            <h2 class="section-title">Dokumentasi foto</h2>
            <div v-if="photosEntry.available && photosEntry.href" class="surface-card photos-entry-card">
              <div class="photos-entry-copy">
                <strong>{{ photosEntry.statusLabel }}</strong>
                <p class="meta-text">
                  Cari foto lombamu dengan selfie atau nomor BIB tanpa mengulang proses daftar.
                </p>
              </div>
              <Link :href="photosEntry.href" class="btn-secondary photos-entry-btn">
                <AppIcon name="camera" :size="18" />
                <span>Cari foto</span>
              </Link>
            </div>
            <div v-else class="surface-card info-box">
              <div>{{ photosEntry.statusLabel }}</div>
            </div>
          </section>

          <section class="detail-section">
            <h2 class="section-title">Kontak panitia</h2>
            <div class="surface-card info-box">
              <div><strong>Email:</strong> {{ event.organizerContactEmail }}</div>
              <div v-if="event.organizerContactPhone">
                <strong>Telepon/WhatsApp:</strong> {{ event.organizerContactPhone }}
              </div>
            </div>
          </section>
        </div>

        <aside class="detail-sticky-col">
          <div class="surface-card picker-panel">
            <div class="picker-head">
              <div>
                <div class="meta-text">Pilih kategori</div>
                <div class="picker-window tabular-nums">
                  Pendaftaran: {{ event.opensAtLabel }} s.d. {{ event.closesAtLabel }}
                </div>
              </div>
            </div>

            <div class="cat-radio-stack" role="radiogroup" aria-label="Pilih kategori lomba">
              <button
                v-for="cat in event.categories"
                :key="cat.id"
                type="button"
                class="cat-card"
                :class="{
                  'is-selected': selectedCategoryCode === cat.code,
                  'is-soldout': cat.isSoldOut,
                }"
                @click="selectedCategoryCode = cat.code"
              >
                <div class="cat-top">
                  <span class="cat-name">{{ cat.name }}</span>
                  <span class="cat-price tabular-nums">{{ cat.priceLabel }}</span>
                </div>
                <div class="cat-meta tabular-nums">
                  <span>{{ cat.distanceLabel }} · Start {{ cat.flagOffLabel }} · {{ cat.cutoffLabel }}</span>
                </div>
                <div class="cat-quota tabular-nums">
                  <span v-if="cat.isSoldOut" class="status-pill danger">Kuota habis (terisi penuh)</span>
                  <span v-else class="status-pill ok">Tersisa {{ cat.availableQuota }} slot</span>
                </div>
              </button>
            </div>

            <div class="desktop-cta-block">
              <div class="dock-price-summary tabular-nums">
                <span class="meta-text">Biaya kategori terpilih</span>
                <strong class="dock-total">{{ selectedCategory?.totalLabel || 'Gratis' }}</strong>
              </div>

              <Link v-if="existingTicketId" :href="`/tiket/${existingTicketId}`" class="btn-primary full-btn">
                Buka tiket
              </Link>
              <button
                v-else-if="event.serverStatus === 'upcoming'"
                type="button"
                class="btn-secondary full-btn"
                @click="toggleReminder"
              >
                <AppIcon name="bell" :size="18" />
                <span>{{ event.reminded ? 'Pengingat aktif' : 'Ingatkan saya' }}</span>
              </button>
              <Link
                v-else-if="canRegister"
                :href="`/event/${event.slug}/daftar?category=${encodeURIComponent(selectedCategoryCode)}`"
                class="btn-primary full-btn"
              >
                <span>{{ ctaLabel }}</span>
                <AppIcon name="chevron-right" :size="18" />
              </Link>
              <button v-else type="button" class="btn-primary full-btn" disabled>
                {{ ctaLabel }}
              </button>
            </div>
          </div>
        </aside>
      </div>
    </div>

    <div class="mobile-checkout-dock">
      <div class="mobile-dock-inner">
        <div class="tabular-nums">
          <div class="meta-text">{{ selectedCategory?.code || 'Kategori' }}</div>
          <div class="dock-total">{{ selectedCategory?.totalLabel || 'Gratis' }}</div>
        </div>

        <Link v-if="existingTicketId" :href="`/tiket/${existingTicketId}`" class="btn-primary dock-cta-btn">
          Buka tiket
        </Link>
        <button
          v-else-if="event.serverStatus === 'upcoming'"
          type="button"
          class="btn-secondary dock-cta-btn"
          @click="toggleReminder"
        >
          {{ event.reminded ? 'Pengingat aktif' : 'Ingatkan saya' }}
        </button>
        <Link
          v-else-if="canRegister"
          :href="`/event/${event.slug}/daftar?category=${encodeURIComponent(selectedCategoryCode)}`"
          class="btn-primary dock-cta-btn"
        >
          {{ ctaLabel }}
        </Link>
        <button v-else type="button" class="btn-primary dock-cta-btn" disabled>
          {{ ctaLabel }}
        </button>
      </div>
    </div>

    <MapSheet
      :open="mapSheetOpen"
      :event-name="event.name"
      :route-summary="event.routeSummary"
      :route-revision-label="event.routeRevisionLabel"
      :geojson="event.routeGeojson"
      :rpc-location="event.rpcLocation"
      :rpc-lat="event.rpcLat"
      :rpc-lng="event.rpcLng"
      @close="mapSheetOpen = false"
      @open-rpc="mapSheetOpen = false; rpcSheetOpen = true"
    />

    <RpcLocationSheet
      :open="rpcSheetOpen"
      :venue-name="event.rpcLocation"
      :address="event.rpcAddress"
      :schedule-label="event.rpcScheduleLabel"
      :lat="event.rpcLat"
      :lng="event.rpcLng"
      @close="rpcSheetOpen = false"
    />
  </div>
</template>

<style scoped>
.detail-page {
  position: relative;
  padding-bottom: calc(96px + var(--safe-bottom));
}

.cover-hero {
  position: relative;
  height: clamp(240px, 40dvh, 340px);
  overflow: hidden;
  background: var(--surface);
}

.cover-photo {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.cover-fallback {
  width: 100%;
  height: 100%;
  display: grid;
  place-items: center;
  background: linear-gradient(145deg, #211a26 0%, #09090c 100%);
}

.cover-fallback-tag {
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: rgba(183, 183, 194, 0.65);
}

.cover-atmo-glow {
  position: absolute;
  inset: 0;
  background: radial-gradient(circle at 30% 10%, var(--atmo), transparent 65%);
  opacity: 0.18;
  pointer-events: none;
}

.cover-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(9, 9, 12, 0.35) 0%, transparent 45%, #09090c 100%);
  pointer-events: none;
}

.floating-topbar {
  position: absolute;
  top: max(12px, var(--safe-top));
  left: var(--gutter);
  right: var(--gutter);
  z-index: 4;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.topbar-right {
  display: flex;
  gap: 8px;
}

.icon-btn.is-saved {
  color: var(--accent);
}

.detail-shell {
  padding: 0 var(--gutter);
  position: relative;
  z-index: 3;
}

.emblem-row {
  margin-top: -34px;
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: 10px;
  margin-bottom: 14px;
}

.eo-logo-plaque {
  height: 48px;
  width: auto;
  max-width: min(190px, 62vw);
  padding: 0;
  background: transparent;
  border: none;
  box-shadow: none;
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}

.eo-logo-img {
  height: 100%;
  width: auto;
  max-width: 100%;
  object-fit: contain;
  display: block;
  filter: brightness(0) invert(1) drop-shadow(0 4px 14px rgb(0 0 0 / 55%));
}

.eo-emblem {
  width: 68px;
  height: 68px;
  border-radius: 20px;
  background: var(--surface);
  border: 2px solid var(--border-strong);
  display: grid;
  place-items: center;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
  color: var(--accent);
  box-shadow: 0 10px 24px rgb(0 0 0 / 50%);
}

.detail-grid {
  display: grid;
  gap: 24px;
  grid-template-columns: minmax(0, 1fr);
}

@media (min-width: 960px) {
  .detail-page {
    padding-bottom: 32px;
  }

  .detail-grid {
    grid-template-columns: minmax(0, 1fr) 380px;
    align-items: start;
  }

  .mobile-checkout-dock {
    display: none;
  }
}

.detail-main-col {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.detail-head {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.eo-byline {
  font-size: 14px;
  font-weight: 600;
  color: var(--muted);
}

.facts-stack {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin-top: 4px;
}

.fact-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  color: var(--muted);
}

.inline-map-link {
  align-self: flex-start;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 40px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--accent);
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}

.ann-callout {
  padding: 16px;
  border-color: rgba(255, 209, 124, 0.35);
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.ann-top {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px;
}

.ann-copy {
  margin: 0;
  font-size: 15px;
  color: var(--ink);
}

.detail-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.section-body {
  margin: 0;
  font-size: 15px;
  line-height: 1.6;
  color: var(--muted);
}

.guide-btn-row {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.pending-box,
.info-box {
  padding: 16px;
  font-size: 14px;
  line-height: 1.55;
  color: var(--muted);
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.req-divider {
  padding-top: 8px;
  border-top: 1px solid var(--border);
}

.facility-list {
  margin: 0;
  padding: 0;
  list-style: none;
  display: grid;
  gap: 8px;
}

.facility-item {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 15px;
  color: var(--ink);
}

.ok-ico {
  color: var(--success);
  flex-shrink: 0;
}

.faq-stack {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.faq-item {
  padding: 14px 16px;
}

.faq-q {
  font-weight: 700;
  cursor: pointer;
}

.faq-a {
  margin: 8px 0 0;
  font-size: 14px;
  color: var(--muted);
}

.detail-sticky-col {
  position: sticky;
  top: 24px;
}

.picker-panel {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.picker-window {
  margin-top: 2px;
  font-size: 13px;
  font-weight: 600;
  color: var(--ink);
}

.cat-radio-stack {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cat-card {
  width: 100%;
  padding: 14px;
  border-radius: 18px;
  border: 1.5px solid var(--border-strong);
  background: var(--raised);
  text-align: left;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.cat-card.is-selected {
  border-color: var(--accent);
  background: rgba(255, 83, 101, 0.12);
}

.cat-card.is-soldout {
  opacity: 0.72;
}

.cat-top {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

.cat-name {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 800;
  color: var(--ink);
}

.cat-price {
  font-size: 15px;
  font-weight: 700;
  color: var(--ink);
}

.cat-meta {
  font-size: 13px;
  color: var(--muted);
}

.desktop-cta-block {
  display: none;
}

@media (min-width: 960px) {
  .desktop-cta-block {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding-top: 6px;
    border-top: 1px solid var(--border);
  }
}

.dock-price-summary {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
}

.dock-total {
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
  color: var(--ink);
}

.full-btn {
  width: 100%;
}

.mobile-checkout-dock {
  position: fixed;
  inset-inline: 0;
  bottom: 0;
  z-index: 32;
  background: rgba(23, 23, 28, 0.94);
  border-top: 1px solid var(--border-strong);
  padding: 12px var(--gutter) calc(12px + var(--safe-bottom));
}

@supports (backdrop-filter: blur(16px)) {
  .mobile-checkout-dock {
    background: rgb(23 23 28 / 88%);
    backdrop-filter: blur(16px);
  }
}

.mobile-dock-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
}

.dock-cta-btn {
  min-width: 170px;
}

.photos-entry-card {
  padding: 16px 18px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
}

.photos-entry-copy {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 200px;
  flex: 1;
}

.photos-entry-copy p {
  margin: 0;
}

.photos-entry-btn {
  flex-shrink: 0;
}
</style>
