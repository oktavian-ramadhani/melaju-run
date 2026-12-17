<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import type { TicketCardData } from '../types';
import BrandMark from '../components/BrandMark.vue';
import TicketQrCode from '../components/TicketQrCode.vue';
import TicketQrModal from '../components/TicketQrModal.vue';
import MapSheet from '../components/MapSheet.vue';
import RpcLocationSheet from '../components/RpcLocationSheet.vue';
import EventRouteMap from '../components/EventRouteMap.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  ticket: TicketCardData;
}>();

const qrOpen = ref(false);
const mapOpen = ref(false);
const rpcOpen = ref(false);
const refreshing = ref(false);

const centerLogoUrl = computed(() => {
  if (typeof window !== 'undefined') {
    const q = new URLSearchParams(window.location.search).get('qr_logo');
    if (q !== null) return q;
  }
  return '/images/melaju-icon.png';
});

function refreshQrToken() {
  refreshing.value = true;
  router.post(
    `/me/tickets/${props.ticket.id}/refresh-token`,
    {},
    {
      preserveScroll: true,
      onFinish: () => {
        refreshing.value = false;
      },
    },
  );
}
</script>

<template>
  <div class="ticket-detail-page">
    <header class="top-nav-row">
      <Link href="/tiket" class="icon-btn" aria-label="Kembali ke Tiket">
        <AppIcon name="back" :size="20" />
      </Link>
      <span class="status-pill" :class="ticket.rpcStatus === 'picked_up' ? 'ok' : ticket.status === 'confirmed' ? 'ok' : 'pending'">
        {{ ticket.rpcStatusLabel }}
      </span>
    </header>

    <section class="pass-card surface-card">
      <div class="pass-brand-row">
        <BrandMark variant="mark" size="sm" />
        <span class="status-pill accent">{{ ticket.categoryName }}</span>
      </div>

      <div class="pass-header-copy">
        <h1 class="event-title" data-page-heading tabindex="-1">{{ ticket.eventName }}</h1>
        <div class="pass-runner">{{ ticket.bibDisplayName || ticket.participantDisplayName }}</div>
        <div class="pass-bib-label">Nomor BIB</div>
        <div class="pass-bib tabular-nums">{{ ticket.bibNumber || 'Belum dibagikan' }}</div>
      </div>

      <div v-if="ticket.status === 'confirmed'" class="qr-center-stage">
        <TicketQrCode
          :payload="ticket.rpcToken"
          :size="248"
          :logo-url="centerLogoUrl"
          :alt="`QR pengambilan race pack BIB ${ticket.bibNumber || ''}`"
        />
        <div v-if="ticket.rpcToken" class="manual-code tabular-nums">{{ ticket.rpcToken }}</div>
        <div class="meta-text tabular-nums">Diperbarui: {{ ticket.updatedAtLabel }}</div>

        <button
          v-if="ticket.rpcToken"
          type="button"
          class="btn-primary full-btn"
          @click="qrOpen = true"
        >
          <AppIcon name="qr" :size="20" />
          <span>Perbesar QR</span>
        </button>
      </div>

      <div v-else class="surface-card pending-qr-note">
        QR hanya muncul setelah status pendaftaran terkonfirmasi.
      </div>
    </section>

    <section class="surface-card info-block">
      <h2 class="section-title">Pengambilan race pack</h2>
      <div class="meta-text"><strong>Status:</strong> {{ ticket.rpcStatusLabel }}</div>
      <div v-if="ticket.rpcPickedUpAtLabel" class="meta-text tabular-nums">
        <strong>Waktu ambil:</strong> {{ ticket.rpcPickedUpAtLabel }}
      </div>
      <div class="meta-text"><strong>Lokasi:</strong> {{ ticket.rpcLocation }}</div>
      <div class="meta-text"><strong>Jadwal:</strong> {{ ticket.rpcScheduleLabel }}</div>
      <div v-if="ticket.rpcAddress" class="meta-text"><strong>Alamat:</strong> {{ ticket.rpcAddress }}</div>
      <div v-if="ticket.requirementsText" class="meta-text"><strong>Syarat:</strong> {{ ticket.requirementsText }}</div>

      <EventRouteMap
        v-if="ticket.routePublished && ticket.routeGeojson"
        :geojson="ticket.routeGeojson"
        :rpc-location="ticket.rpcLocation"
        :rpc-lat="ticket.rpcLat"
        :rpc-lng="ticket.rpcLng"
        :preview="true"
        @open-full="mapOpen = true"
        @select-rpc="rpcOpen = true"
      />

      <div class="guide-actions">
        <button
          v-if="ticket.routePublished && ticket.routeGeojson"
          type="button"
          class="btn-secondary"
          @click="mapOpen = true"
        >
          <AppIcon name="map" :size="17" />
          <span>Buka peta</span>
        </button>
        <button type="button" class="btn-secondary" @click="rpcOpen = true">
          <AppIcon name="pin" :size="17" />
          <span>Lokasi race pack</span>
        </button>
      </div>
    </section>

    <section class="surface-card info-block">
      <div class="section-head">
        <h2 class="section-title">Hasil resmi</h2>
        <span class="status-pill" :class="ticket.resultPublished ? 'ok' : 'neutral'">
          {{ ticket.resultPublished ? 'Terverifikasi' : 'Belum diumumkan' }}
        </span>
      </div>
      <template v-if="ticket.resultPublished">
        <div class="result-time tabular-nums">{{ ticket.officialTimeLabel || '-' }}</div>
        <div v-if="ticket.medalLabel" class="meta-text">Medali: {{ ticket.medalLabel }}</div>
      </template>
      <p v-else class="meta-text">Hasil belum diumumkan. Waktu finis dan medali tampil otomatis setelah EO menerbitkan hasil resmi.</p>
    </section>

    <TicketQrModal
      :open="qrOpen"
      :event-name="ticket.eventName"
      :participant-name="ticket.participantDisplayName"
      :category-code="ticket.categoryCode"
      :bib-number="ticket.bibNumber"
      :rpc-token="ticket.rpcToken"
      :center-logo-url="centerLogoUrl"
      :can-refresh="true"
      :refreshing="refreshing"
      @close="qrOpen = false"
      @refresh="refreshQrToken"
    />

    <MapSheet
      :open="mapOpen"
      :event-name="ticket.eventName"
      :route-summary="ticket.routeSummary"
      :route-revision-label="ticket.routeRevisionLabel"
      :geojson="ticket.routeGeojson"
      :rpc-location="ticket.rpcLocation"
      :rpc-lat="ticket.rpcLat"
      :rpc-lng="ticket.rpcLng"
      @close="mapOpen = false"
      @open-rpc="mapOpen = false; rpcOpen = true"
    />

    <RpcLocationSheet
      :open="rpcOpen"
      :venue-name="ticket.rpcLocation"
      :address="ticket.rpcAddress"
      :schedule-label="ticket.rpcScheduleLabel"
      :lat="ticket.rpcLat"
      :lng="ticket.rpcLng"
      @close="rpcOpen = false"
    />
  </div>
</template>

<style scoped>
.ticket-detail-page {
  max-width: 640px;
  margin-inline: auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.top-nav-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.pass-card {
  position: relative;
  overflow: hidden;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.pass-brand-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.pass-header-copy {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
}

.pass-runner {
  font-size: 16px;
  font-weight: 700;
}

.pass-bib-label {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--muted);
  margin-top: 6px;
}

.pass-bib {
  font-family: var(--font-display);
  font-size: 46px;
  font-weight: 800;
  line-height: 0.96;
}

.qr-center-stage {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 10px;
  padding-top: 6px;
}

.manual-code {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 13px;
  color: var(--ink);
  word-break: break-all;
  text-align: center;
}

.pending-qr-note {
  padding: 14px;
  font-size: 14px;
  color: var(--pending);
}

.info-block {
  padding: 18px;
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

.result-time {
  font-family: var(--font-display);
  font-size: 32px;
  font-weight: 800;
  color: var(--success);
}

.guide-actions {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.full-btn {
  width: 100%;
}
</style>
