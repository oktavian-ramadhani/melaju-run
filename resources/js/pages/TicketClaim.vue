<script setup lang="ts">
import { ref } from 'vue';
import { Link, router, useForm } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  claimState:
    | 'missing'
    | 'invalid'
    | 'used'
    | 'expired'
    | 'already_claimed_self'
    | 'already_claimed_other'
    | 'wrong_account'
    | 'event_duplicate_user'
    | 'needs_auth'
    | 'ready_to_confirm';
  preview: {
    eventName: string;
    eventSlug: string;
    categoryName: string;
    bibNumber: string | null;
    participantDisplayName: string;
    maskedTargetEmail: string;
  } | null;
  currentUserEmail: string | null;
  guestTicketPath: string | null;
}>();

const authMode = ref<'register' | 'login'>('register');
const submitting = ref(false);

const registerForm = useForm({
  name: props.preview?.participantDisplayName || '',
  email: '',
  password: '',
});

const loginForm = useForm({
  email: '',
  password: '',
  remember: true,
});

function submitRegister() {
  registerForm.post('/register');
}

function submitLogin() {
  loginForm.post('/login');
}

function confirmClaim() {
  submitting.value = true;
  router.post(
    '/tickets/claim/confirm',
    {},
    {
      onFinish: () => {
        submitting.value = false;
      },
    },
  );
}

function switchAccount() {
  submitting.value = true;
  router.post(
    '/tickets/claim/switch-account',
    {},
    {
      onFinish: () => {
        submitting.value = false;
      },
    },
  );
}

function resendClaim() {
  submitting.value = true;
  router.post(
    '/tickets/claim/resend',
    {},
    {
      onFinish: () => {
        submitting.value = false;
      },
    },
  );
}
</script>

<template>
  <div class="claim-page">
    <div class="eyebrow">Hubungkan tiket</div>
    <h1 class="display-title" data-page-heading tabindex="-1">Klaim ke akun kamu</h1>

    <section v-if="preview" class="surface-card preview-card">
      <div class="preview-event">{{ preview.eventName }} &middot; {{ preview.categoryName }}</div>
      <div class="preview-row">
        <span class="preview-bib tabular-nums">BIB {{ preview.bibNumber || '-' }}</span>
        <span class="preview-owner">{{ preview.participantDisplayName }}</span>
      </div>
      <div class="preview-email">Email terdaftar: {{ preview.maskedTargetEmail }}</div>
    </section>

    <section v-if="claimState === 'ready_to_confirm'" class="surface-card action-card">
      <div class="state-title">Siap dihubungkan</div>
      <p class="state-copy">
        Kamu masuk sebagai <strong>{{ currentUserEmail }}</strong>. Tekan tombol di bawah untuk memindahkan tiket ini ke tab Tiket akunmu.
      </p>
      <button type="button" class="btn-primary full-btn" :disabled="submitting" @click="confirmClaim">
        <AppIcon name="link" :size="18" />
        <span>{{ submitting ? 'Menghubungkan...' : 'Hubungkan ke akun saya' }}</span>
      </button>
    </section>

    <section v-else-if="claimState === 'needs_auth'" class="surface-card action-card">
      <div class="mode-switch" role="tablist">
        <button
          type="button"
          class="mode-btn"
          :class="{ 'is-active': authMode === 'register' }"
          @click="authMode = 'register'"
        >
          Buat akun
        </button>
        <button
          type="button"
          class="mode-btn"
          :class="{ 'is-active': authMode === 'login' }"
          @click="authMode = 'login'"
        >
          Masuk akun
        </button>
      </div>

      <form v-if="authMode === 'register'" class="auth-form" @submit.prevent="submitRegister">
        <p class="state-copy">Gunakan email yang sama dengan tiket ({{ preview?.maskedTargetEmail }}).</p>
        <div class="field-group">
          <label for="claim-reg-name" class="field-label">Nama akun</label>
          <input id="claim-reg-name" v-model="registerForm.name" type="text" required class="field-input" />
          <p v-if="registerForm.errors.name" class="field-error">{{ registerForm.errors.name }}</p>
        </div>
        <div class="field-group">
          <label for="claim-reg-email" class="field-label">Email</label>
          <input id="claim-reg-email" v-model="registerForm.email" type="email" required class="field-input" />
          <p v-if="registerForm.errors.email" class="field-error">{{ registerForm.errors.email }}</p>
        </div>
        <div class="field-group">
          <label for="claim-reg-password" class="field-label">Kata sandi (minimal 8 karakter)</label>
          <input id="claim-reg-password" v-model="registerForm.password" type="password" required minlength="8" class="field-input" />
          <p v-if="registerForm.errors.password" class="field-error">{{ registerForm.errors.password }}</p>
        </div>
        <button type="submit" class="btn-primary full-btn" :disabled="registerForm.processing">
          {{ registerForm.processing ? 'Membuat akun...' : 'Buat akun & lanjut klaim' }}
        </button>
      </form>

      <form v-else class="auth-form" @submit.prevent="submitLogin">
        <p class="state-copy">Masuk memakai akun dengan email {{ preview?.maskedTargetEmail }}.</p>
        <div class="field-group">
          <label for="claim-login-email" class="field-label">Email</label>
          <input id="claim-login-email" v-model="loginForm.email" type="email" required class="field-input" />
          <p v-if="loginForm.errors.email" class="field-error">{{ loginForm.errors.email }}</p>
        </div>
        <div class="field-group">
          <label for="claim-login-password" class="field-label">Kata sandi</label>
          <input id="claim-login-password" v-model="loginForm.password" type="password" required class="field-input" />
          <p v-if="loginForm.errors.password" class="field-error">{{ loginForm.errors.password }}</p>
        </div>
        <button type="submit" class="btn-primary full-btn" :disabled="loginForm.processing">
          {{ loginForm.processing ? 'Memeriksa...' : 'Masuk & lanjut klaim' }}
        </button>
      </form>
    </section>

    <section v-else-if="claimState === 'wrong_account'" class="surface-card action-card">
      <span class="status-pill pending">Email akun berbeda</span>
      <div class="state-title">Ganti akun untuk klaim tiket</div>
      <p class="state-copy">
        Kamu sedang masuk sebagai <strong>{{ currentUserEmail }}</strong>, sedangkan tiket ini terdaftar untuk {{ preview?.maskedTargetEmail }}.
      </p>
      <button type="button" class="btn-secondary full-btn" :disabled="submitting" @click="switchAccount">
        {{ submitting ? 'Mengalihkan...' : 'Ganti akun' }}
      </button>
    </section>

    <section v-else-if="claimState === 'already_claimed_self'" class="surface-card action-card">
      <span class="status-pill ok">Sudah terhubung</span>
      <div class="state-title">Tiket sudah ada di akun kamu</div>
      <Link href="/me/tickets" class="btn-primary full-btn">Buka Tiket</Link>
    </section>

    <section v-else-if="claimState === 'already_claimed_other'" class="surface-card action-card">
      <span class="status-pill danger">Sudah diklaim</span>
      <div class="state-title">Tiket ini sudah terhubung dengan akun lain</div>
      <p class="state-copy">Tautan sekali pakai tidak dapat dipakai ulang ke akun kedua.</p>
      <Link href="/jelajah" class="btn-secondary full-btn">Kembali ke Jelajah</Link>
    </section>

    <section v-else-if="claimState === 'event_duplicate_user'" class="surface-card action-card">
      <span class="status-pill pending">Sudah memiliki tiket</span>
      <div class="state-title">Akun ini sudah memiliki tiket pada event yang sama</div>
      <p class="state-copy">Satu akun peserta hanya dapat menyimpan satu tiket per acara. Gunakan tombol ganti akun untuk menyimpan ke akun berbeda.</p>
      <button type="button" class="btn-secondary full-btn" :disabled="submitting" @click="switchAccount">
        Ganti akun
      </button>
    </section>

    <section v-else-if="claimState === 'expired' || claimState === 'used'" class="surface-card action-card">
      <span class="status-pill pending">Tautan tidak lagi aktif</span>
      <div class="state-title">Tautan klaim sudah kedaluwarsa atau diganti</div>
      <p class="state-copy">QR pengambilan race pack kamu tetap berlaku. Kamu bisa meminta tautan klaim baru ke email tiket.</p>
      <button type="button" class="btn-primary full-btn" :disabled="submitting" @click="resendClaim">
        Kirim ulang tautan klaim
      </button>
      <Link v-if="guestTicketPath" :href="guestTicketPath" class="btn-secondary full-btn">
        Buka halaman tiket tamu
      </Link>
    </section>

    <section v-else class="surface-card action-card">
      <span class="status-pill danger">Tautan tidak ditemukan</span>
      <div class="state-title">Sesi klaim tidak tersedia</div>
      <p class="state-copy">Buka tautan dari bagian paling bawah email konfirmasi tiket kamu atau cek halaman tiket tamu.</p>
      <Link href="/jelajah" class="btn-primary full-btn">Kembali ke Jelajah</Link>
    </section>
  </div>
</template>

<style scoped>
.claim-page {
  max-width: 560px;
  margin: 0 auto;
  padding: 20px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.eyebrow {
  font-size: 12px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--accent);
}

.display-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 800;
}

.preview-card,
.action-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.preview-event {
  font-size: 13px;
  font-weight: 700;
  color: var(--accent);
}

.preview-row {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 8px;
}

.preview-bib {
  font-family: var(--font-display);
  font-size: 28px;
  font-weight: 800;
  color: var(--ink);
}

.preview-owner {
  font-size: 15px;
  font-weight: 700;
  color: var(--ink);
}

.preview-email {
  font-size: 13px;
  color: var(--muted);
}

.state-title {
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 700;
  color: var(--ink);
}

.state-copy {
  margin: 0;
  font-size: 14px;
  line-height: 1.5;
  color: var(--muted);
}

.mode-switch {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 6px;
  padding: 4px;
  border-radius: 14px;
  background: var(--raised);
  border: 1px solid var(--border);
}

.mode-btn {
  min-height: 44px;
  border: none;
  border-radius: 10px;
  background: transparent;
  color: var(--muted);
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}

.mode-btn.is-active {
  background: var(--accent);
  color: var(--on-accent);
}

.auth-form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: 14px;
  font-weight: 600;
  color: var(--ink);
}

.field-error {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--danger);
}

.full-btn {
  width: 100%;
}
</style>
