<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import OpsLayout from '../layouts/OpsLayout.vue';
import AppIcon from '../components/AppIcon.vue';

defineOptions({ layout: OpsLayout });

defineProps<{
  emails: Array<{
    id: number;
    registrationId: number;
    recipientEmail: string;
    kind: string;
    subject: string;
    status: string;
    sentAtLabel: string;
  }>;
}>();
</script>

<template>
  <div class="mailbox-page">
    <div class="eyebrow">Pengujian Lokal (DEMO_LOGIN_ENABLED=true)</div>
    <h1 class="display-title">Kotak Masuk Email Dev</h1>

    <div v-if="emails.length === 0" class="surface-card empty-box">
      Belum ada email yang tercatat di outbox.
    </div>

    <div v-else class="email-list">
      <Link
        v-for="m in emails"
        :key="m.id"
        :href="`/dev/mailbox/${m.id}`"
        class="surface-card email-row"
      >
        <div class="email-row-main">
          <div class="email-subject">{{ m.subject }}</div>
          <div class="email-meta">Kepada: {{ m.recipientEmail }} &middot; {{ m.sentAtLabel }}</div>
        </div>
        <div class="email-row-right">
          <span class="status-pill" :class="m.status === 'sent' ? 'ok' : 'pending'">{{ m.status }}</span>
          <AppIcon name="chevron-right" :size="18" />
        </div>
      </Link>
    </div>
  </div>
</template>

<style scoped>
.mailbox-page {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.eyebrow {
  font-size: 12px;
  font-weight: 700;
  color: var(--accent);
  text-transform: uppercase;
  letter-spacing: 0.05em;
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

.email-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.email-row {
  padding: 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  text-decoration: none;
  color: var(--ink);
}

.email-subject {
  font-size: 15px;
  font-weight: 700;
}

.email-meta {
  margin-top: 2px;
  font-size: 13px;
  color: var(--muted);
}

.email-row-right {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--muted);
}
</style>
