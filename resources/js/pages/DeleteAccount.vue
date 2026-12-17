<script setup lang="ts">
import { Link, useForm, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import AppIcon from '../components/AppIcon.vue';

const page = usePage<SharedPageProps>();

defineProps<{
  activeTicketCount: number;
  email: string;
}>();

const form = useForm({
  current_password: '',
  confirm_delete: false,
});

function submitDelete() {
  form.post('/pengaturan/hapus-akun', {
    preserveScroll: true,
    onError: () => {
      form.reset('current_password');
    },
  });
}
</script>

<template>
  <div class="delete-page">
    <header class="compact-top">
      <Link href="/pengaturan" class="icon-btn" aria-label="Kembali ke pengaturan">
        <AppIcon name="back" :size="20" />
      </Link>
      <h1 class="top-title" data-page-heading tabindex="-1">Hapus akun</h1>
      <span class="top-spacer"></span>
    </header>

    <section class="surface-card impact-card">
      <div class="impact-head">
        <span class="status-pill danger">Tindakan permanen</span>
        <span class="meta-text">{{ email }}</span>
      </div>

      <h2 class="impact-title">Pahami dampaknya sebelum melanjutkan</h2>
      <ul class="impact-list">
        <li>Akun, profil tampilan, event tersimpan, dan pengingatmu akan dihapus dari sistem.</li>
        <li v-if="activeTicketCount > 0">
          Kamu masih memiliki <strong class="tabular-nums">{{ activeTicketCount }}</strong> tiket
          atau pesanan aktif. Data peserta dan BIB lomba tetap dipertahankan secara anonim untuk
          keperluan pengambilan race pack di meja panitia.
        </li>
        <li v-else>
          Saat ini tidak ada tiket aktif yang terikat pada akunmu.
        </li>
        <li>Proses penghapusan tidak dapat dibatalkan setelah terkonfirmasi.</li>
      </ul>
    </section>

    <div v-if="page.props.flash.error" class="error-banner" role="alert">
      <AppIcon name="alert" :size="18" />
      <span>{{ page.props.flash.error }}</span>
    </div>

    <form class="delete-form surface-card" @submit.prevent="submitDelete">
      <div class="field-group">
        <label for="del-password" class="field-label">Konfirmasi kata sandi saat ini</label>
        <input
          id="del-password"
          v-model="form.current_password"
          type="password"
          class="field-input"
          autocomplete="current-password"
          required
        />
        <span v-if="form.errors.current_password" class="field-error">
          {{ form.errors.current_password }}
        </span>
      </div>

      <label class="check-row">
        <input v-model="form.confirm_delete" type="checkbox" class="check-box" />
        <span>Saya mengerti dampaknya dan tetap ingin menghapus akun ini secara permanen.</span>
      </label>
      <span v-if="form.errors.confirm_delete" class="field-error">
        {{ form.errors.confirm_delete }}
      </span>

      <button
        type="submit"
        class="btn-danger submit-btn"
        :disabled="!form.confirm_delete || !form.current_password || form.processing"
      >
        {{ form.processing ? 'Memproses penghapusan...' : 'Hapus akun saya' }}
      </button>
    </form>
  </div>
</template>

<style scoped>
.delete-page {
  max-width: 600px;
  margin: 0 auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.compact-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.top-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
}

.top-spacer {
  width: 48px;
}

.impact-card,
.delete-form {
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.impact-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.impact-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 700;
}

.impact-list {
  margin: 0;
  padding-left: 20px;
  color: var(--muted);
  font-size: 14px;
  line-height: 22px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.meta-text {
  font-size: 13px;
  color: var(--muted);
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: 14px;
  font-weight: 600;
}

.check-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  font-size: 14px;
  line-height: 20px;
  color: var(--ink);
  cursor: pointer;
}

.check-box {
  width: 20px;
  height: 20px;
  margin-top: 2px;
  flex-shrink: 0;
  accent-color: var(--accent);
}

.field-error {
  font-size: 13px;
  color: var(--danger);
}

.error-banner {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-radius: 14px;
  font-size: 14px;
  font-weight: 600;
  background: var(--danger-bg);
  color: var(--danger);
  border: 1px solid rgba(255, 135, 147, 0.35);
}

.btn-danger {
  width: 100%;
  min-height: 54px;
  border-radius: var(--radius-pill);
  border: 1px solid rgba(255, 135, 147, 0.5);
  background: var(--danger-bg);
  color: var(--danger);
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 800;
  cursor: pointer;
}

.btn-danger:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
</style>
