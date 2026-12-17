<script setup lang="ts">
import { computed, reactive, ref } from 'vue';
import { Link, router, useForm, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';

const props = defineProps<{
  settings: {
    email: string;
    emailVerified: boolean;
    city: string | null;
    distances: string[];
    terrain: string;
    prefReduceMotion: boolean;
    prefReduceTransparency: boolean;
    notifEventUpdates: boolean;
    notifReminders: boolean;
    notifRpc: boolean;
    notifResults: boolean;
    notifPromo: boolean;
  };
}>();

const page = usePage<SharedPageProps>();
const logoutConfirmOpen = ref(false);
const passwordModalOpen = ref(false);
const toggleError = ref('');
const savingPrefs = ref(false);

const state = reactive({
  pref_reduce_motion: props.settings.prefReduceMotion,
  pref_reduce_transparency: props.settings.prefReduceTransparency,
  notif_event_updates: props.settings.notifEventUpdates,
  notif_reminders: props.settings.notifReminders,
  notif_rpc: props.settings.notifRpc,
  notif_results: props.settings.notifResults,
  notif_promo: props.settings.notifPromo,
});

const pwForm = useForm({
  current_password: '',
  new_password: '',
});

const terrainLabel = computed(() => {
  if (props.settings.terrain === 'road') return 'Jalan raya';
  if (props.settings.terrain === 'trail') return 'Trail';
  return 'Jalan raya & trail';
});

const preferenceSummary = computed(() => {
  const parts = [
    props.settings.city || 'Semua kota',
    props.settings.distances.length ? props.settings.distances.join(', ') : 'Jarak bebas',
    terrainLabel.value,
  ];
  return parts.join(' \u00b7 ');
});

function toggleField(key: keyof typeof state) {
  const prev = state[key];
  state[key] = !prev;
  toggleError.value = '';
  savingPrefs.value = true;

  router.post(
    '/pengaturan',
    { ...state },
    {
      preserveScroll: true,
      onError: () => {
        state[key] = prev;
        toggleError.value = 'Gagal menyimpan perubahan pengaturan. Nilai dikembalikan.';
      },
      onFinish: () => {
        savingPrefs.value = false;
      },
    },
  );
}

function submitPassword() {
  pwForm.post('/pengaturan/sandi', {
    preserveScroll: true,
    onSuccess: () => {
      pwForm.reset();
      passwordModalOpen.value = false;
    },
  });
}

function confirmLogout() {
  logoutConfirmOpen.value = false;
  router.post('/logout');
}
</script>

<template>
  <div class="settings-page">
    <header class="settings-topbar">
      <Link href="/profil" class="icon-btn" aria-label="Kembali ke profil">
        <AppIcon name="back" :size="20" />
      </Link>
      <h1 class="top-title" data-page-heading tabindex="-1">Pengaturan</h1>
      <span class="top-spacer"></span>
    </header>

    <div v-if="page.props.flash.status" class="ok-banner" role="status">
      <AppIcon name="check" :size="18" />
      <span>{{ page.props.flash.status }}</span>
    </div>

    <div v-if="toggleError || page.props.flash.error" class="error-banner" role="alert">
      <AppIcon name="alert" :size="18" />
      <span>{{ toggleError || page.props.flash.error }}</span>
    </div>

    <section class="settings-group">
      <h2 class="group-title">Akun</h2>
      <div class="surface-card group-card">
        <div class="setting-row is-static">
          <div>
            <div class="row-label">Email terdaftar</div>
            <div class="meta-text">{{ settings.email }}</div>
          </div>
          <span class="status-pill" :class="settings.emailVerified ? 'ok' : 'pending'">
            {{ settings.emailVerified ? 'Terverifikasi' : 'Belum terverifikasi' }}
          </span>
        </div>

        <button type="button" class="setting-row" @click="passwordModalOpen = true">
          <div>
            <div class="row-label">Ubah kata sandi</div>
            <div class="meta-text">Perlu konfirmasi kata sandi saat ini</div>
          </div>
          <AppIcon name="chevron-right" :size="18" />
        </button>
      </div>
    </section>

    <section class="settings-group">
      <h2 class="group-title">Preferensi lari</h2>
      <div class="surface-card group-card">
        <Link href="/preferensi" class="setting-row">
          <div>
            <div class="row-label">Kota, jarak, dan jenis rute</div>
            <div class="meta-text">{{ preferenceSummary }}</div>
          </div>
          <AppIcon name="chevron-right" :size="18" />
        </Link>
      </div>
    </section>

    <section class="settings-group">
      <h2 class="group-title">Pemberitahuan</h2>
      <div class="surface-card group-card">
        <button
          type="button"
          role="switch"
          :aria-checked="state.notif_event_updates"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('notif_event_updates')"
        >
          <div>
            <div class="row-label">Kabar penting event</div>
            <div class="meta-text">Perubahan jadwal start, titik rute, atau status lomba</div>
          </div>
          <span class="switch-pill" :class="{ on: state.notif_event_updates }">
            <span class="switch-thumb"></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          :aria-checked="state.notif_reminders"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('notif_reminders')"
        >
          <div>
            <div class="row-label">Pengingat pembukaan tiket</div>
            <div class="meta-text">Kabar saat kategori event simpanan dibuka</div>
          </div>
          <span class="switch-pill" :class="{ on: state.notif_reminders }">
            <span class="switch-thumb"></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          :aria-checked="state.notif_rpc"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('notif_rpc')"
        >
          <div>
            <div class="row-label">Jadwal pengambilan race pack</div>
            <div class="meta-text">Lokasi meja RPC dan status verifikasi tiket</div>
          </div>
          <span class="switch-pill" :class="{ on: state.notif_rpc }">
            <span class="switch-thumb"></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          :aria-checked="state.notif_results"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('notif_results')"
        >
          <div>
            <div class="row-label">Hasil lomba resmi</div>
            <div class="meta-text">Notifikasi saat catatan waktu dan medali terbit</div>
          </div>
          <span class="switch-pill" :class="{ on: state.notif_results }">
            <span class="switch-thumb"></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          :aria-checked="state.notif_promo"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('notif_promo')"
        >
          <div>
            <div class="row-label">Promosi penyelenggara</div>
            <div class="meta-text">Penawaran event baru (opsional)</div>
          </div>
          <span class="switch-pill" :class="{ on: state.notif_promo }">
            <span class="switch-thumb"></span>
          </span>
        </button>
      </div>
    </section>

    <section class="settings-group">
      <h2 class="group-title">Tampilan</h2>
      <div class="surface-card group-card">
        <button
          type="button"
          role="switch"
          :aria-checked="state.pref_reduce_motion"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('pref_reduce_motion')"
        >
          <div>
            <div class="row-label">Kurangi gerakan</div>
            <div class="meta-text">Nonaktifkan transisi kartu dan animasi GSAP</div>
          </div>
          <span class="switch-pill" :class="{ on: state.pref_reduce_motion }">
            <span class="switch-thumb"></span>
          </span>
        </button>

        <button
          type="button"
          role="switch"
          :aria-checked="state.pref_reduce_transparency"
          class="setting-row"
          :disabled="savingPrefs"
          @click="toggleField('pref_reduce_transparency')"
        >
          <div>
            <div class="row-label">Kurangi transparansi</div>
            <div class="meta-text">Gunakan permukaan padat pada dock dan panel kontrol</div>
          </div>
          <span class="switch-pill" :class="{ on: state.pref_reduce_transparency }">
            <span class="switch-thumb"></span>
          </span>
        </button>
      </div>
    </section>

    <section class="settings-group">
      <h2 class="group-title">Bantuan dan info aplikasi</h2>
      <div class="surface-card group-card">
        <Link href="/intro" class="setting-row">
          <div class="row-label">Putar ulang pengenalan</div>
          <AppIcon name="chevron-right" :size="18" />
        </Link>
        <Link href="/dev/mailbox" class="setting-row">
          <div>
            <div class="row-label">Kotak email uji (Dev Mailbox)</div>
            <div class="meta-text">Simulasi pengiriman email tiket lokal</div>
          </div>
          <AppIcon name="chevron-right" :size="18" />
        </Link>
        <div class="setting-row is-static">
          <div class="row-label">Versi aplikasi</div>
          <span class="meta-text tabular-nums">melaju.run 1.0.0-proto</span>
        </div>
      </div>
    </section>

    <section class="settings-group">
      <h2 class="group-title">Sesi dan keamanan</h2>
      <div class="surface-card group-card">
        <button type="button" class="setting-row" @click="logoutConfirmOpen = true">
          <div class="row-label">Keluar dari akun</div>
          <AppIcon name="chevron-right" :size="18" />
        </button>
        <Link href="/pengaturan/hapus-akun" class="setting-row is-danger">
          <div>
            <div class="row-label danger-text">Hapus akun</div>
            <div class="meta-text">Melepaskan akun dan memeriksa dampak tiket aktif</div>
          </div>
          <AppIcon name="chevron-right" :size="18" />
        </Link>
      </div>
    </section>

    <ShellModal
      :open="passwordModalOpen"
      title="Ubah kata sandi"
      @close="passwordModalOpen = false"
    >
      <form class="modal-form" @submit.prevent="submitPassword">
        <div class="field-group">
          <label for="cur-pw" class="field-label">Kata sandi saat ini</label>
          <input
            id="cur-pw"
            v-model="pwForm.current_password"
            type="password"
            class="field-input"
            autocomplete="current-password"
            required
          />
          <span v-if="pwForm.errors.current_password" class="field-error">
            {{ pwForm.errors.current_password }}
          </span>
        </div>
        <div class="field-group">
          <label for="new-pw" class="field-label">Kata sandi baru (minimal 8 karakter)</label>
          <input
            id="new-pw"
            v-model="pwForm.new_password"
            type="password"
            class="field-input"
            autocomplete="new-password"
            required
          />
          <span v-if="pwForm.errors.new_password" class="field-error">
            {{ pwForm.errors.new_password }}
          </span>
        </div>
        <button type="submit" class="btn-primary submit-btn" :disabled="pwForm.processing">
          {{ pwForm.processing ? 'Memperbarui...' : 'Simpan kata sandi baru' }}
        </button>
      </form>
    </ShellModal>

    <ShellModal
      :open="logoutConfirmOpen"
      title="Keluar dari melaju.run?"
      @close="logoutConfirmOpen = false"
    >
      <div class="modal-form">
        <p class="meta-text">
          Sesi aktif akan ditutup dan aplikasi kembali ke mode tamu. Tiketmu tetap aman tersimpan di
          server.
        </p>
        <button type="button" class="btn-primary submit-btn" @click="confirmLogout">
          Ya, keluar sekarang
        </button>
        <button type="button" class="btn-ghost" @click="logoutConfirmOpen = false">Batal</button>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.settings-page {
  max-width: 720px;
  margin: 0 auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.settings-topbar {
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

.ok-banner,
.error-banner {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 12px 14px;
  border-radius: 14px;
  font-size: 14px;
  font-weight: 600;
}

.ok-banner {
  background: var(--success-bg);
  color: var(--success);
  border: 1px solid rgba(112, 230, 172, 0.35);
}

.error-banner {
  background: var(--danger-bg);
  color: var(--danger);
  border: 1px solid rgba(255, 135, 147, 0.35);
}

.settings-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.group-title {
  margin: 0;
  font-size: 13px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
}

.group-card {
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.setting-row {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 58px;
  padding: 12px 16px;
  background: transparent;
  border: none;
  border-bottom: 1px solid var(--border);
  text-align: left;
  text-decoration: none;
  cursor: pointer;
}

.setting-row:last-child {
  border-bottom: none;
}

.setting-row.is-static {
  cursor: default;
}

.setting-row:not(.is-static):hover {
  background: rgba(250, 250, 252, 0.04);
}

.row-label {
  font-size: 15px;
  font-weight: 600;
  color: var(--ink);
}

.danger-text {
  color: var(--danger);
}

.meta-text {
  margin: 2px 0 0;
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.switch-pill {
  flex-shrink: 0;
  width: 48px;
  height: 28px;
  border-radius: var(--radius-pill);
  background: var(--raised);
  border: 1px solid var(--border-strong);
  padding: 3px;
  display: flex;
  align-items: center;
  transition: background-color 140ms ease;
}

.switch-pill.on {
  background: var(--accent);
  border-color: var(--accent);
}

.switch-thumb {
  width: 20px;
  height: 20px;
  border-radius: 50%;
  background: var(--ink);
  transform: translateX(0);
  transition: transform 140ms var(--ease-enter);
}

.switch-pill.on .switch-thumb {
  background: var(--on-accent);
  transform: translateX(20px);
}

.modal-form {
  display: flex;
  flex-direction: column;
  gap: 14px;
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

.field-error {
  font-size: 13px;
  color: var(--danger);
}

.submit-btn {
  width: 100%;
}
</style>
