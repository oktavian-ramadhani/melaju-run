<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import QRCode from 'qrcode';
import type { SharedPageProps, TicketCardData } from '../types';
import BrandMark from '../components/BrandMark.vue';
import TicketQrModal from '../components/TicketQrModal.vue';
import MapSheet from '../components/MapSheet.vue';
import RpcLocationSheet from '../components/RpcLocationSheet.vue';
import EventRouteMap from '../components/EventRouteMap.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  ticket: TicketCardData;
  guestToken: string;
}>();

const page = usePage<SharedPageProps>();
const qrModalOpen = ref(false);
const mapSheetOpen = ref(false);
const rpcSheetOpen = ref(false);
const qrisQrDataUrl = ref('');
const resending = ref(false);

const centerLogoUrl = computed(() => {
  if (typeof window !== 'undefined') {
    const q = new URLSearchParams(window.location.search).get('qr_logo');
    if (q !== null) return q;
  }
  return '/images/melaju-icon.png';
});

const isConfirmed = computed(() => props.ticket.status === 'confirmed');
const needsPayment = computed(
  () => props.ticket.paymentStatus === 'pending_payment' || props.ticket.paymentStatus === 'rejected',
);
const isInReview = computed(() => props.ticket.paymentStatus === 'proof_in_review');
const isExpired = computed(() => props.ticket.paymentStatus === 'expired');

const proofForm = useForm<{ proof_image: File | null }>({
  proof_image: null,
});

watch(
  () => [needsPayment.value, props.ticket.qrisPayload],
  async ([need, payload]) => {
    if (!need || !payload || typeof payload !== 'string') {
      qrisQrDataUrl.value = '';
      return;
    }
    try {
      qrisQrDataUrl.value = await QRCode.toDataURL(`${payload}:${props.ticket.paymentReference || 'REG'}`, {
        errorCorrectionLevel: 'M',
        margin: 4,
        width: 220,
        color: { dark: '#09090C', light: '#FFFFFF' },
      });
    } catch {
      qrisQrDataUrl.value = '';
    }
  },
  { immediate: true },
);

function onSelectProofFile(ev: Event) {
  const input = ev.target as HTMLInputElement;
  proofForm.proof_image = input.files?.[0] ?? null;
}

function submitProof() {
  if (!proofForm.proof_image) return;
  proofForm.post(`/tickets/guest/${props.guestToken}/proof`, {
    forceFormData: true,
    preserveScroll: true,
  });
}

function resendClaimEmail() {
  resending.value = true;
  router.post(
    `/tickets/guest/${props.guestToken}/resend-claim`,
    {},
    {
      preserveScroll: true,
      onFinish: () => {
        resending.value = false;
      },
    },
  );
}

function downloadCalendar() {
  const uid = `melaju-${props.ticket.id}@melaju.run`;
  const summary = `${props.ticket.eventName} (${props.ticket.categoryCode})`;
  const loc = `${props.ticket.venue}, ${props.ticket.city}`;
  const ics = [
    'BEGIN:VCALENDAR',
    'VERSION:2.0',
    'PRODID:-//melaju.run//ID',
    'BEGIN:VEVENT',
    `UID:${uid}`,
    `SUMMARY:${summary}`,
    `LOCATION:${loc}`,
    `DESCRIPTION:BIB ${props.ticket.bibNumber || '-'} | RPC: ${props.ticket.rpcLocation} (${props.ticket.rpcScheduleLabel})`,
    'END:VEVENT',
    'END:VCALENDAR',
  ].join('\r\n');
  const blob = new Blob([ics], { type: 'text/calendar;charset=utf-8' });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = `${props.ticket.eventSlug}.ics`;
  link.click();
  URL.revokeObjectURL(url);
}
</script>

<template>
  <div class="guest-ticket-page">
    <header class="guest-top">
      <Link href="/home" class="icon-btn" aria-label="Kembali ke Beranda">
        <AppIcon name="back" :size="20" />
      </Link>
      <div>
        <div class="status-pill neutral">Akses tiket tamu</div>
      </div>
    </header>

    <h1 class="event-title" data-page-heading tabindex="-1">{{ ticket.eventName }}</h1>

    <template v-if="isConfirmed">
      <section class="pass-card surface-card">
        <div class="pass-top">
          <div class="pass-top-left">
            <BrandMark variant="mark" size="sm" />
            <span class="status-pill accent">{{ ticket.categoryName }}</span>
          </div>
          <span class="status-pill ok">{{ ticket.rpcStatusLabel }}</span>
        </div>

        <div class="pass-bib-label">Nomor BIB</div>
        <div class="pass-bib tabular-nums">{{ ticket.bibNumber || 'Belum dibagikan' }}</div>
        <div class="pass-runner">{{ ticket.bibDisplayName || ticket.participantDisplayName }}</div>
        <div class="meta-text tabular-nums">{{ ticket.sessionDateLabel }} · {{ ticket.venue }}</div>

        <div class="pass-cta-row">
          <button type="button" class="btn-primary pass-cta" @click="qrModalOpen = true">
            <AppIcon name="qr" :size="20" />
            <span>Tampilkan QR</span>
          </button>
          <button type="button" class="btn-secondary pass-cta" @click="downloadCalendar">
            <AppIcon name="calendar" :size="18" />
            <span>Tambah ke kalender</span>
          </button>
        </div>
      </section>

      <section class="surface-card guide-card">
        <div class="section-title">Panduan acara &amp; pengambilan race pack</div>
        <p class="meta-text">{{ ticket.routeSummary }}</p>

        <EventRouteMap
          v-if="ticket.routePublished && ticket.routeGeojson"
          :geojson="ticket.routeGeojson"
          :rpc-location="ticket.rpcLocation"
          :rpc-lat="ticket.rpcLat"
          :rpc-lng="ticket.rpcLng"
          :preview="true"
          @open-full="mapSheetOpen = true"
          @select-rpc="rpcSheetOpen = true"
        />

        <div class="guide-actions">
          <button
            v-if="ticket.routePublished && ticket.routeGeojson"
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

      <section class="surface-card claim-box">
        <div class="meta-text">Akses akun (opsional)</div>
        <template v-if="ticket.claimConnected">
          <div class="claim-title">Tiket ini sudah terhubung dengan akun kamu</div>
          <Link href="/tiket" class="btn-primary full-btn">Buka di Tiket</Link>
        </template>
        <template v-else>
          <div class="claim-title">Simpan tiket ini ke akun melaju.run</div>
          <p class="meta-text">
            QR pengambilan race pack sudah aktif dan siap dipakai. Jika butuh tautan klaim baru ke
            <strong>{{ ticket.ticketEmail }}</strong>, kirim ulang tanpa mengubah QR yang berlaku.
          </p>
          <button
            type="button"
            class="btn-secondary full-btn"
            :disabled="resending"
            @click="resendClaimEmail"
          >
            <AppIcon name="mail" :size="17" />
            <span>{{ resending ? 'Mengirim ulang...' : 'Kirim ulang email tautan klaim' }}</span>
          </button>
        </template>
      </section>
    </template>

    <template v-else-if="needsPayment">
      <section class="surface-card payment-card">
        <div class="payment-top">
          <span class="status-pill pending">
            {{ ticket.paymentStatus === 'rejected' ? 'Bukti ditolak panitia' : 'Menunggu pembayaran QRIS' }}
          </span>
          <span class="status-pill danger">Bukan QR pengambilan race pack</span>
        </div>

        <div class="price-display tabular-nums">{{ ticket.totalLabel }}</div>
        <div class="payment-meta tabular-nums">
          <div><strong>Penerima:</strong> {{ ticket.qrisRecipientName }}</div>
          <div><strong>Nomor pesanan:</strong> {{ ticket.paymentReference }}</div>
          <div v-if="ticket.paymentExpiresAtLabel">
            <strong>Batas waktu server:</strong> {{ ticket.paymentExpiresAtLabel }}
          </div>
        </div>

        <div v-if="ticket.paymentRejectionReason" class="reject-reason-box">
          <strong>Alasan penolakan:</strong> {{ ticket.paymentRejectionReason }}
        </div>

        <div class="qris-plate">
          <img
            v-if="qrisQrDataUrl"
            :src="qrisQrDataUrl"
            alt="Kode QRIS pembayaran simulasi"
            class="qris-img"
          />
          <div class="qris-caption">QRIS Pembayaran Demo · Bukan QR pengambilan race pack</div>
        </div>

        <form class="proof-form" @submit.prevent="submitProof">
          <label for="proof_image" class="proof-label">Unggah bukti bayar (JPG, PNG, WEBP, PDF maks. 5 MB)</label>
          <input
            id="proof_image"
            type="file"
            accept=".jpg,.jpeg,.png,.webp,.pdf"
            required
            class="field-input"
            @change="onSelectProofFile"
          />
          <p v-if="proofForm.errors.proof_image" class="field-error">{{ proofForm.errors.proof_image }}</p>
          <button
            type="submit"
            class="btn-primary full-btn"
            :disabled="proofForm.processing || !proofForm.proof_image"
          >
            <AppIcon name="upload" :size="18" />
            <span>{{ proofForm.processing ? 'Mengunggah...' : 'Unggah bukti bayar' }}</span>
          </button>
        </form>
      </section>
    </template>

    <template v-else-if="isInReview">
      <section class="surface-card review-card">
        <span class="status-pill pending">Sedang mengecek pembayaranmu</span>
        <h2 class="section-title">Bukti pembayaran diterima</h2>
        <p class="meta-text">
          Panitia {{ ticket.organizerName }} sedang mencocokkan pembayaran untuk pesanan
          <strong>{{ ticket.paymentReference }}</strong>. Setelah disetujui, BIB dan QR terbit dan dikirim ke {{ ticket.ticketEmail }}.
        </p>
        <button type="button" class="btn-secondary full-btn" @click="router.reload()">
          <AppIcon name="refresh" :size="17" />
          <span>Periksa lagi</span>
        </button>
      </section>
    </template>

    <template v-else-if="isExpired">
      <section class="surface-card review-card">
        <span class="status-pill danger">Kedaluwarsa</span>
        <h2 class="section-title">Batas waktu reservasi berakhir</h2>
        <p class="meta-text">Cek kembali kuota dan harga terbaru pada halaman acara sebelum memesan ulang. Jika dana terlanjur masuk setelah kedaluwarsa, hubungi panitia sambil mencantumkan nomor pesanan {{ ticket.paymentReference || '-' }}.</p>
        <Link :href="`/event/${ticket.eventSlug}`" class="btn-primary full-btn">Buka halaman event</Link>
      </section>
    </template>

    <div v-if="page.props.demoLoginEnabled" class="dev-link-row">
      <Link href="/dev/mailbox" class="btn-secondary full-btn">
        <AppIcon name="mail" :size="17" />
        <span>Buka Kotak Masuk Dev</span>
      </Link>
    </div>

    <TicketQrModal
      :open="qrModalOpen"
      :event-name="ticket.eventName"
      :participant-name="ticket.participantDisplayName"
      :category-code="ticket.categoryCode"
      :bib-number="ticket.bibNumber"
      :rpc-token="ticket.rpcToken"
      :center-logo-url="centerLogoUrl"
      @close="qrModalOpen = false"
    />

    <MapSheet
      :open="mapSheetOpen"
      :event-name="ticket.eventName"
      :route-summary="ticket.routeSummary"
      :route-revision-label="ticket.routeRevisionLabel"
      :geojson="ticket.routeGeojson"
      :rpc-location="ticket.rpcLocation"
      :rpc-lat="ticket.rpcLat"
      :rpc-lng="ticket.rpcLng"
      @close="mapSheetOpen = false"
      @open-rpc="mapSheetOpen = false; rpcSheetOpen = true"
    />

    <RpcLocationSheet
      :open="rpcSheetOpen"
      :venue-name="ticket.rpcLocation"
      :address="ticket.rpcAddress"
      :schedule-label="ticket.rpcScheduleLabel"
      :lat="ticket.rpcLat"
      :lng="ticket.rpcLng"
      @close="rpcSheetOpen = false"
    />
  </div>
</template>

<style scoped>
.guest-ticket-page {
  max-width: 640px;
  margin-inline: auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.guest-top {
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
  gap: 8px;
}

.pass-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.pass-top-left {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.pass-bib-label {
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--muted);
  margin-top: 6px;
}

.pass-bib {
  font-family: var(--font-display);
  font-size: clamp(40px, 10vw, 56px);
  font-weight: 800;
  line-height: 0.96;
  color: var(--ink);
}

.pass-runner {
  font-size: 17px;
  font-weight: 700;
}

.pass-cta-row {
  display: grid;
  gap: 10px;
  margin-top: 8px;
}

@media (min-width: 520px) {
  .pass-cta-row {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.pass-cta,
.full-btn {
  width: 100%;
}

.guide-card,
.claim-box,
.payment-card,
.review-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.guide-actions {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.claim-title {
  font-size: 16px;
  font-weight: 700;
}

.payment-top {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.price-display {
  font-family: var(--font-display);
  font-size: 32px;
  font-weight: 800;
  color: var(--ink);
}

.payment-meta {
  font-size: 14px;
  line-height: 1.55;
  color: var(--muted);
}

.reject-reason-box {
  padding: 12px 14px;
  border-radius: 14px;
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 14px;
}

.qris-plate {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 16px;
  border-radius: 18px;
  background: var(--raised);
}

.qris-img {
  width: 220px;
  height: 220px;
  background: #ffffff;
  padding: 10px;
  border-radius: 14px;
}

.qris-caption {
  font-size: 13px;
  font-weight: 700;
  color: var(--pending);
  text-align: center;
}

.proof-form {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.proof-label {
  font-size: 14px;
  font-weight: 700;
}

.field-error {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--danger);
}
</style>
