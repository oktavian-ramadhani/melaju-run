<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import PhotosSimBanner from '../components/photos/PhotosSimBanner.vue';
import {
  createPhotosService,
  PhotosServiceError,
  type PhotoEventDto,
  type PhotosCapabilities,
} from '../services/photos';
import { usePhotosSession } from '../services/photos/usePhotosSession';

const props = defineProps<{
  photoEvent: PhotoEventDto;
  capabilities: PhotosCapabilities;
  userBib: string | null;
}>();

const session = usePhotosSession();
const bibInput = ref('');
const errorText = ref<string | null>(null);
const isSubmitting = ref(false);
const inputEl = ref<HTMLInputElement | null>(null);

let activeAbort: AbortController | null = null;
let removeBefore: (() => void) | null = null;

function cancelActiveRequest() {
  if (activeAbort) {
    activeAbort.abort();
    activeAbort = null;
  }
}

onMounted(() => {
  session.ensureEventContext(props.photoEvent.slug);
  removeBefore = router.on('before', cancelActiveRequest);
});

onBeforeUnmount(() => {
  removeBefore?.();
  cancelActiveRequest();
});

function useMyBib() {
  if (!props.userBib) return;
  bibInput.value = props.userBib;
  errorText.value = null;
  inputEl.value?.focus();
}

function clearError() {
  if (errorText.value) {
    errorText.value = null;
  }
}

async function submitBibSearch() {
  if (isSubmitting.value) return;
  errorText.value = null;

  cancelActiveRequest();
  const controller = new AbortController();
  activeAbort = controller;
  isSubmitting.value = true;

  try {
    const service = createPhotosService(props.capabilities);
    const response = await service.searchByBib(props.photoEvent.slug, {
      bib: bibInput.value,
      signal: controller.signal,
    });
    if (controller.signal.aborted) return;

    session.setSearchResult(props.photoEvent.slug, response);
    router.visit(`/photos/${props.photoEvent.slug}/results`);
  } catch (err) {
    if (err instanceof PhotosServiceError && err.code === 'ABORTED') {
      return;
    }
    errorText.value =
      err instanceof PhotosServiceError
        ? err.message
        : 'Pencarian nomor BIB gagal diproses.';
    inputEl.value?.focus();
  } finally {
    if (activeAbort === controller) {
      activeAbort = null;
    }
    isSubmitting.value = false;
  }
}
</script>

<template>
  <div class="bib-page">
    <header class="compact-bar">
      <Link
        :href="`/photos/${photoEvent.slug}`"
        class="icon-btn"
        aria-label="Kembali ke event foto"
      >
        <AppIcon name="back" :size="20" />
      </Link>
      <div class="bar-event-title">{{ photoEvent.name }}</div>
      <PhotosSimBanner v-if="capabilities.isSimulation" compact />
    </header>

    <div class="bib-shell">
      <section class="bib-intro">
        <h1 class="screen-title" data-page-heading tabindex="-1">Masukkan nomor BIB</h1>
        <p class="meta-text bib-lead">
          Tulis nomor BIB persis seperti di tiketmu, termasuk angka nol di depan. Contoh:
          <strong class="tabular-nums">{{ capabilities.bibSearch.formatHint }}</strong>.
        </p>
      </section>

      <div v-if="userBib" class="surface-card my-bib-box">
        <div>
          <div class="meta-text">Nomor BIB terkonfirmasi pada akunmu</div>
          <strong class="my-bib-val tabular-nums">BIB {{ userBib }}</strong>
        </div>
        <button type="button" class="btn-secondary" @click="useMyBib">
          Pakai BIB saya ({{ userBib }})
        </button>
      </div>

      <form class="bib-form" novalidate @submit.prevent="submitBibSearch">
        <div class="field-group">
          <label for="bib-number-input" class="field-label">Nomor BIB</label>
          <input
            id="bib-number-input"
            ref="inputEl"
            v-model="bibInput"
            type="text"
            inputmode="text"
            autocomplete="off"
            autocapitalize="characters"
            spellcheck="false"
            placeholder="Contoh: 0042"
            class="field-input tabular-nums bib-input"
            :aria-invalid="Boolean(errorText)"
            aria-describedby="bib-format-hint bib-error-msg"
            @input="clearError"
          />
          <p id="bib-format-hint" class="meta-text field-hint">
            Spasi di awal atau akhir akan dirapikan, tetapi angka seperti 42 tidak diubah menjadi 0042.
          </p>
          <p v-if="errorText" id="bib-error-msg" class="field-error" role="alert">
            {{ errorText }}
          </p>
        </div>

        <button type="submit" class="btn-primary submit-btn" :disabled="isSubmitting">
          <AppIcon name="search" :size="19" />
          <span>{{ isSubmitting ? 'Mencari foto...' : 'Cari foto' }}</span>
        </button>
      </form>

      <div class="alt-selfie-row">
        <span class="meta-text">Lupa nomor BIB?</span>
        <Link :href="`/photos/${photoEvent.slug}/selfie`" class="alt-link">
          Cari dengan selfie
        </Link>
      </div>
    </div>
  </div>
</template>

<style scoped>
.bib-page {
  padding: 12px var(--gutter) 40px;
}

.compact-bar {
  max-width: 560px;
  margin: 0 auto 16px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.bar-event-title {
  flex: 1;
  min-width: 0;
  font-weight: 700;
  font-size: 14px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.bib-shell {
  max-width: 560px;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.bib-intro {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.bib-lead {
  margin: 0;
}

.bib-lead strong {
  color: var(--ink);
}

.my-bib-box {
  padding: 14px 16px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.my-bib-val {
  display: block;
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
  color: var(--ink);
}

.bib-form {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.field-label {
  font-size: 14px;
  font-weight: 600;
  color: var(--ink);
}

.bib-input {
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 700;
  letter-spacing: 0.04em;
}

.field-hint {
  margin: 0;
  font-size: 13px;
}

.field-error {
  margin: 0;
  padding: 10px 14px;
  border-radius: var(--radius-input);
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 14px;
  line-height: 1.45;
}

.submit-btn {
  width: 100%;
}

.alt-selfie-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.alt-link {
  color: var(--ink);
  font-weight: 700;
  font-size: 14px;
  text-underline-offset: 4px;
}
</style>
