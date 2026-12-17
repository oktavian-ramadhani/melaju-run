<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { router, usePage } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';
import StickerGraphic from '../components/profile/StickerGraphic.vue';
import RunnerPosterStage from '../components/profile/RunnerPosterStage.vue';
import { POSTER_FILTERS, POSTER_THEMES } from '../services/journey/demoFixture';
import { extractDynamicPalette } from '../services/journey/colorExtract';
import {
  consumePendingBannerDraft,
  getJourneyRevisionTick,
  listSelectableMedia,
  loadSavedPosterConfig,
  registerSessionLocalMedia,
  registerUploadedCutoutMedia,
  resolveActiveJourneyContext,
  resolveMediaAsset,
  savePosterConfig,
  setLastProfileSaveNotice,
} from '../services/journey/posterStore';
import type {
  DynamicColorPalette,
  PosterBackgroundKind,
  PosterFilterKey,
  PosterStickerKey,
  PosterThemeKey,
  PosterTypeStyle,
  ProfilePosterConfig,
} from '../services/journey/types';
import type { SharedPageProps } from '../types';

const props = defineProps<{
  demoEnabled: boolean;
}>();

const page = usePage<SharedPageProps>();
const context = computed(() =>
  resolveActiveJourneyContext({
    authUser: page.props.auth.user,
    demoEnabled: props.demoEnabled,
  }),
);
const ownerId = computed(() => context.value.identity.ownerId);

const savedSnapshot = ref<ProfilePosterConfig>(
  loadSavedPosterConfig(ownerId.value, context.value.isStandardAccount),
);
const draft = ref<ProfilePosterConfig>(cloneConfig(savedSnapshot.value));

const undoStack = ref<ProfilePosterConfig[]>([]);
const redoStack = ref<ProfilePosterConfig[]>([]);

const returnPath = ref<string>('/profil');
const activeToolTab = ref<'theme' | 'effects' | 'photo' | 'type' | 'stickers'>('theme');
const previewSurfaceMode = ref<'dark' | 'light'>('dark');
const selectedStickerIdx = ref<number>(0);

const fileInputEl = ref<HTMLInputElement | null>(null);
const uploadLoading = ref(false);
const uploadError = ref<string | null>(null);
const uploadNotice = ref<string | null>(null);
const saveError = ref<string | null>(null);
const discardModalOpen = ref(false);
const conflictModalOpen = ref(false);
const dynamicPalette = ref<DynamicColorPalette | null>(null);

const previewBoxEl = ref<HTMLElement | null>(null);
let panStartX = 0;
let panStartY = 0;
let panBaseX = 0.5;
let panBaseY = 0.34;
let isPanningSubject = false;
let draggingStickerIdx = -1;

function cloneConfig(src: ProfilePosterConfig): ProfilePosterConfig {
  return JSON.parse(JSON.stringify(src)) as ProfilePosterConfig;
}

function pushHistory() {
  undoStack.value.push(cloneConfig(draft.value));
  if (undoStack.value.length > 25) undoStack.value.shift();
  redoStack.value = [];
}

onMounted(() => {
  const handoff = consumePendingBannerDraft();
  if (handoff) {
    returnPath.value = handoff.returnTo || '/profil';
    pushHistory();
    draft.value.subject.assetId = handoff.assetId;
    draft.value.subject.x = 0.52;
    draft.value.subject.y = 0.34;
    draft.value.subject.zoom = 1.04;
    activeToolTab.value = 'photo';
  }
});

const isDirty = computed(
  () => JSON.stringify(draft.value) !== JSON.stringify(savedSnapshot.value),
);

const mediaList = computed(() => {
  void getJourneyRevisionTick();
  return listSelectableMedia(ownerId.value, context.value.isStandardAccount);
});

const activeSubject = computed(() => {
  void getJourneyRevisionTick();
  return resolveMediaAsset(draft.value.subject.assetId, ownerId.value);
});

watch(
  () => activeSubject.value?.url,
  async (url) => {
    dynamicPalette.value = await extractDynamicPalette(url ?? null);
  },
  { immediate: true },
);

const stickerChoices: Array<{ key: PosterStickerKey; label: string }> = [
  { key: 'medal', label: 'Medali' },
  { key: 'fire', label: 'Api' },
  { key: 'shoe', label: 'Sepatu' },
  { key: 'mountain', label: 'Gunung' },
  { key: 'flag', label: 'Bendera' },
];

const fontChoices: Array<{ key: PosterTypeStyle; label: string }> = [
  { key: 'condensed', label: 'Condensed' },
  { key: 'bold', label: 'Bold' },
  { key: 'rounded', label: 'Rounded' },
  { key: 'serif', label: 'Serif' },
];

const bgKindChoices: Array<{ key: PosterBackgroundKind; label: string }> = [
  { key: 'photo', label: 'Foto asli' },
  { key: 'dynamic', label: 'Warna dinamis' },
  { key: 'preset', label: 'Gradient' },
  { key: 'solid', label: 'Solid' },
];

function setBackgroundKind(kind: PosterBackgroundKind) {
  pushHistory();
  draft.value.background.kind = kind;
  if (kind === 'solid' && !draft.value.background.solidColor) {
    draft.value.background.solidColor = dynamicPalette.value?.solidColor || '#15171D';
  }
}

function selectTheme(key: PosterThemeKey) {
  pushHistory();
  draft.value.background.kind = 'preset';
  draft.value.theme = key;
}

function selectSolidBg(hex: string) {
  pushHistory();
  draft.value.background.kind = 'solid';
  draft.value.background.solidColor = hex;
}

function setFilter(key: PosterFilterKey) {
  pushHistory();
  draft.value.filter = key;
}

function toggleDepthEffect() {
  pushHistory();
  draft.value.depthEffect = !draft.value.depthEffect;
}

function toggleEffectFlag(flag: 'grain' | 'glow' | 'shadow') {
  pushHistory();
  draft.value.effects[flag] = !draft.value.effects[flag];
}

function selectPhotoAsset(assetId: string | null) {
  pushHistory();
  draft.value.subject.assetId = assetId;
  uploadError.value = null;
}

function nudgeCrop(dx: number, dy: number) {
  pushHistory();
  draft.value.subject.x = Math.min(1, Math.max(0, Number((draft.value.subject.x + dx).toFixed(2))));
  draft.value.subject.y = Math.min(1, Math.max(0, Number((draft.value.subject.y + dy).toFixed(2))));
}

function resetCrop() {
  pushHistory();
  draft.value.subject.x = 0.54;
  draft.value.subject.y = 0.34;
  draft.value.subject.zoom = 1.04;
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

async function handleFileUpload(ev: Event) {
  uploadError.value = null;
  uploadNotice.value = null;
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0];
  input.value = '';
  if (!file) return;

  if (!['image/jpeg', 'image/png', 'image/webp'].includes(file.type)) {
    uploadError.value = 'Format foto harus JPG, PNG, atau WebP. Foto lama tetap dipertahankan.';
    return;
  }
  if (file.size > 5 * 1024 * 1024) {
    uploadError.value = 'Ukuran berkas melebihi 5 MB. Pilih foto lain yang lebih ringan.';
    return;
  }

  uploadLoading.value = true;
  try {
    const formData = new FormData();
    formData.append('photo', file);
    const headers: Record<string, string> = { Accept: 'application/json' };
    const xsrf = readXsrfToken();
    if (xsrf) {
      headers['X-XSRF-TOKEN'] = xsrf;
    }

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
        hasCutout: boolean;
        notice?: string;
      };
      pushHistory();
      const created = registerUploadedCutoutMedia(ownerId.value, {
        id: payload.id,
        title: file.name || 'Foto poster',
        originalUrl: payload.originalUrl,
        cutoutUrl: payload.cutoutUrl,
      });
      draft.value.subject.assetId = created.id;
      draft.value.subject.x = 0.5;
      draft.value.subject.y = 0.34;
      draft.value.subject.zoom = 1.04;
      uploadNotice.value = payload.notice ?? 'Foto berhasil diproses.';
      return;
    }
  } catch {
    // Fall back to local preview registration
  } finally {
    uploadLoading.value = false;
  }

  pushHistory();
  const localCreated = registerSessionLocalMedia(ownerId.value, file);
  draft.value.subject.assetId = localCreated.id;
  uploadNotice.value =
    'Pemisah latar belakang server sedang tidak aktif. Foto dimuat sebagai potret lokal sesi ini.';
}

function setTypeStyle(style: PosterTypeStyle) {
  pushHistory();
  draft.value.typeStyle = style;
}

function toggleSticker(key: PosterStickerKey) {
  const existingIdx = draft.value.stickers.findIndex((s) => s.key === key);
  pushHistory();
  if (existingIdx >= 0) {
    draft.value.stickers.splice(existingIdx, 1);
    selectedStickerIdx.value = 0;
    return;
  }
  if (draft.value.stickers.length >= 2) {
    draft.value.stickers.shift();
  }
  draft.value.stickers.push({
    key,
    x: draft.value.stickers.length === 0 ? 0.16 : 0.84,
    y: draft.value.stickers.length === 0 ? 0.54 : 0.34,
    scale: 0.92,
    rotation: draft.value.stickers.length === 0 ? -10 : 8,
  });
  selectedStickerIdx.value = draft.value.stickers.length - 1;
}

function moveSelectedSticker(dx: number, dy: number) {
  const st = draft.value.stickers[selectedStickerIdx.value];
  if (!st) return;
  pushHistory();
  st.x = Math.min(0.86, Math.max(0.14, Number((st.x + dx).toFixed(2))));
  st.y = Math.min(0.76, Math.max(0.16, Number((st.y + dy).toFixed(2))));
}

function removeSelectedSticker() {
  if (!draft.value.stickers[selectedStickerIdx.value]) return;
  pushHistory();
  draft.value.stickers.splice(selectedStickerIdx.value, 1);
  selectedStickerIdx.value = 0;
}

function undoDraft() {
  const prev = undoStack.value.pop();
  if (!prev) return;
  redoStack.value.push(cloneConfig(draft.value));
  draft.value = prev;
}

function redoDraft() {
  const next = redoStack.value.pop();
  if (!next) return;
  undoStack.value.push(cloneConfig(draft.value));
  draft.value = next;
}

function resetAllToSaved() {
  pushHistory();
  draft.value = cloneConfig(savedSnapshot.value);
}

function startPortraitPan(ev: PointerEvent) {
  if (draggingStickerIdx >= 0) return;
  pushHistory();
  isPanningSubject = true;
  panStartX = ev.clientX;
  panStartY = ev.clientY;
  panBaseX = draft.value.subject.x;
  panBaseY = draft.value.subject.y;
  previewBoxEl.value?.setPointerCapture(ev.pointerId);
}

function onStageMove(ev: PointerEvent) {
  const box = previewBoxEl.value;
  if (!box) return;
  const rect = box.getBoundingClientRect();

  if (draggingStickerIdx >= 0) {
    const st = draft.value.stickers[draggingStickerIdx];
    if (!st) return;
    const nx = (ev.clientX - rect.left) / rect.width;
    const ny = (ev.clientY - rect.top) / rect.height;
    st.x = Math.min(0.86, Math.max(0.14, Number(nx.toFixed(2))));
    st.y = Math.min(0.76, Math.max(0.16, Number(ny.toFixed(2))));
    return;
  }

  if (isPanningSubject) {
    const dx = (ev.clientX - panStartX) / Math.max(120, rect.width);
    const dy = (ev.clientY - panStartY) / Math.max(120, rect.height);
    draft.value.subject.x = Math.min(1, Math.max(0, Number((panBaseX - dx).toFixed(2))));
    draft.value.subject.y = Math.min(1, Math.max(0, Number((panBaseY - dy).toFixed(2))));
  }
}

function stopPointers() {
  isPanningSubject = false;
  draggingStickerIdx = -1;
}

function startStickerDrag(idx: number, ev: PointerEvent) {
  selectedStickerIdx.value = idx;
  pushHistory();
  draggingStickerIdx = idx;
  previewBoxEl.value?.setPointerCapture(ev.pointerId);
}

function requestCancel() {
  if (isDirty.value) {
    discardModalOpen.value = true;
    return;
  }
  router.visit(returnPath.value);
}

function confirmDiscard() {
  discardModalOpen.value = false;
  router.visit(returnPath.value);
}

function submitSave(forceOverwrite = false) {
  saveError.value = null;
  const result = savePosterConfig(
    draft.value,
    forceOverwrite ? undefined : savedSnapshot.value.revision,
  );
  if (!result.ok) {
    if (result.conflict) {
      conflictModalOpen.value = true;
    } else {
      saveError.value = result.message;
    }
    return;
  }
  savedSnapshot.value = result.saved;
  conflictModalOpen.value = false;
  setLastProfileSaveNotice('Poster pelari tersimpan.');
  router.visit(returnPath.value);
}

onBeforeUnmount(() => {
  stopPointers();
});
</script>

<template>
  <div class="appearance-editor" :class="{ 'is-light-preview': previewSurfaceMode === 'light' }">
    <header class="editor-topbar">
      <button type="button" class="top-action" @click="requestCancel">Batal</button>
      <h1 class="editor-title" data-page-heading tabindex="-1">Poster pelari</h1>
      <button type="button" class="top-action is-save" @click="submitSave(false)">Simpan</button>
    </header>

    <div class="editor-workspace">
      <div class="preview-pane">
        <div class="preview-mode-bar">
          <div class="undo-group">
            <button
              type="button"
              class="mini-icon-btn"
              aria-label="Urungkan perubahan"
              :disabled="undoStack.length === 0"
              @click="undoDraft"
            >
              <AppIcon name="undo" :size="17" />
            </button>
            <button
              type="button"
              class="mini-icon-btn"
              aria-label="Ulangi perubahan"
              :disabled="redoStack.length === 0"
              @click="redoDraft"
            >
              <AppIcon name="redo" :size="17" />
            </button>
            <button
              type="button"
              class="mini-text-btn"
              :disabled="!isDirty"
              @click="resetAllToSaved"
            >
              Reset
            </button>
          </div>

          <button
            type="button"
            class="mini-text-btn"
            @click="previewSurfaceMode = previewSurfaceMode === 'dark' ? 'light' : 'dark'"
          >
            {{ previewSurfaceMode === 'dark' ? 'Pratinjau terang' : 'Pratinjau gelap' }}
          </button>
        </div>

        <div ref="previewBoxEl" class="canvas-poster-frame">
          <RunnerPosterStage
            :poster="draft"
            :identity="context.identity"
            :media="activeSubject"
            :dynamic-palette="dynamicPalette"
            :surface-mode="previewSurfaceMode"
            :interactive="true"
            :selected-sticker-idx="selectedStickerIdx"
            @stage-pointerdown="startPortraitPan"
            @stage-pointermove="onStageMove"
            @stage-pointerup="stopPointers"
            @sticker-pointerdown="startStickerDrag"
            @sticker-select="(idx) => { selectedStickerIdx = idx; activeToolTab = 'stickers'; }"
          >
            <template #bottom>
              <div class="preview-bottom-meta" :class="{ 'is-light': previewSurfaceMode === 'light' }">
                <div class="preview-fullname">{{ context.identity.displayName }}</div>
                <div class="preview-subline">
                  {{ context.identity.runningType }} &middot; {{ context.identity.city }} &middot; {{ context.identity.favoriteCategory }}
                </div>
              </div>
            </template>
          </RunnerPosterStage>
        </div>
      </div>

      <section class="tools-pane" aria-label="Alat kustomisasi poster">
        <div class="tool-tabs" role="tablist">
          <button
            type="button"
            role="tab"
            class="tool-tab"
            :aria-selected="activeToolTab === 'theme'"
            @click="activeToolTab = 'theme'"
          >
            Latar &amp; Warna
          </button>
          <button
            type="button"
            role="tab"
            class="tool-tab"
            :aria-selected="activeToolTab === 'effects'"
            @click="activeToolTab = 'effects'"
          >
            Filter &amp; Efek
          </button>
          <button
            type="button"
            role="tab"
            class="tool-tab"
            :aria-selected="activeToolTab === 'photo'"
            @click="activeToolTab = 'photo'"
          >
            Foto &amp; Posisi
          </button>
          <button
            type="button"
            role="tab"
            class="tool-tab"
            :aria-selected="activeToolTab === 'type'"
            @click="activeToolTab = 'type'"
          >
            Tipografi
          </button>
          <button
            type="button"
            role="tab"
            class="tool-tab"
            :aria-selected="activeToolTab === 'stickers'"
            @click="activeToolTab = 'stickers'"
          >
            Stiker &amp; Gerak
          </button>
        </div>

        <p v-if="saveError" class="tool-error" role="alert">{{ saveError }}</p>

        <!-- Tab 1: Latar & Warna -->
        <div v-if="activeToolTab === 'theme'" class="tool-panel">
          <div class="choice-row">
            <button
              v-for="mode in bgKindChoices"
              :key="mode.key"
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.background.kind === mode.key }"
              @click="setBackgroundKind(mode.key)"
            >
              {{ mode.label }}
            </button>
          </div>

          <div v-if="draft.background.kind === 'photo'" class="toggle-card">
            <div>
              <div class="toggle-title">Blur halus latar belakang</div>
              <div class="meta-text">Pisahkan subjek lebih tajam dari latar foto asli</div>
            </div>
            <button
              type="button"
              class="switch-btn"
              :class="{ 'is-on': Boolean(draft.background.blur) }"
              :aria-pressed="Boolean(draft.background.blur)"
              @click="pushHistory(); draft.background.blur = !draft.background.blur"
            >
              {{ draft.background.blur ? 'Aktif' : 'Mati' }}
            </button>
          </div>

          <div v-if="draft.background.kind === 'dynamic' && dynamicPalette" class="dynamic-palette-box">
            <span class="meta-text">Palet otomatis dari foto aktif:</span>
            <div class="swatch-pair">
              <span class="swatch-chip" :style="{ background: dynamicPalette.topColor }"></span>
              <span class="swatch-chip" :style="{ background: dynamicPalette.bottomColor }"></span>
              <span class="swatch-chip" :style="{ background: dynamicPalette.accentColor }"></span>
            </div>
          </div>

          <div class="preset-grid">
            <button
              v-for="item in Object.values(POSTER_THEMES)"
              :key="item.key"
              type="button"
              class="preset-card"
              :class="{ 'is-active': draft.background.kind === 'preset' && draft.theme === item.key }"
              @click="selectTheme(item.key)"
            >
              <span
                class="preset-swatch"
                :style="{ background: `linear-gradient(150deg, ${item.topColor}, ${item.bottomColor})` }"
              ></span>
              <span class="preset-name">{{ item.label }}</span>
            </button>
          </div>

          <div class="solid-row">
            <span class="meta-text">Warna solid:</span>
            <button
              v-if="dynamicPalette"
              type="button"
              class="solid-dot"
              :style="{ background: dynamicPalette.solidColor }"
              aria-label="Pilih warna solid dari foto"
              @click="selectSolidBg(dynamicPalette.solidColor)"
            ></button>
            <button
              v-for="hex in ['#15171D', '#1554F5', '#931933', '#195946']"
              :key="hex"
              type="button"
              class="solid-dot"
              :style="{ background: hex }"
              :aria-label="`Pilih warna solid ${hex}`"
              @click="selectSolidBg(hex)"
            ></button>
          </div>
        </div>

        <!-- Tab 2: Filter & Efek -->
        <div v-else-if="activeToolTab === 'effects'" class="tool-panel">
          <div class="toggle-card">
            <div>
              <div class="toggle-title">Efek kedalaman (Depth Effect)</div>
              <div class="meta-text">Subjek melangkah ke depan menutupi sebagian huruf nama</div>
            </div>
            <button
              type="button"
              class="switch-btn"
              :class="{ 'is-on': draft.depthEffect }"
              :aria-pressed="draft.depthEffect"
              @click="toggleDepthEffect"
            >
              {{ draft.depthEffect ? 'Aktif' : 'Mati' }}
            </button>
          </div>

          <div class="field-label">Filter warna poster</div>
          <div class="choice-row">
            <button
              v-for="flt in POSTER_FILTERS"
              :key="flt.key"
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.filter === flt.key }"
              @click="setFilter(flt.key)"
            >
              {{ flt.label }}
            </button>
          </div>

          <div class="effects-grid">
            <button
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.effects.grain }"
              :aria-pressed="draft.effects.grain"
              @click="toggleEffectFlag('grain')"
            >
              Grain film
            </button>
            <button
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.effects.shadow }"
              :aria-pressed="draft.effects.shadow"
              @click="toggleEffectFlag('shadow')"
            >
              Bayangan subjek
            </button>
            <button
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.effects.glow }"
              :aria-pressed="draft.effects.glow"
              @click="toggleEffectFlag('glow')"
            >
              Glow atmosfer
            </button>
          </div>
        </div>

        <!-- Tab 3: Foto & Posisi -->
        <div v-else-if="activeToolTab === 'photo'" class="tool-panel">
          <div class="media-picker-row">
            <button
              type="button"
              class="media-thumb"
              :class="{ 'is-active': !draft.subject.assetId }"
              @click="selectPhotoAsset(null)"
            >
              <span class="meta-text">Tanpa foto</span>
            </button>

            <button
              v-for="item in mediaList"
              :key="item.id"
              type="button"
              class="media-thumb"
              :class="{ 'is-active': draft.subject.assetId === item.id }"
              @click="selectPhotoAsset(item.id)"
            >
              <img :src="item.url" :alt="item.title" />
              <span v-if="item.cutoutUrl" class="cutout-badge">Cutout</span>
            </button>

            <button
              type="button"
              class="media-thumb is-upload"
              :disabled="uploadLoading"
              @click="fileInputEl?.click()"
            >
              <AppIcon name="upload" :size="18" />
              <span>{{ uploadLoading ? 'Proses...' : 'Unggah' }}</span>
            </button>
          </div>

          <input
            ref="fileInputEl"
            type="file"
            accept="image/jpeg,image/png,image/webp"
            class="hidden-file"
            @change="handleFileUpload"
          />

          <p v-if="uploadLoading" class="meta-text" role="status">
            Memisahkan latar belakang sekali dan menyimpan aset transparan...
          </p>
          <p v-if="uploadError" class="tool-error" role="alert">{{ uploadError }}</p>
          <p v-if="uploadNotice" class="meta-text">{{ uploadNotice }}</p>

          <div v-if="draft.subject.assetId" class="crop-controls">
            <label class="slider-row">
              <span class="meta-text">Zoom subjek ({{ draft.subject.zoom.toFixed(2) }}x)</span>
              <input
                v-model.number="draft.subject.zoom"
                type="range"
                min="0.85"
                max="2.2"
                step="0.04"
              />
            </label>

            <div class="nudge-row">
              <span class="meta-text">Geser posisi:</span>
              <button type="button" class="mini-text-btn" @click="nudgeCrop(-0.05, 0)">Kiri</button>
              <button type="button" class="mini-text-btn" @click="nudgeCrop(0.05, 0)">Kanan</button>
              <button type="button" class="mini-text-btn" @click="nudgeCrop(0, -0.05)">Naik</button>
              <button type="button" class="mini-text-btn" @click="nudgeCrop(0, 0.05)">Turun</button>
              <button type="button" class="mini-text-btn" @click="resetCrop">Reset crop</button>
            </div>
          </div>
        </div>

        <!-- Tab 4: Tipografi -->
        <div v-else-if="activeToolTab === 'type'" class="tool-panel">
          <label class="slider-row">
            <span class="meta-text">Nama display di belakang subjek</span>
            <input
              v-model="draft.headlineText"
              type="text"
              maxlength="20"
              placeholder="OKTAVIAN"
              class="text-input-field"
            />
          </label>

          <div class="choice-row">
            <button
              v-for="item in fontChoices"
              :key="item.key"
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.typeStyle === item.key }"
              @click="setTypeStyle(item.key)"
            >
              {{ item.label }}
            </button>
          </div>

          <label class="slider-row">
            <span class="meta-text">Tinggi letak nama ({{ Math.round(draft.headlineY * 100) }}%)</span>
            <input
              v-model.number="draft.headlineY"
              type="range"
              min="0.1"
              max="0.38"
              step="0.01"
            />
          </label>
        </div>

        <!-- Tab 5: Stiker & Gerak -->
        <div v-else class="tool-panel">
          <p class="meta-text">Pilih maksimal 2 stiker. Seret langsung di pratinjau atau atur dengan tombol di bawah.</p>
          <div class="choice-row">
            <button
              v-for="st in stickerChoices"
              :key="st.key"
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.stickers.some((s) => s.key === st.key) }"
              @click="toggleSticker(st.key)"
            >
              <StickerGraphic :kind="st.key" :size="20" />
              <span>{{ st.label }}</span>
            </button>
          </div>

          <div v-if="draft.stickers[selectedStickerIdx]" class="crop-controls">
            <div class="nudge-row">
              <span class="meta-text">Stiker terpilih:</span>
              <button type="button" class="mini-text-btn" @click="moveSelectedSticker(-0.05, 0)">Kiri</button>
              <button type="button" class="mini-text-btn" @click="moveSelectedSticker(0.05, 0)">Kanan</button>
              <button type="button" class="mini-text-btn" @click="moveSelectedSticker(0, -0.05)">Naik</button>
              <button type="button" class="mini-text-btn" @click="moveSelectedSticker(0, 0.05)">Turun</button>
              <button type="button" class="mini-text-btn is-danger" @click="removeSelectedSticker">Hapus</button>
            </div>
          </div>

          <div class="choice-row">
            <button
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.motion === 'subtle' }"
              @click="pushHistory(); draft.motion = 'subtle'"
            >
              Parallax GSAP
            </button>
            <button
              type="button"
              class="choice-pill"
              :class="{ 'is-active': draft.motion === 'static' }"
              @click="pushHistory(); draft.motion = 'static'"
            >
              Statis
            </button>
          </div>
        </div>
      </section>
    </div>

    <ShellModal
      :open="discardModalOpen"
      title="Buang perubahan tampilan?"
      @close="discardModalOpen = false"
    >
      <div class="modal-stack">
        <p class="meta-text">Perubahan draf yang belum disimpan akan dikembalikan ke versi sebelumnya.</p>
        <div class="modal-actions">
          <button type="button" class="btn-secondary" @click="discardModalOpen = false">
            Lanjut edit
          </button>
          <button type="button" class="btn-primary" @click="confirmDiscard">
            Buang perubahan
          </button>
        </div>
      </div>
    </ShellModal>

    <ShellModal
      :open="conflictModalOpen"
      title="Versi tampilan diperbarui"
      @close="conflictModalOpen = false"
    >
      <div class="modal-stack">
        <p class="meta-text">Draf tersimpan di tab atau sesi lain sudah berubah. Pilih muat ulang versi terbaru atau timpa dengan draf ini.</p>
        <div class="modal-actions">
          <button type="button" class="btn-secondary" @click="resetAllToSaved(); conflictModalOpen = false">
            Muat versi terbaru
          </button>
          <button type="button" class="btn-primary" @click="submitSave(true)">
            Timpa dengan draf ini
          </button>
        </div>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.appearance-editor {
  min-height: 100dvh;
  background: var(--canvas);
  color: var(--ink);
  display: flex;
  flex-direction: column;
}

.editor-topbar {
  position: sticky;
  top: 0;
  z-index: 20;
  display: grid;
  grid-template-columns: 76px minmax(0, 1fr) 76px;
  align-items: center;
  min-height: 56px;
  padding: var(--safe-top) var(--gutter) 0;
  background: rgba(9, 9, 12, 0.92);
  border-bottom: 1px solid var(--border);
}

.editor-title {
  margin: 0;
  text-align: center;
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 700;
}

.top-action {
  min-height: 44px;
  background: none;
  border: none;
  color: var(--ink);
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
}

.top-action.is-save {
  color: var(--accent);
  font-weight: 700;
}

.editor-workspace {
  flex: 1;
  max-width: 1040px;
  width: 100%;
  margin: 0 auto;
  padding: 14px var(--gutter) 32px;
  display: grid;
  gap: 20px;
  grid-template-columns: minmax(0, 1fr);
}

@media (min-width: 880px) {
  .editor-workspace {
    grid-template-columns: minmax(320px, 390px) minmax(0, 1fr);
    align-items: start;
  }
}

.preview-pane {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.preview-mode-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.undo-group {
  display: flex;
  align-items: center;
  gap: 6px;
}

.mini-icon-btn,
.mini-text-btn {
  min-height: 36px;
  padding: 0 10px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
}

.mini-icon-btn:disabled,
.mini-text-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

.mini-text-btn.is-danger {
  color: var(--danger);
}

.canvas-poster-frame {
  width: min(100%, 340px);
  margin-inline: auto;
  aspect-ratio: 9 / 14;
  min-height: 410px;
  border-radius: 28px;
  overflow: hidden;
  border: 1px solid var(--border-strong);
}

.preview-bottom-meta {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 2px;
  padding-top: 170px;
  color: #fafafc;
}

.preview-bottom-meta.is-light {
  color: #14151a;
}

.preview-fullname {
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
  letter-spacing: -0.02em;
}

.preview-subline {
  font-size: 12px;
  opacity: 0.78;
}

.tools-pane {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.tool-tabs {
  display: flex;
  gap: 4px;
  overflow-x: auto;
  scrollbar-width: none;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--border);
}

.tool-tab {
  flex-shrink: 0;
  min-height: 44px;
  padding: 0 11px;
  border: none;
  background: none;
  color: var(--muted);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
}

.tool-tab[aria-selected='true'] {
  color: var(--ink);
  border-bottom: 2px solid var(--accent);
}

.tool-panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.toggle-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 14px;
  border-radius: 16px;
  background: var(--surface);
  border: 1px solid var(--border);
}

.toggle-title {
  font-size: 14px;
  font-weight: 700;
}

.switch-btn {
  min-height: 36px;
  min-width: 68px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--raised);
  color: var(--muted);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
}

.switch-btn.is-on {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--on-accent);
}

.dynamic-palette-box {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding: 10px 14px;
  border-radius: 14px;
  background: var(--surface);
  border: 1px solid var(--border);
}

.swatch-pair {
  display: flex;
  gap: 6px;
}

.swatch-chip {
  width: 24px;
  height: 24px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.24);
}

.field-label {
  font-size: 13px;
  font-weight: 700;
  color: var(--muted);
}

.text-input-field {
  min-height: 46px;
  padding: 0 14px;
  border-radius: 14px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 16px;
  font-weight: 700;
}

.preset-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
}

.preset-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 8px;
  border-radius: 16px;
  border: 1px solid var(--border);
  background: var(--surface);
  color: var(--ink);
  cursor: pointer;
}

.preset-card.is-active {
  border-color: var(--accent);
}

.preset-swatch {
  width: 100%;
  height: 40px;
  border-radius: 10px;
}

.preset-name {
  font-size: 12px;
  font-weight: 600;
}

.solid-row {
  display: flex;
  align-items: center;
  gap: 10px;
}

.solid-dot {
  width: 34px;
  height: 34px;
  border-radius: 999px;
  border: 2px solid rgba(255, 255, 255, 0.25);
  cursor: pointer;
}

.media-picker-row {
  display: flex;
  gap: 10px;
  overflow-x: auto;
  padding-bottom: 4px;
}

.media-thumb {
  position: relative;
  flex-shrink: 0;
  width: 72px;
  height: 92px;
  border-radius: 14px;
  overflow: hidden;
  border: 2px solid var(--border);
  background: var(--surface);
  color: var(--ink);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  padding: 0;
  font-size: 11px;
  cursor: pointer;
}

.media-thumb.is-active {
  border-color: var(--accent);
}

.media-thumb img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cutout-badge {
  position: absolute;
  bottom: 4px;
  left: 4px;
  right: 4px;
  padding: 2px 4px;
  border-radius: 6px;
  background: rgba(9, 9, 12, 0.86);
  color: #70e6ac;
  font-size: 10px;
  font-weight: 700;
  text-align: center;
}

.hidden-file {
  display: none;
}

.crop-controls {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.slider-row {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.nudge-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.choice-row,
.effects-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.choice-pill {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
}

.choice-pill.is-active {
  border-color: var(--accent);
  background: rgba(255, 83, 101, 0.14);
}

.tool-error {
  margin: 0;
  padding: 10px 14px;
  border-radius: 14px;
  background: var(--danger-bg);
  color: var(--danger);
  font-size: 13px;
}

.modal-stack {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.modal-stack p {
  margin: 0;
}

.modal-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}
</style>
