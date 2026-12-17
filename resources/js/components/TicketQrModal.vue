<script setup lang="ts">
import ShellModal from './ShellModal.vue';
import TicketQrCode from './TicketQrCode.vue';
import AppIcon from './AppIcon.vue';

withDefaults(
  defineProps<{
    open: boolean;
    eventName: string;
    participantName: string;
    categoryCode: string;
    bibNumber: string | null;
    rpcToken: string | null;
    centerLogoUrl?: string | null;
    canRefresh?: boolean;
    refreshing?: boolean;
  }>(),
  {
    centerLogoUrl: '/images/melaju-icon.png',
    canRefresh: false,
    refreshing: false,
  },
);

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'refresh'): void;
}>();
</script>

<template>
  <ShellModal :open="open" title="QR pengambilan race pack" variant="sheet" @close="emit('close')">
    <div class="qr-sheet-stack">
      <TicketQrCode
        :payload="open ? rpcToken : null"
        :size="248"
        :logo-url="centerLogoUrl"
        :alt="`QR pengambilan race pack BIB ${bibNumber || ''}`"
      />

      <div class="qr-caption-title">QR pengambilan race pack</div>

      <div class="qr-bib-row">
        <div>
          <div class="qr-field-label">Nomor BIB</div>
          <div class="qr-bib-value tabular-nums">{{ bibNumber || 'Belum dibagikan' }}</div>
        </div>
        <div class="qr-right-meta">
          <div class="qr-field-label">{{ categoryCode }}</div>
          <div class="qr-participant">{{ participantName }}</div>
        </div>
      </div>

      <div v-if="rpcToken" class="qr-token-text tabular-nums">{{ rpcToken }}</div>
      <div class="qr-event-sub">{{ eventName }}</div>

      <button
        v-if="canRefresh"
        type="button"
        class="btn-secondary qr-refresh-btn"
        :disabled="refreshing"
        @click="emit('refresh')"
      >
        <AppIcon name="refresh" :size="16" />
        <span>{{ refreshing ? 'Memperbarui...' : 'Perbarui token QR' }}</span>
      </button>
    </div>
  </ShellModal>
</template>

<style scoped>
.qr-sheet-stack {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  text-align: center;
}

.qr-caption-title {
  font-size: 15px;
  font-weight: 700;
  color: var(--ink);
}

.qr-bib-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 14px 16px;
  text-align: left;
}

.qr-field-label {
  font-size: 11px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--muted);
}

.qr-bib-value {
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 800;
  line-height: 1.05;
  color: var(--ink);
  margin-top: 2px;
}

.qr-right-meta {
  text-align: right;
}

.qr-participant {
  font-size: 14px;
  font-weight: 700;
  color: var(--ink);
}

.qr-token-text {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  color: var(--muted);
  word-break: break-all;
}

.qr-event-sub {
  font-size: 13px;
  font-weight: 600;
  color: var(--muted);
}

.qr-refresh-btn {
  width: 100%;
}
</style>
