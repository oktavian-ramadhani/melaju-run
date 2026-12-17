<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { Head, Link, router, useForm, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import AppIcon from '../components/AppIcon.vue';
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
  demoLoginEnabled: boolean;
  contextKind?: 'default' | 'event' | 'tickets';
  contextEventName?: string | null;
  googleLoginUrl?: string | null;
}>();

const page = usePage<SharedPageProps>();
const { draftEmail } = useAuthDraftEmail();

const showPassword = ref(false);
const submittedOnce = ref(false);
const emailTouched = ref(false);
const clientEmailError = ref('');
const clientPasswordError = ref('');
const networkError = ref('');

const emailInputRef = ref<HTMLInputElement | null>(null);
const passwordInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
  email: draftEmail.value,
  password: '',
  remember: true,
  next: props.next || '/home',
});

watch(
  () => form.email,
  (val) => {
    draftEmail.value = val;
    if (emailTouched.value || submittedOnce.value || clientEmailError.value) {
      clientEmailError.value = validateEmailClient(val);
    }
    if (form.errors.email) {
      form.clearErrors('email');
    }
    if (networkError.value) networkError.value = '';
  },
);

watch(
  () => form.password,
  (val) => {
    if (submittedOnce.value && clientPasswordError.value && val.length > 0) {
      clientPasswordError.value = '';
    }
    if (form.errors.password) {
      form.clearErrors('password');
    }
    if (networkError.value) networkError.value = '';
  },
);

const contextSubtitle = computed(() => {
  if (props.contextKind === 'event' && props.contextEventName) {
    return `Masuk untuk melanjutkan pendaftaran ${props.contextEventName}.`;
  }
  if (props.contextKind === 'tickets') {
    return 'Masuk untuk membuka tiketmu.';
  }
  return 'Masuk untuk melihat tiket dan agenda larimu.';
});

const safeBackHref = computed(() => props.next || '/home');

const loginSelfHref = computed(() =>
  props.next ? `/masuk?next=${encodeURIComponent(props.next)}` : '/masuk',
);

const registerHref = computed(() =>
  props.next ? `/daftar?next=${encodeURIComponent(props.next)}` : '/daftar',
);

const serverEmailError = computed(() =>
  normalizeAuthServerError(form.errors.email, 'login'),
);

const serverPasswordError = computed(() =>
  normalizeAuthServerError(form.errors.password, 'login'),
);

const isCredentialRejection = computed(() => {
  const err = serverEmailError.value || serverPasswordError.value;
  return err === 'Email atau kata sandi belum cocok.';
});

const effectiveEmailError = computed(() => {
  if (clientEmailError.value) return clientEmailError.value;
  if (serverEmailError.value) return serverEmailError.value;
  if (!serverPasswordError.value && page.props.flash.error) {
    return normalizeAuthServerError(page.props.flash.error, 'login');
  }
  return '';
});

const effectivePasswordError = computed(() => {
  if (clientPasswordError.value) return clientPasswordError.value;
  return serverPasswordError.value;
});

function handleEmailBlur() {
  emailTouched.value = true;
  if (form.email.trim().length > 0 || submittedOnce.value) {
    clientEmailError.value = validateEmailClient(form.email);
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
    if (effectiveEmailError.value) {
      emailInputRef.value?.focus();
    } else if (effectivePasswordError.value) {
      passwordInputRef.value?.focus();
    }
  });
}

function submitLogin() {
  if (form.processing) return;

  submittedOnce.value = true;
  networkError.value = '';
  clientEmailError.value = validateEmailClient(form.email);
  clientPasswordError.value = form.password ? '' : 'Masukkan kata sandi kamu.';

  if (clientEmailError.value || clientPasswordError.value) {
    focusFirstInvalid();
    return;
  }

  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    networkError.value = 'Koneksi terputus. Coba lagi saat sudah tersambung.';
    return;
  }

  form.next = props.next || '/home';
  form.post('/login', {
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

function demoLoginAs(email: string) {
  router.post(
    '/demo-login',
    { email, next: props.next || '/home' },
    { preserveScroll: false },
  );
}
</script>

<template>
  <Head title="Masuk - melaju.run" />

  <AuthScreenShell
    mode="login"
    artwork-variant="login"
    show-mode-tabs
    :login-href="loginSelfHref"
    :register-href="registerHref"
    hero-eyebrow="MELAJU RUNNER ID"
    hero-headline="SETIAP LANGKAH PUNYA CERITA."
    hero-caption="Tiket QR, nomor BIB, dan poster perjalanan larimu tersimpan rapi di satu akun."
    :fallback-back-href="safeBackHref"
    back-label="Kembali"
  >
    <div class="auth-head">
      <h1 class="auth-title" data-page-heading tabindex="-1">Senang kamu kembali.</h1>
      <p class="auth-desc">{{ contextSubtitle }}</p>
    </div>

    <div v-if="page.props.flash.status" class="auth-status-box is-ok" role="status" aria-live="polite">
      <AppIcon name="check" :size="18" />
      <span>{{ page.props.flash.status }}</span>
    </div>

    <div v-if="networkError" class="auth-status-box is-error" role="alert" aria-live="polite">
      <AppIcon name="alert" :size="18" />
      <span>{{ networkError }}</span>
    </div>

    <form class="auth-form" novalidate @submit.prevent="submitLogin">
      <div class="auth-field">
        <label for="login-email" class="auth-label">Email</label>
        <input
          id="login-email"
          ref="emailInputRef"
          v-model="form.email"
          type="email"
          class="auth-input"
          autocomplete="username"
          inputmode="email"
          autocapitalize="off"
          spellcheck="false"
          placeholder="nama@email.com"
          :aria-invalid="effectiveEmailError ? 'true' : undefined"
          :aria-describedby="effectiveEmailError ? 'login-email-err' : undefined"
          required
          @blur="handleEmailBlur"
          @keydown.enter="handleEmailEnter"
        />
        <p v-if="effectiveEmailError" id="login-email-err" class="auth-field-error" role="alert">
          <span>{{ effectiveEmailError }}</span>
          <Link
            v-if="isCredentialRejection && !effectivePasswordError"
            href="/pulihkan"
            class="auth-error-link"
            @click="prepareAuthSwitch()"
          >
            Lupa sandi?
          </Link>
        </p>
      </div>

      <div class="auth-field">
        <div class="auth-label-row">
          <label for="login-password" class="auth-label">Kata sandi</label>
          <Link href="/pulihkan" class="auth-label-action" @click="prepareAuthSwitch()">
            Lupa sandi?
          </Link>
        </div>
        <div class="auth-password-wrap">
          <input
            id="login-password"
            ref="passwordInputRef"
            v-model="form.password"
            :type="showPassword ? 'text' : 'password'"
            class="auth-input has-toggle"
            autocomplete="current-password"
            placeholder="Masukkan kata sandi"
            :aria-invalid="effectivePasswordError ? 'true' : undefined"
            :aria-describedby="effectivePasswordError ? 'login-password-err' : undefined"
            required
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
        <p v-if="effectivePasswordError" id="login-password-err" class="auth-field-error" role="alert">
          <span>{{ effectivePasswordError }}</span>
          <Link
            v-if="isCredentialRejection"
            href="/pulihkan"
            class="auth-error-link"
            @click="prepareAuthSwitch()"
          >
            Lupa sandi?
          </Link>
        </p>
      </div>

      <button type="submit" class="auth-cta" :disabled="form.processing">
        <span v-if="form.processing" class="auth-spinner" aria-hidden="true"></span>
        <span>{{ form.processing ? 'Sedang masuk...' : 'Masuk' }}</span>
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
      <span>Belum punya akun?</span>
      <Link
        :href="registerHref"
        replace
        class="auth-switch-link"
        @click="prepareAuthSwitch()"
      >
        Buat akun
      </Link>
    </div>

    <details v-if="demoLoginEnabled" class="auth-demo-drawer">
      <summary class="auth-demo-summary">
        <span>Akun uji lokal (Dev)</span>
        <span class="auth-demo-chevron" aria-hidden="true">
          <AppIcon name="chevron-down" :size="16" />
        </span>
      </summary>
      <div class="auth-demo-list">
        <button
          type="button"
          class="auth-demo-account is-featured"
          @click="demoLoginAs('demo.oktavianramadhani@melaju.run')"
        >
          <span class="auth-demo-avatar" aria-hidden="true">OR</span>
          <span class="auth-demo-meta">
            <span class="auth-demo-top">
              <span class="auth-demo-name">Oktavian Ramadhani</span>
              <span class="auth-demo-role">Pelari</span>
            </span>
            <span class="auth-demo-email">demo.oktavianramadhani@melaju.run</span>
          </span>
          <span class="auth-demo-arrow" aria-hidden="true">
            <AppIcon name="chevron-right" :size="16" />
          </span>
        </button>
        <button
          type="button"
          class="auth-demo-account"
          @click="demoLoginAs('testrun202@gmail.com')"
        >
          <span class="auth-demo-avatar" aria-hidden="true">EO</span>
          <span class="auth-demo-meta">
            <span class="auth-demo-top">
              <span class="auth-demo-name">EO Bandung</span>
              <span class="auth-demo-role">EO</span>
            </span>
            <span class="auth-demo-email">testrun202@gmail.com</span>
          </span>
          <span class="auth-demo-arrow" aria-hidden="true">
            <AppIcon name="chevron-right" :size="16" />
          </span>
        </button>
      </div>
    </details>
  </AuthScreenShell>
</template>
