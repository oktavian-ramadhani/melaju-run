<script setup lang="ts">
import { computed, ref } from 'vue';
import { router, useForm } from '@inertiajs/vue3';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';

const props = defineProps<{
  cities: string[];
  profile: {
    displayName: string;
    city: string;
    phone: string;
    runningType: string;
    favoriteDistance: string;
    runnerBio: string;
    avatarUrl: string | null;
    initials: string;
  };
}>();

const avatarPreview = ref<string | null>(props.profile.avatarUrl);
const leaveGuardOpen = ref(false);

const runningTypePresets = ['Road Runner', 'Pace Runner', 'Trail Runner', 'Fun Runner'];
const distancePresets = ['3K', '5K', '10K', '21K', '42K'];

const form = useForm({
  display_name: props.profile.displayName || '',
  city: props.profile.city || '',
  phone: props.profile.phone || '',
  running_type: props.profile.runningType ?? '',
  favorite_distance: props.profile.favoriteDistance ?? '',
  runner_bio: props.profile.runnerBio ?? '',
  avatar: null as File | null,
});

const liveIdentityMeta = computed(() =>
  [form.running_type.trim(), form.city.trim(), form.favorite_distance.trim()]
    .filter(Boolean)
    .join(' \u00B7 '),
);

const isDirty = computed(
  () =>
    form.display_name !== (props.profile.displayName || '') ||
    form.city !== (props.profile.city || '') ||
    form.phone !== (props.profile.phone || '') ||
    form.running_type !== (props.profile.runningType ?? '') ||
    form.favorite_distance !== (props.profile.favoriteDistance ?? '') ||
    form.runner_bio !== (props.profile.runnerBio ?? '') ||
    form.avatar !== null,
);

function onPickAvatar(ev: Event) {
  const input = ev.target as HTMLInputElement;
  const file = input.files?.[0] ?? null;
  if (!file) return;
  form.avatar = file;
  const reader = new FileReader();
  reader.onload = () => {
    if (typeof reader.result === 'string') {
      avatarPreview.value = reader.result;
    }
  };
  reader.readAsDataURL(file);
}

function submitSave() {
  leaveGuardOpen.value = false;
  form.post('/profil/edit', {
    forceFormData: true,
    preserveScroll: true,
  });
}

function handleBack() {
  if (isDirty.value) {
    leaveGuardOpen.value = true;
    return;
  }
  router.visit('/profil');
}

function discardAndLeave() {
  leaveGuardOpen.value = false;
  router.visit('/profil');
}
</script>

<template>
  <div class="edit-page">
    <header class="edit-topbar">
      <button type="button" class="icon-btn" aria-label="Kembali ke profil" @click="handleBack">
        <AppIcon name="back" :size="20" />
      </button>
      <h1 class="top-title" data-page-heading tabindex="-1">Edit profil</h1>
      <span class="top-spacer"></span>
    </header>

    <form class="edit-form" @submit.prevent="submitSave">
      <div class="avatar-section surface-card">
        <div class="avatar-circle">
          <img
            v-if="avatarPreview"
            :src="avatarPreview"
            :alt="form.display_name || 'Foto profil'"
            class="avatar-img"
          />
          <span v-else class="avatar-initials">{{ profile.initials }}</span>
        </div>

        <label class="btn-secondary upload-btn">
          <span>Ganti foto profil</span>
          <input
            type="file"
            accept="image/png,image/jpeg,image/webp"
            class="sr-input"
            @change="onPickAvatar"
          />
        </label>
        <p class="helper-text">JPG, PNG, atau WebP maksimal 2 MB. Pratinjau tampil sebelum disimpan.</p>
        <span v-if="form.errors.avatar" class="field-error">{{ form.errors.avatar }}</span>
      </div>

      <div class="surface-card form-card">
        <div class="identity-preview-strip" aria-label="Pratinjau teks di poster profil">
          <span class="preview-kicker">PRATINJAU DI POSTER PROFIL</span>
          <strong class="preview-name">{{ form.display_name.trim() || 'Nama pelari' }}</strong>
          <span v-if="liveIdentityMeta" class="preview-meta">{{ liveIdentityMeta }}</span>
          <span v-if="form.runner_bio.trim()" class="preview-bio">{{ form.runner_bio.trim() }}</span>
        </div>

        <div class="field-group">
          <label for="display-name" class="field-label">Nama tampilan</label>
          <input
            id="display-name"
            v-model="form.display_name"
            type="text"
            class="field-input"
            required
          />
          <span v-if="form.errors.display_name" class="field-error">{{
            form.errors.display_name
          }}</span>
        </div>

        <div class="field-group">
          <label for="runner-type" class="field-label">Tipe pelari</label>
          <input
            id="runner-type"
            v-model="form.running_type"
            type="text"
            maxlength="40"
            class="field-input"
            placeholder="Contoh: Road Runner atau Pace Runner"
          />
          <div class="preset-chip-row" aria-label="Pilihan cepat tipe pelari">
            <button
              v-for="preset in runningTypePresets"
              :key="preset"
              type="button"
              class="preset-chip"
              :class="{ 'is-active': form.running_type.trim() === preset }"
              @click="form.running_type = preset"
            >
              {{ preset }}
            </button>
          </div>
          <span v-if="form.errors.running_type" class="field-error">{{
            form.errors.running_type
          }}</span>
        </div>

        <div class="field-row-split">
          <div class="field-group">
            <label for="runner-city" class="field-label">Kota domisili lari</label>
            <input
              id="runner-city"
              v-model="form.city"
              list="melaju-cities"
              type="text"
              class="field-input"
              placeholder="Contoh: Surakarta"
            />
            <datalist id="melaju-cities">
              <option v-for="c in cities" :key="c" :value="c" />
            </datalist>
          </div>

          <div class="field-group">
            <label for="runner-distance" class="field-label">Jarak favorit</label>
            <input
              id="runner-distance"
              v-model="form.favorite_distance"
              type="text"
              maxlength="20"
              class="field-input"
              placeholder="Contoh: 5K"
            />
          </div>
        </div>

        <div class="preset-chip-row" aria-label="Pilihan cepat jarak favorit">
          <button
            v-for="dist in distancePresets"
            :key="dist"
            type="button"
            class="preset-chip"
            :class="{ 'is-active': form.favorite_distance.trim().toUpperCase() === dist }"
            @click="form.favorite_distance = dist"
          >
            {{ dist }}
          </button>
        </div>
        <span v-if="form.errors.favorite_distance" class="field-error">{{
          form.errors.favorite_distance
        }}</span>

        <div class="field-group">
          <div class="field-label-row">
            <label for="runner-bio" class="field-label">Bio / tagline pelari</label>
            <span class="char-counter tabular-nums">{{ form.runner_bio.length }}/140</span>
          </div>
          <textarea
            id="runner-bio"
            v-model="form.runner_bio"
            rows="2"
            maxlength="140"
            class="field-input field-textarea"
            placeholder="Contoh: Pace boleh 11:11, dokumentasi harus cinematic."
          ></textarea>
          <p class="helper-text">
            Tampil di bawah namamu pada poster profil. Kosongkan jika ingin disembunyikan.
          </p>
          <span v-if="form.errors.runner_bio" class="field-error">{{
            form.errors.runner_bio
          }}</span>
        </div>
      </div>

      <div class="surface-card form-card">
        <div class="field-group">
          <label for="runner-phone" class="field-label">Nomor WhatsApp (untuk isian otomatis checkout)</label>
          <input
            id="runner-phone"
            v-model="form.phone"
            type="tel"
            class="field-input"
            inputmode="tel"
            placeholder="0812..."
          />
        </div>

        <p class="notice-text">
          Perubahan profil memperbarui identitas tampilan akun dan poster,
          tanpa mengubah nama atau BIB pada tiket yang sudah terbit.
        </p>
      </div>

      <button
        type="submit"
        class="btn-primary submit-btn"
        :disabled="!isDirty || form.processing"
      >
        {{ form.processing ? 'Menyimpan perubahan...' : 'Simpan perubahan' }}
      </button>
    </form>

    <ShellModal
      :open="leaveGuardOpen"
      title="Perubahan belum disimpan"
      @close="leaveGuardOpen = false"
    >
      <div class="guard-body">
        <p class="guard-copy">
          Kamu mengubah data profil yang belum disimpan. Simpan perubahan sebelum keluar halaman ini?
        </p>
        <div class="guard-actions">
          <button type="button" class="btn-primary" @click="submitSave">Simpan</button>
          <button type="button" class="btn-secondary" @click="discardAndLeave">
            Buang perubahan
          </button>
          <button type="button" class="btn-ghost" @click="leaveGuardOpen = false">
            Kembali mengedit
          </button>
        </div>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.edit-page {
  max-width: 640px;
  margin: 0 auto;
  padding: 16px var(--gutter) 40px;
  display: flex;
  flex-direction: column;
  gap: 18px;
}

.edit-topbar {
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

.edit-form {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.avatar-section {
  padding: 20px;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 12px;
}

.avatar-circle {
  width: 88px;
  height: 88px;
  border-radius: 50%;
  background: var(--raised);
  border: 2px solid var(--border-strong);
  overflow: hidden;
  display: grid;
  place-items: center;
}

.avatar-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.avatar-initials {
  font-family: var(--font-display);
  font-size: 26px;
  font-weight: 800;
}

.upload-btn {
  position: relative;
  overflow: hidden;
}

.sr-input {
  position: absolute;
  inset: 0;
  opacity: 0;
  cursor: pointer;
}

.form-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.identity-preview-strip {
  padding: 14px;
  border-radius: 16px;
  background: #121217;
  border: 1px solid var(--border);
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 4px;
}

.preview-kicker {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.1em;
  color: var(--accent);
  margin-bottom: 2px;
}

.preview-name {
  font-family: var(--font-display);
  font-size: 18px;
  font-weight: 800;
  color: var(--ink);
}

.preview-meta {
  font-size: 13px;
  font-weight: 600;
  color: var(--muted);
}

.preview-bio {
  margin-top: 2px;
  font-size: 13px;
  line-height: 18px;
  color: rgba(250, 250, 252, 0.9);
  max-width: 34ch;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.char-counter {
  font-size: 12px;
  color: var(--muted);
}

.field-row-split {
  display: grid;
  grid-template-columns: 1fr;
  gap: 14px;
}

@media (min-width: 480px) {
  .field-row-split {
    grid-template-columns: 1.4fr 1fr;
  }
}

.field-textarea {
  min-height: 76px;
  padding-block: 12px;
  resize: vertical;
  line-height: 22px;
}

.preset-chip-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 2px;
}

.preset-chip {
  min-height: 36px;
  padding: 0 12px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--raised);
  color: var(--muted);
  font-size: 12px;
  font-weight: 700;
  cursor: pointer;
  transition: background-color 140ms ease, border-color 140ms ease, color 140ms ease;
}

.preset-chip:hover {
  color: var(--ink);
  border-color: var(--border-strong);
}

.preset-chip.is-active {
  background: var(--ink);
  color: var(--canvas);
  border-color: var(--ink);
}

.field-label {
  font-size: 14px;
  font-weight: 600;
}

.helper-text,
.notice-text {
  margin: 0;
  font-size: 13px;
  line-height: 19px;
  color: var(--muted);
}

.field-error {
  font-size: 13px;
  color: var(--danger);
}

.submit-btn {
  width: 100%;
}

.guard-body {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.guard-copy {
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 22px;
}

.guard-actions {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
</style>
