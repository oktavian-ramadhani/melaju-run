<script setup lang="ts">
import { reactive } from 'vue';
import { router } from '@inertiajs/vue3';
import OpsLayout from '../layouts/OpsLayout.vue';
import AppIcon from '../components/AppIcon.vue';

defineOptions({ layout: OpsLayout });

interface OrderItem {
  id: number;
  eventId: number;
  categoryCode: string;
  categoryName: string;
  priceLabel: string;
  participantDisplayName: string;
  ticketEmail: string | null;
  bibNumber: string | null;
  status: string;
  paymentStatus: string;
  paymentReference: string | null;
  paymentProofUrl: string | null;
  paymentProofUploadedAtLabel: string | null;
  paymentRejectionReason: string | null;
  createdAtLabel: string;
}

const props = defineProps<{
  event: { id: number; name: string; slug: string; city: string };
  orders: OrderItem[];
}>();

const rejectReasons = reactive<Record<number, string>>({});

function approveOrder(orderId: number) {
  router.post(`/client/events/${props.event.id}/orders/${orderId}/approve`);
}

function rejectOrder(orderId: number) {
  router.post(`/client/events/${props.event.id}/orders/${orderId}/reject`, {
    reason: rejectReasons[orderId] || undefined,
  });
}

function badgeTone(status: string): string {
  if (status === 'paid') return 'ok';
  if (status === 'rejected' || status === 'expired') return 'danger';
  return 'pending';
}
</script>

<template>
  <div class="orders-page">
    <div class="orders-head">
      <div>
        <div class="eyebrow">Verifikasi Pembayaran QRIS</div>
        <h1 class="display-title">{{ event.name }} &middot; {{ event.city }}</h1>
      </div>
    </div>

    <div v-if="orders.length === 0" class="surface-card empty-box">
      Belum ada pesanan kategori berbayar QRIS untuk acara ini.
    </div>

    <div v-else class="orders-grid">
      <article v-for="o in orders" :key="o.id" class="surface-card order-card">
        <div class="order-top">
          <div>
            <div class="order-name">{{ o.participantDisplayName }}</div>
            <div class="order-email">{{ o.ticketEmail || '-' }}</div>
          </div>
          <span class="status-pill" :class="badgeTone(o.paymentStatus)">
            {{ o.paymentStatus }}
          </span>
        </div>

        <div class="order-facts tabular-nums">
          <span><strong>Kategori:</strong> {{ o.categoryName }} ({{ o.priceLabel }})</span>
          <span><strong>Ref:</strong> {{ o.paymentReference || '-' }}</span>
          <span v-if="o.bibNumber"><strong>BIB:</strong> {{ o.bibNumber }}</span>
          <span><strong>Dibuat:</strong> {{ o.createdAtLabel }}</span>
        </div>

        <div v-if="o.paymentProofUrl" class="proof-row">
          <a
            :href="o.paymentProofUrl"
            target="_blank"
            rel="noopener noreferrer"
            class="btn-secondary proof-link"
          >
            <AppIcon name="external" :size="16" />
            <span>Lihat bukti bayar ({{ o.paymentProofUploadedAtLabel }})</span>
          </a>
        </div>

        <div v-if="o.paymentRejectionReason" class="reject-note">
          Alasan tolak: {{ o.paymentRejectionReason }}
        </div>

        <div
          v-if="o.paymentStatus === 'proof_in_review' || o.paymentStatus === 'pending_payment'"
          class="decision-panel"
        >
          <button
            type="button"
            class="btn-primary approve-btn"
            @click="approveOrder(o.id)"
          >
            <AppIcon name="check" :size="17" />
            <span>Setujui &amp; terbitkan BIB</span>
          </button>

          <form class="reject-form" @submit.prevent="rejectOrder(o.id)">
            <input
              v-model="rejectReasons[o.id]"
              type="text"
              placeholder="Alasan penolakan (opsional)"
              class="reject-input"
            />
            <button type="submit" class="btn-secondary reject-btn">Tolak</button>
          </form>
        </div>
      </article>
    </div>
  </div>
</template>

<style scoped>
.orders-page {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.eyebrow {
  font-size: 12px;
  font-weight: 700;
  color: var(--accent);
  text-transform: uppercase;
  letter-spacing: 0.05em;
  margin-bottom: 4px;
}

.display-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 26px;
  font-weight: 800;
}

.empty-box {
  padding: 24px;
  color: var(--muted);
}

.orders-grid {
  display: grid;
  gap: 14px;
}

.order-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.order-top {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}

.order-name {
  font-size: 16px;
  font-weight: 700;
  color: var(--ink);
}

.order-email {
  font-size: 13px;
  color: var(--muted);
}

.order-facts {
  display: flex;
  flex-wrap: wrap;
  gap: 8px 18px;
  font-size: 13px;
  color: var(--muted);
}

.proof-link {
  display: inline-flex;
}

.reject-note {
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 13px;
}

.decision-panel {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
  align-items: center;
  padding-top: 10px;
  border-top: 1px solid var(--border);
}

.reject-form {
  display: flex;
  flex: 1;
  min-width: 240px;
  gap: 8px;
}

.reject-input {
  flex: 1;
  min-height: 44px;
  padding: 8px 12px;
  border-radius: 12px;
  border: 1px solid var(--border-strong);
  background: var(--raised);
  color: var(--ink);
  font-size: 16px;
}
</style>
