<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '../AppIcon.vue';
import ShellModal from '../ShellModal.vue';
import {
  addRunnerMemoryPhoto,
  registerSessionLocalMedia,
  registerUploadedCutoutMedia,
  removeRunnerMemoryPhoto,
  setPendingBannerDraft,
} from '../../services/journey/posterStore';
import type { MediaAssetRecord } from '../../services/journey/types';

const props = defineProps<{
  memories: Array<{ media: MediaAssetRecord; resultId: string }>;
  ownerId: string;
}>();

const viewerOpen = ref(false);
const selectedItem = ref<{ media: MediaAssetRecord; resultId: string } | null>(null);
const fileInputEl = ref<HTMLInputElement | null>(null);
const uploading = ref(false);
const uploadError = ref<string | null>(null);

const stackCards = computed(() => props.memories.slice(0, 3));

function getCardTransform(index: number, count: number): string {
  if (count <= 1) return 'rotate(0deg)';
  if (count === 2) return index === 0 ? 'rotate(-4deg) translateX(-8px)' : 'rotate(4deg) translateX(8px)';
  if (index === 0) return 'rotate(-7deg) translateX(-18px) translateY(8px)';
  if (index === 1) return 'rotate(0deg) translateY(0px)';
  return 'rotate(7deg) translateX(18px) translateY(8px)';
}

function readXsrfToken(): string | null {
  if (typeof document === 'undefined') return null;
  const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
  if (match?.[1]) {
    try {
      return decodeURIComponent(match[1]);
    } catch {
      return match[1];
    }
  }
  const meta = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content;
  return meta || null;
}

async function handleMemoryUpload(ev: Event) {
  uploadError.value = null;
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;

  const isAllowedImage =
    ['image/jpeg', 'image/png', 'image/webp', 'image/jpg'].includes(file.type.toLowerCase()) ||
    /\.(jpe?g|png|webp)$/i.test(file.name || '');
  if (!isAllowedImage) {
    uploadError.value = 'Format gambar harus JPG, PNG, atau WebP.';
    return;
  }
  if (file.size > 5 * 1024 * 1024) {
    uploadError.value = 'Ukuran gambar melebihi 5 MB.';
    return;
  }

  uploading.value = true;
  try {
    const formData = new FormData();
    formData.append('photo', file);
    formData.append('mode', 'memory');
    const headers: Record<string, string> = { Accept: 'application/json' };
    const xsrf = readXsrfToken();
    if (xsrf) headers['X-XSRF-TOKEN'] = xsrf;

    const res = await fetch('/profile/poster/cutout', {
      method: 'POST',
      headers,
      credentials: 'same-origin',
      body: formData,
    });
    if (res.ok) {
      const payload = (await res.json()) as {
        id: string;
        originalUrl: string;
        cutoutUrl: string | null;
      };
      const rec = registerUploadedCutoutMedia(props.ownerId, {
        id: payload.id,
        title: file.name || 'Gambar Melaju kamu',
        originalUrl: payload.originalUrl,
        cutoutUrl: payload.cutoutUrl,
      });
      addRunnerMemoryPhoto(props.ownerId, rec);
      return;
    }
  } catch {
    // Fall back to browser-local preview
  } finally {
    uploading.value = false;
  }

  const local = registerSessionLocalMedia(props.ownerId, file, 'Kenangan Melaju');
  addRunnerMemoryPhoto(props.ownerId, local);
}

function openMemory(item: { media: MediaAssetRecord; resultId: string }) {
  selectedItem.value = item;
  viewerOpen.value = true;
}

function useAsBanner() {
  if (!selectedItem.value) return;
  setPendingBannerDraft({
    assetId: selectedItem.value.media.id,
    returnTo: '/profil',
    sourceResultId: selectedItem.value.resultId,
  });
  viewerOpen.value = false;
  router.visit('/profile/appearance');
}

function removeSelectedMemory() {
  if (!selectedItem.value) return;
  removeRunnerMemoryPhoto(props.ownerId, selectedItem.value.media.id);
  viewerOpen.value = false;
  selectedItem.value = null;
}
</script>

<template>
  <section class="memories-section" aria-labelledby="kenangan-title">
    <div class="sec-head">
      <h2 id="kenangan-title" class="sec-title">Kenangan lomba</h2>
      <div class="head-actions">
        <button
          v-if="stackCards.length > 0"
          type="button"
          class="sec-link-btn"
          :disabled="uploading"
          @click="fileInputEl?.click()"
        >
          {{ uploading ? 'Mengunggah...' : 'Tambah gambar' }}
        </button>
        <Link href="/profile/journey" class="sec-link">Lihat semua</Link>
      </div>
    </div>

    <input
      ref="fileInputEl"
      type="file"
      accept="image/jpeg,image/png,image/webp,image/*"
      class="hidden-file"
      @change="handleMemoryUpload"
    />

    <p v-if="uploadError" class="mem-error" role="alert">{{ uploadError }}</p>

    <div v-if="stackCards.length > 0" class="stack-stage">
      <button
        v-for="(item, idx) in stackCards"
        :key="item.media.id"
        type="button"
        class="stack-card"
        :class="{ 'is-center': stackCards.length >= 3 ? idx === 1 : idx === 0 }"
        :style="{ transform: getCardTransform(idx, stackCards.length) }"
        :aria-label="`Buka foto kenangan ${item.media.eventName}`"
        @click="openMemory(item)"
      >
        <img :src="item.media.url" :alt="item.media.eventName" class="stack-img" loading="lazy" />
        <div class="stack-scrim" aria-hidden="true"></div>
        <span class="stack-caption">{{ item.media.eventName }}</span>
      </button>
    </div>

    <div v-else class="surface-card empty-mem-box">
      <p class="meta-text">Belum ada gambar kenangan lomba di akun ini.</p>
      <button
        type="button"
        class="btn-secondary add-mem-btn"
        :disabled="uploading"
        @click="fileInputEl?.click()"
      >
        <AppIcon name="upload" :size="17" />
        <span>{{ uploading ? 'Memproses gambar...' : 'Tambahkan gambar melaju kamu' }}</span>
      </button>
    </div>

    <ShellModal
      :open="viewerOpen"
      :title="selectedItem?.media.eventName || 'Kenangan lomba'"
      @close="viewerOpen = false"
    >
      <div v-if="selectedItem" class="viewer-body">
        <div class="viewer-photo-box">
          <img
            :src="selectedItem.media.url"
            :alt="selectedItem.media.title"
            class="viewer-photo"
          />
        </div>
        <p class="meta-text">{{ selectedItem.media.title }}</p>
        <div class="viewer-actions">
          <button type="button" class="btn-primary viewer-btn" @click="useAsBanner">
            Gunakan sebagai banner
          </button>
          <Link
            v-if="selectedItem.resultId !== 'personal'"
            :href="`/profile/journey/races/${encodeURIComponent(selectedItem.resultId)}`"
            class="btn-secondary viewer-btn"
          >
            <span>Lihat Race Recap</span>
            <AppIcon name="chevron-right" :size="16" />
          </Link>
          <button
            v-if="selectedItem.media.source === 'local_upload'"
            type="button"
            class="btn-secondary viewer-btn is-danger"
            @click="removeSelectedMemory"
          >
            Hapus gambar
          </button>
        </div>
      </div>
    </ShellModal>
  </section>
</template>

<style scoped>
.memories-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.head-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.sec-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.3125rem;
  line-height: 1.24;
  font-weight: 700;
  color: var(--ink);
}

.sec-link,
.sec-link-btn {
  font-size: 0.875rem;
  font-weight: 700;
  color: var(--accent);
  text-decoration: none;
  background: none;
  border: none;
  padding: 0;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
  cursor: pointer;
}

.hidden-file {
  display: none;
}

.mem-error {
  margin: 0;
  padding: 10px 14px;
  border-radius: 14px;
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 13px;
}

.stack-stage {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 224px;
  padding: 12px 10px 18px;
}

.stack-card {
  position: relative;
  width: 126px;
  aspect-ratio: 4 / 5;
  margin-inline: -14px;
  padding: 0;
  border-radius: 20px;
  overflow: hidden;
  border: 2px solid rgba(250, 250, 252, 0.22);
  background: var(--surface);
  box-shadow: 0 14px 28px rgba(0, 0, 0, 0.45);
  cursor: pointer;
  z-index: 1;
  transition: transform 240ms var(--ease-enter);
}

.stack-card.is-center {
  width: 140px;
  z-index: 3;
  border-color: rgba(250, 250, 252, 0.42);
}

.stack-card:hover {
  z-index: 4;
}

.stack-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.stack-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, transparent 48%, rgba(9, 9, 12, 0.88) 100%);
  pointer-events: none;
}

.stack-caption {
  position: absolute;
  left: 8px;
  right: 8px;
  bottom: 8px;
  font-size: 11px;
  font-weight: 700;
  color: var(--ink);
  text-align: left;
  line-height: 1.25;
}

.empty-mem-box {
  padding: 18px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
}

.empty-mem-box p {
  margin: 0;
}

.add-mem-btn {
  width: 100%;
  min-height: 48px;
}

.viewer-body {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.viewer-body p {
  margin: 0;
}

.viewer-photo-box {
  border-radius: 18px;
  overflow: hidden;
  background: #0d0d12;
  max-height: 360px;
}

.viewer-photo {
  width: 100%;
  max-height: 360px;
  object-fit: contain;
  display: block;
}

.viewer-actions {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.viewer-btn {
  width: 100%;
}

.viewer-btn.is-danger {
  color: var(--danger);
}

[data-motion='reduced'] .stack-card {
  transition: none !important;
}

@media (prefers-reduced-motion: reduce) {
  .stack-card {
    transition: none !important;
  }
}
</style>
