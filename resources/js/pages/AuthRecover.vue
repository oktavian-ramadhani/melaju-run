<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import AppIcon from '../components/AppIcon.vue';
import AuthScreenShell from '../components/auth/AuthScreenShell.vue';
import {
  normalizeAuthServerError,
  prepareAuthSwitch,
  useAuthDraftEmail,
  validateEmailClient,
} from '../composables/useAuthFlow';
import '../../css/auth.css';

const page = usePage<SharedPageProps>();
const { draftEmail } = useAuthDraftEmail();

const submittedOnce = ref(false);
const emailTouched = ref(false);
const clientEmailError = ref('');
const networkError = ref('');

const emailInputRef = ref<HTMLInputElement | null>(null);

const form = useForm({
  email: draftEmail.value,
});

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

const effectiveEmailError = computed(
  () => clientEmailError.value || normalizeAuthServerError(form.errors.email, 'recover'),
);

function handleEmailBlur() {
  emailTouched.value = true;
  if (form.email.trim().length > 0 || submittedOnce.value) {
    clientEmailError.value = validateEmailClient(form.email);
  }
}

function submitRecover() {
  if (form.processing) return;

  submittedOnce.value = true;
  networkError.value = '';
  clientEmailError.value = validateEmailClient(form.email);

  if (clientEmailError.value) {
    void nextTick(() => emailInputRef.value?.focus());
    return;
  }

  if (typeof navigator !== 'undefined' && navigator.onLine === false) {
    networkError.value = 'Koneksi terputus. Coba lagi saat sudah tersambung.';
    return;
  }

  form.post('/pulihkan', {
    preserveScroll: true,
    onError: () => {
      void nextTick(() => emailInputRef.value?.focus());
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
  <Head title="Atur ulang kata sandi - melaju.run" />

  <AuthScreenShell
    mode="recover"
    artwork-variant="compact"
    hero-eyebrow="PEMULIHAN AKSES"
    hero-headline="KEMBALI KE LINTASAN."
    hero-caption="Kami kirimkan tautan aman ke email terdaftar untuk mengatur ulang kata sandimu."
    back-href="/masuk"
    back-label="Kembali ke Masuk"
  >
    <div class="auth-head">
      <h1 class="auth-title" data-page-heading tabindex="-1">Atur ulang kata sandi</h1>
      <p class="auth-desc">
        Masukkan email akunmu untuk menerima tautan pengaturan ulang kata sandi.
      </p>
    </div>

    <div v-if="page.props.flash.status" class="auth-status-box is-ok" role="status" aria-live="polite">
      <AppIcon name="check" :size="18" />
      <span>{{ page.props.flash.status }}</span>
    </div>

    <div v-if="networkError" class="auth-status-box is-error" role="alert" aria-live="polite">
      <AppIcon name="alert" :size="18" />
      <span>{{ networkError }}</span>
    </div>

    <form class="auth-form" novalidate @submit.prevent="submitRecover">
      <div class="auth-field">
        <label for="recover-email" class="auth-label">Email</label>
        <input
          id="recover-email"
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
          :aria-describedby="effectiveEmailError ? 'recover-email-err' : undefined"
          required
          @blur="handleEmailBlur"
        />
        <p v-if="effectiveEmailError" id="recover-email-err" class="auth-field-error" role="alert">
          {{ effectiveEmailError }}
        </p>
      </div>

      <button type="submit" class="auth-cta" :disabled="form.processing">
        <span v-if="form.processing" class="auth-spinner" aria-hidden="true"></span>
        <span>{{ form.processing ? 'Mengirim tautan...' : 'Kirim tautan' }}</span>
      </button>
    </form>

    <div class="auth-switch">
      <Link
        href="/masuk"
        replace
        class="auth-switch-link"
        @click="prepareAuthSwitch()"
      >
        Kembali ke Masuk
      </Link>
    </div>
  </AuthScreenShell>
</template>
