<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import OpsLayout from '../layouts/OpsLayout.vue';
import AppIcon from '../components/AppIcon.vue';

defineOptions({ layout: OpsLayout });

defineProps<{
  email: {
    id: number;
    registrationId: number;
    recipientEmail: string;
    kind: string;
    subject: string;
    status: string;
    sentAtLabel: string;
    bodyHtml: string;
    bodyText: string;
    extractedGuestPath: string | null;
    extractedClaimPath: string | null;
  };
}>();
</script>

<template>
  <div class="mailbox-detail-page">
    <div>
      <Link href="/dev/mailbox" class="btn-secondary back-btn">
        <AppIcon name="back" :size="17" />
        <span>Semua email</span>
      </Link>
    </div>

    <section class="surface-card meta-card">
      <div class="meta-top">
        <h1 class="email-title">{{ email.subject }}</h1>
        <span class="status-pill" :class="email.status === 'sent' ? 'ok' : 'pending'">{{ email.status }}</span>
      </div>
      <div class="meta-sub">
        Kepada: <strong>{{ email.recipientEmail }}</strong> &middot; {{ email.sentAtLabel }}
      </div>

      <div class="quick-links">
        <Link v-if="email.extractedGuestPath" :href="email.extractedGuestPath" class="btn-primary">
          <AppIcon name="ticket" :size="17" />
          <span>Buka halaman tiket tamu</span>
        </Link>
        <Link v-if="email.extractedClaimPath" :href="email.extractedClaimPath" class="btn-secondary">
          <AppIcon name="link" :size="17" />
          <span>Hubungkan tiket ini dengan akun kamu</span>
        </Link>
      </div>
    </section>

    <section class="surface-card preview-frame-card">
      <div class="preview-label">Pratinjau isi email (termasuk QR statis dan tautan opsional di bawah)</div>
      <iframe
        sandbox=""
        title="Pratinjau email konfirmasi"
        :srcdoc="email.bodyHtml"
        class="email-iframe"
      ></iframe>
    </section>
  </div>
</template>

<style scoped>
.mailbox-detail-page {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.back-btn {
  display: inline-flex;
}

.meta-card,
.preview-frame-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.meta-top {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}

.email-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  color: var(--ink);
}

.meta-sub {
  font-size: 13px;
  color: var(--muted);
}

.quick-links {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.preview-label {
  font-size: 12px;
  font-weight: 700;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.email-iframe {
  width: 100%;
  height: 760px;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: #ffffff;
}
</style>
