<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { Head, Link, useForm } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import AuthScreenShell from '../components/auth/AuthScreenShell.vue';
import {
  normalizeAuthServerError,
  prepareAuthSwitch,
  togglePasswordWithCaret,
  useAuthDraftEmail,
  validateEmailClient,
} from '../composables/useAuthFlow';
import '../../css/auth.css';

const props = defineProps<{
  next: string;
  contextKind?: 'default' | 'event' | 'tickets';
  contextEventName?: string | null;
  googleLoginUrl?: string | null;
}>();

const { draftEmail } = useAuthDraftEmail();

const showPassword = ref(false);
const acceptedTerms = ref(false);
const submittedOnce = ref(false);
const nameTouched = ref(false);
const emailTouched = ref(false);
const passwordTouched = ref(false);

const clientNameError = ref('');
const clientEmailError = ref('');
const clientPasswordError = ref('');
const termsError = ref('');
const networkError = ref('');
const legalModalDoc = ref<'terms' | 'privacy' | null>(null);

const nameInputRef = ref<HTMLInputElement | null>(null);
const emailInputRef = ref<HTMLInputElement | null>(null);
const passwordInputRef = ref<HTMLInputElement | null>(null);
const termsInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
  name: '',
  email: draftEmail.value,
  password: '',
  promo_opt_in: false,
  next: props.next || '',
});

function validateName(val: string): string {
  const clean = val.trim();
  if (!clean) return 'Masukkan nama panggilanmu.';
  if (clean.length < 2) return 'Nama panggilan minimal 2 karakter.';
  return '';
}

function validatePassword(val: string): string {
  if (!val) return 'Buat kata sandi minimal 8 karakter.';
  if (val.length < 8) return 'Kata sandi minimal 8 karakter.';
  return '';
}

watch(
  () => form.name,
  (val) => {
    if (nameTouched.value || submittedOnce.value || clientNameError.value) {
      clientNameError.value = validateName(val);
    }
    if (form.errors.name) form.clearErrors('name');
    if (networkError.value) networkError.value = '';
  },
);

watch(
  () => form.email,
  (val) => {
    draftEmail.value = val;
    if (emailTouched.value || submittedOnce.value || clientEmailError.value) {
      clientEmailError.value = validateEmailClient(val);
    }
    if (form.errors.email) form.clearErrors('email');
    if (networkError.value) networkError.value = '';
  },
);

watch(
  () => form.password,
  (val) => {
    if (passwordTouched.value || submittedOnce.value || clientPasswordError.value) {
      clientPasswordError.value = validatePassword(val);
    }
    if (form.errors.password) form.clearErrors('password');
    if (networkError.value) networkError.value = '';
  },
);

watch(acceptedTerms, (val) => {
  if (val) termsError.value = '';
});

const safeBackHref = computed(() => props.next || '/home');

const registerSelfHref = computed(() =>
  props.next ? `/daftar?next=${encodeURIComponent(props.next)}` : '/daftar',
);

const loginHref = computed(() =>
  props.next ? `/masuk?next=${encodeURIComponent(props.next)}` : '/masuk',
);

const passwordMeetsLength = computed(() => form.password.length >= 8);

const contextSubtitle = computed(() => {
  if (props.contextKind === 'event' && props.contextEventName) {
    return `Buat akun untuk melanjutkan pendaftaran ${props.contextEventName}.`;
  }
  return 'Simpan event favorit dan akses tiketmu di satu tempat.';
});

const effectiveNameError = computed(
  () => clientNameError.value || normalizeAuthServerError(form.errors.name, 'register'),
);
const effectiveEmailError = computed(
  () => clientEmailError.value || normalizeAuthServerError(form.errors.email, 'register'),
);
const effectivePasswordError = computed(
  () => clientPasswordError.value || normalizeAuthServerError(form.errors.password, 'register'),
);

function handleNameBlur() {
  nameTouched.value = true;
  if (form.name.trim().length > 0 || submittedOnce.value) {
    clientNameError.value = validateName(form.name);
  }
}

function handleEmailBlur() {
  emailTouched.value = true;
  if (form.email.trim().length > 0 || submittedOnce.value) {
    clientEmailError.value = validateEmailClient(form.email);
  }
}

function handlePasswordBlur() {
  passwordTouched.value = true;
  if (form.password.length > 0 || submittedOnce.value) {
    clientPasswordError.value = validatePassword(form.password);
  }
}

function handleNameEnter(ev: KeyboardEvent) {
  if (!form.email.trim()) {
    ev.preventDefault();
    emailInputRef.value?.focus();
  }
}

function handleEmailEnter(ev: KeyboardEvent) {
  if (!form.password) {
    ev.preventDefault();
    passwordInputRef.value?.focus();
  }
}

function focusFirstInvalid() {
  void nextTick(() => {
    if (effectiveNameError.value) {
      nameInputRef.value?.focus();
    } else if (effectiveEmailError.value) {
      emailInputRef.value?.focus();
    } else if (effectivePasswordError.value) {
      passwordInputRef.value?.focus();
    } else if (termsError.value) {
      termsInputRef.value?.focus();
    }
  });
}

function submitRegister() {
  if (form.processing) return;

  submittedOnce.value = true;
  networkError.value = '';
  clientNameError.value = validateName(form.name);
  clientEmailError.value = validateEmailClient(form.email);
  clientPasswordError.value = validatePassword(form.password);
  termsError.value = acceptedTerms.value
    ? ''
    : 'Setujui Ketentuan Penggunaan dan Kebijakan Privasi terlebih dulu.';

  if (
    clientNameError.value ||
    clientEmailError.value ||
    clientPasswordError.value ||
    termsError.value
  ) {
    focusFirstInvalid();
    return;
  }

  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    networkError.value = 'Koneksi terputus. Coba lagi saat sudah tersambung.';
    return;
  }

  form.next = props.next || '';
  form.post('/register', {
    preserveScroll: true,
    onError: () => {
      form.reset('password');
      focusFirstInvalid();
    },
    onNetworkError: () => {
      networkError.value = 'Koneksi terputus. Coba lagi saat sudah tersambung.';
      return false;
    },
    onHttpException: () => {
      networkError.value = 'Koneksi terputus. Coba lagi saat sudah tersambung.';
      return false;
    },
  });
}
</script>

<template>
  <Head title="Buat akun - melaju.run" />

  <AuthScreenShell
    mode="register"
    artwork-variant="compact"
    show-mode-tabs
    :login-href="loginHref"
    :register-href="registerSelfHref"
    hero-eyebrow="MULAI PERJALANANMU"
    hero-headline="SIAP DI GARIS START."
    hero-caption="Dari lari pagi 5K pertama hingga trail lintas pegunungan, semua dimulai di sini."
    :fallback-back-href="safeBackHref"
    back-label="Kembali"
  >
    <div class="auth-head">
      <h1 class="auth-title" data-page-heading tabindex="-1">Buat akun Melaju</h1>
      <p class="auth-desc">{{ contextSubtitle }}</p>
    </div>

    <div v-if="networkError" class="auth-status-box is-error" role="alert" aria-live="polite">
      <AppIcon name="alert" :size="18" />
      <span>{{ networkError }}</span>
    </div>

    <form class="auth-form" novalidate @submit.prevent="submitRegister">
      <div class="auth-field">
        <label for="reg-name" class="auth-label">Nama panggilan</label>
        <input
          id="reg-name"
          ref="nameInputRef"
          v-model="form.name"
          type="text"
          class="auth-input"
          autocomplete="nickname"
          placeholder="Oktavian"
          :aria-invalid="effectiveNameError ? 'true' : undefined"
          :aria-describedby="effectiveNameError ? 'reg-name-err' : undefined"
          required
          @blur="handleNameBlur"
          @keydown.enter="handleNameEnter"
        />
        <p v-if="effectiveNameError" id="reg-name-err" class="auth-field-error" role="alert">
          {{ effectiveNameError }}
        </p>
      </div>

      <div class="auth-field">
        <label for="reg-email" class="auth-label">Email</label>
        <input
          id="reg-email"
          ref="emailInputRef"
          v-model="form.email"
          type="email"
          class="auth-input"
          autocomplete="email"
          inputmode="email"
          autocapitalize="off"
          spellcheck="false"
          placeholder="nama@email.com"
          :aria-invalid="effectiveEmailError ? 'true' : undefined"
          :aria-describedby="effectiveEmailError ? 'reg-email-err' : undefined"
          required
          @blur="handleEmailBlur"
          @keydown.enter="handleEmailEnter"
        />
        <p v-if="effectiveEmailError" id="reg-email-err" class="auth-field-error" role="alert">
          {{ effectiveEmailError }}
        </p>
      </div>

      <div class="auth-field">
        <label for="reg-password" class="auth-label">Kata sandi</label>
        <div class="auth-password-wrap">
          <input
            id="reg-password"
            ref="passwordInputRef"
            v-model="form.password"
            :type="showPassword ? 'text' : 'password'"
            class="auth-input has-toggle"
            autocomplete="new-password"
            placeholder="Minimal 8 karakter"
            :aria-invalid="effectivePasswordError ? 'true' : undefined"
            :aria-describedby="
              effectivePasswordError ? 'reg-password-err reg-password-rule' : 'reg-password-rule'
            "
            required
            @blur="handlePasswordBlur"
          />
          <button
            type="button"
            class="auth-eye-btn"
            :aria-label="showPassword ? 'Sembunyikan kata sandi' : 'Tampilkan kata sandi'"
            @click="
              togglePasswordWithCaret(passwordInputRef, showPassword, (v) => {
                showPassword = v;
              })
            "
          >
            <AppIcon :name="showPassword ? 'eye-off' : 'eye'" :size="18" />
          </button>
        </div>
        <p id="reg-password-rule" class="auth-password-meter" :class="{ 'is-met': passwordMeetsLength }">
          <span class="auth-password-meter-ico" aria-hidden="true">
            <AppIcon name="check" :size="12" />
          </span>
          <span>
            {{
              passwordMeetsLength
                ? 'Minimal 8 karakter terpenuhi'
                : `Minimal 8 karakter (${form.password.length}/8)`
            }}
          </span>
        </p>
        <p v-if="effectivePasswordError" id="reg-password-err" class="auth-field-error" role="alert">
          {{ effectivePasswordError }}
        </p>
      </div>

      <div class="consent-group">
        <div class="consent-row">
          <input
            id="reg-terms"
            ref="termsInputRef"
            v-model="acceptedTerms"
            type="checkbox"
            class="consent-box"
            :aria-invalid="termsError ? 'true' : undefined"
            :aria-describedby="termsError ? 'reg-terms-err' : undefined"
          />
          <div class="consent-text">
            <label for="reg-terms">Aku menyetujui </label>
            <button type="button" class="legal-inline-btn" @click="legalModalDoc = 'terms'">
              Ketentuan Penggunaan
            </button>
            <label for="reg-terms"> dan </label>
            <button type="button" class="legal-inline-btn" @click="legalModalDoc = 'privacy'">
              Kebijakan Privasi
            </button>
            <label for="reg-terms">.</label>
          </div>
        </div>
        <p v-if="termsError" id="reg-terms-err" class="auth-field-error" role="alert">
          {{ termsError }}
        </p>

        <label class="consent-row is-optional">
          <input v-model="form.promo_opt_in" type="checkbox" class="consent-box" />
          <span class="consent-text">Kirim kabar event baru dan info promosi (opsional).</span>
        </label>
      </div>

      <button type="submit" class="auth-cta" :disabled="form.processing">
        <span v-if="form.processing" class="auth-spinner" aria-hidden="true"></span>
        <span>{{ form.processing ? 'Membuat akun...' : 'Buat akun' }}</span>
      </button>
    </form>

    <template v-if="props.googleLoginUrl">
      <div class="auth-divider"><span>atau</span></div>
      <a :href="props.googleLoginUrl" class="auth-google-btn">
        <svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true">
          <path fill="#4285F4" d="M21.8 12.2c0-.7-.1-1.4-.2-2H12v3.8h5.5a4.7 4.7 0 0 1-2 3.1v2.6h3.2c1.9-1.8 3.1-4.4 3.1-7.5z" />
          <path fill="#34A853" d="M12 22c2.7 0 5-.9 6.7-2.4l-3.2-2.6c-.9.6-2.1 1-3.5 1-2.7 0-5-1.8-5.8-4.3H2.9v2.7A10 10 0 0 0 12 22z" />
          <path fill="#FBBC05" d="M6.2 13.7a6 6 0 0 1 0-3.4V7.6H2.9a10 10 0 0 0 0 8.8l3.3-2.7z" />
          <path fill="#EA4335" d="M12 6c1.5 0 2.8.5 3.9 1.5l2.9-2.9A10 10 0 0 0 2.9 7.6l3.3 2.7C7 7.8 9.3 6 12 6z" />
        </svg>
        <span>Lanjut dengan Google</span>
      </a>
    </template>

    <div class="auth-switch">
      <span>Sudah punya akun?</span>
      <Link
        :href="loginHref"
        replace
        class="auth-switch-link"
        @click="prepareAuthSwitch()"
      >
        Masuk
      </Link>
    </div>

    <ShellModal
      :open="legalModalDoc !== null"
      :title="legalModalDoc === 'privacy' ? 'Kebijakan Privasi melaju.run' : 'Ketentuan Penggunaan melaju.run'"
      @close="legalModalDoc = null"
    >
      <div class="legal-sheet-copy">
        <template v-if="legalModalDoc === 'terms'">
          <p>
            Akun melaju.run digunakan untuk menyimpan tiket peserta, memantau status pembayaran,
            serta menampilkan jadwal pengambilan race pack yang diterbitkan penyelenggara acara.
          </p>
          <p>
            Setiap pendaftaran event tetap mengikuti syarat kategori, batas kuota, serta ketentuan
            keselamatan yang ditetapkan masing-masing penyelenggara resmi.
          </p>
        </template>
        <template v-else>
          <p>
            Nama panggilan, email akun, dan preferensi lari disimpan untuk mengaitkan tiket aktif dan
            mengirim pembaruan acara sesuai pengaturan notifikasi kamu.
          </p>
          <p>
            Data registrasi resmi event tidak diubah otomatis ketika kamu memperbarui profil tampilan,
            dan kamu dapat menghapus akun kapan saja melalui Pengaturan.
          </p>
        </template>
      </div>
    </ShellModal>
  </AuthScreenShell>
</template>

<style scoped>
.consent-group {
  display: flex;
  flex-direction: column;
  gap: 10px;
  padding: 14px;
  border-radius: 16px;
  background: #131318;
  border: 1px solid var(--border);
}

.consent-row {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  min-height: 44px;
}

.consent-row.is-optional {
  cursor: pointer;
}

.consent-box {
  width: 22px;
  height: 22px;
  margin-top: 1px;
  flex-shrink: 0;
  border-radius: 6px;
  accent-color: var(--ink);
  cursor: pointer;
}

.consent-text {
  font-size: 14px;
  line-height: 21px;
  color: var(--muted);
}

.legal-inline-btn {
  display: inline;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--ink);
  font: inherit;
  font-weight: 600;
  text-decoration: underline;
  text-underline-offset: 3px;
  cursor: pointer;
}

.legal-inline-btn:hover {
  color: var(--focus);
}

.legal-sheet-copy {
  display: flex;
  flex-direction: column;
  gap: 12px;
  font-size: 15px;
  line-height: 23px;
  color: var(--muted);
}

.legal-sheet-copy p {
  margin: 0;
}
</style>
