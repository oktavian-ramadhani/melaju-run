<script setup lang="ts">
import { computed, ref } from 'vue';
import { Head, router, useForm } from '@inertiajs/vue3';
import OpsLayout from '../layouts/OpsLayout.vue';
import AppIcon from '../components/AppIcon.vue';
import ShellModal from '../components/ShellModal.vue';

defineOptions({ layout: OpsLayout });

interface TableCountItem {
  name: string;
  rowCount: number;
}

interface SystemInventory {
  tables: TableCountItem[];
  totalDbRows: number;
  publicImagesCount: number;
  publicImagesBytes: number;
  publicImagesSizeLabel: string;
  storageFilesCount: number;
  storageFilesBytes: number;
  storageFilesSizeLabel: string;
}

interface BackupScope {
  includeDatabase: boolean;
  includePublicImages: boolean;
  includeStorageFiles: boolean;
}

interface SavedBackupItem {
  filename: string;
  sizeBytes: number;
  sizeLabel: string;
  createdAtTs: number;
  createdAtLabel: string;
  createdBy: string;
  note: string | null;
  scope: BackupScope;
  tableRows: number;
  fileCount: number;
  isSafetySnapshot: boolean;
}

const props = defineProps<{
  inventory: SystemInventory;
  backups: SavedBackupItem[];
  maxUploadMb: number;
  tablesIncluded: string[];
}>();

const createForm = useForm({
  include_database: true,
  include_public_images: true,
  include_storage_files: true,
  note: '',
});

const uploadForm = useForm<{
  archive: File | null;
  confirm_text: string;
  restore_database: boolean;
  restore_public_images: boolean;
  restore_storage_files: boolean;
  replace_existing_files: boolean;
}>({
  archive: null,
  confirm_text: '',
  restore_database: true,
  restore_public_images: true,
  restore_storage_files: true,
  replace_existing_files: false,
});

const restoreModalTarget = ref<SavedBackupItem | null>(null);
const deleteModalTarget = ref<SavedBackupItem | null>(null);
const deletingBackup = ref(false);

const savedRestoreForm = useForm({
  confirm_text: '',
  restore_database: true,
  restore_public_images: true,
  restore_storage_files: true,
  replace_existing_files: false,
});

const totalBackupSizeLabel = computed(() => {
  const totalBytes = props.backups.reduce((sum, item) => sum + item.sizeBytes, 0);
  if (totalBytes < 1024) return `${totalBytes} B`;
  if (totalBytes < 1024 * 1024) return `${(totalBytes / 1024).toFixed(1)} KB`;
  return `${(totalBytes / (1024 * 1024)).toFixed(2)} MB`;
});

const canCreateBackup = computed(
  () =>
    !createForm.processing &&
    (createForm.include_database ||
      createForm.include_public_images ||
      createForm.include_storage_files),
);

const uploadConfirmReady = computed(
  () =>
    !uploadForm.processing &&
    uploadForm.archive !== null &&
    (uploadForm.restore_database ||
      uploadForm.restore_public_images ||
      uploadForm.restore_storage_files) &&
    uploadForm.confirm_text.trim().toUpperCase() === 'RESTORE',
);

const savedRestoreReady = computed(
  () =>
    !savedRestoreForm.processing &&
    restoreModalTarget.value !== null &&
    (savedRestoreForm.restore_database ||
      savedRestoreForm.restore_public_images ||
      savedRestoreForm.restore_storage_files) &&
    savedRestoreForm.confirm_text.trim().toUpperCase() === 'RESTORE',
);

function submitCreateBackup() {
  if (!canCreateBackup.value) return;
  createForm.post('/cms/backups', {
    preserveScroll: true,
    onSuccess: () => {
      createForm.note = '';
    },
  });
}

function handleFileSelect(ev: Event) {
  const target = ev.target as HTMLInputElement;
  uploadForm.archive = target.files?.[0] ?? null;
}

function submitUploadRestore() {
  if (!uploadConfirmReady.value) return;
  uploadForm.post('/cms/backups/restore', {
    forceFormData: true,
    preserveScroll: true,
    onSuccess: () => {
      uploadForm.reset('archive', 'confirm_text');
    },
  });
}

function openRestoreModal(item: SavedBackupItem) {
  restoreModalTarget.value = item;
  savedRestoreForm.confirm_text = '';
  savedRestoreForm.restore_database = item.scope.includeDatabase;
  savedRestoreForm.restore_public_images = item.scope.includePublicImages;
  savedRestoreForm.restore_storage_files = item.scope.includeStorageFiles;
  savedRestoreForm.replace_existing_files = false;
}

function submitSavedRestore() {
  if (!restoreModalTarget.value || !savedRestoreReady.value) return;
  const filename = restoreModalTarget.value.filename;
  savedRestoreForm.post(`/cms/backups/${encodeURIComponent(filename)}/restore`, {
    preserveScroll: true,
    onSuccess: () => {
      restoreModalTarget.value = null;
      savedRestoreForm.confirm_text = '';
    },
  });
}

function confirmDeleteBackup() {
  if (!deleteModalTarget.value || deletingBackup.value) return;
  const filename = deleteModalTarget.value.filename;
  deletingBackup.value = true;
  router.delete(`/cms/backups/${encodeURIComponent(filename)}`, {
    preserveScroll: true,
    onFinish: () => {
      deletingBackup.value = false;
      deleteModalTarget.value = null;
    },
  });
}

function formatMb(bytes: number): string {
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}
</script>

<template>
  <Head title="CMS Backup &amp; Restore - melaju.run" />

  <div class="cms-backup-page">
    <header class="page-head">
      <div>
        <div class="eyebrow">CMS Operasional</div>
        <h1 class="display-title" data-page-heading tabindex="-1">Backup &amp; Restore Semua Data</h1>
        <p class="page-sub">
          Cadangkan seluruh database PostgreSQL, foto publik, dan berkas unggahan peserta ke arsip
          <code>.zip</code> terverifikasi checksum, atau pulihkan sistem kapan saja.
        </p>
      </div>
    </header>

    <section class="inventory-grid" aria-label="Inventaris data aktif">
      <div class="surface-card stat-box">
        <div class="stat-head">
          <AppIcon name="database" :size="18" />
          <span>Database</span>
        </div>
        <strong class="stat-num tabular-nums">{{ inventory.totalDbRows }} baris</strong>
        <span class="meta-text tabular-nums">{{ inventory.tables.length }} tabel domain</span>
      </div>

      <div class="surface-card stat-box">
        <div class="stat-head">
          <AppIcon name="explore" :size="18" />
          <span>Foto Publik</span>
        </div>
        <strong class="stat-num tabular-nums">{{ inventory.publicImagesCount }} file</strong>
        <span class="meta-text tabular-nums">{{ inventory.publicImagesSizeLabel }}</span>
      </div>

      <div class="surface-card stat-box">
        <div class="stat-head">
          <AppIcon name="shield" :size="18" />
          <span>File Storage</span>
        </div>
        <strong class="stat-num tabular-nums">{{ inventory.storageFilesCount }} file</strong>
        <span class="meta-text tabular-nums">{{ inventory.storageFilesSizeLabel }}</span>
      </div>

      <div class="surface-card stat-box">
        <div class="stat-head">
          <AppIcon name="download" :size="18" />
          <span>Arsip Server</span>
        </div>
        <strong class="stat-num tabular-nums">{{ backups.length }} arsip</strong>
        <span class="meta-text tabular-nums">{{ totalBackupSizeLabel }}</span>
      </div>
    </section>

    <section class="action-grid" aria-label="Aksi backup dan restore">
      <article class="surface-card panel-card">
        <h2 class="section-title">Buat Backup Baru</h2>
        <p class="meta-text">
          Arsip disimpan di <code>storage/app/private/backups/</code> dan dapat diunduh sebagai file
          <code>.zip</code>. Kredensial <code>.env</code> dikecualikan demi keamanan.
        </p>

        <form class="panel-form" @submit.prevent="submitCreateBackup">
          <label class="scope-check">
            <input v-model="createForm.include_database" type="checkbox" class="scope-input" />
            <span>
              <strong>Database lengkap ({{ tablesIncluded.length }} tabel)</strong>
              <small>Users, event, kategori kuota, tiket peserta, klaim, email outbox.</small>
            </span>
          </label>

          <label class="scope-check">
            <input v-model="createForm.include_public_images" type="checkbox" class="scope-input" />
            <span>
              <strong>Semua foto &amp; media publik</strong>
              <small>Seluruh file di <code>public/images/</code> (cover, logo, artwork) dan manifest.</small>
            </span>
          </label>

          <label class="scope-check">
            <input v-model="createForm.include_storage_files" type="checkbox" class="scope-input" />
            <span>
              <strong>Semua berkas unggahan (Storage)</strong>
              <small>Bukti pembayaran QRIS peserta dan avatar profil pengguna.</small>
            </span>
          </label>

          <div class="field-group">
            <label for="backup-note" class="field-label">Catatan backup (opsional)</label>
            <input
              id="backup-note"
              v-model="createForm.note"
              type="text"
              maxlength="120"
              class="field-input"
              placeholder="Contoh: Snapshot sebelum buka war tiket Solo 5K"
            />
          </div>

          <button type="submit" class="btn-primary full-btn" :disabled="!canCreateBackup">
            <AppIcon name="download" :size="18" />
            <span>{{ createForm.processing ? 'Membuat arsip backup...' : 'Buat Backup (.zip)' }}</span>
          </button>
        </form>
      </article>

      <article class="surface-card panel-card">
        <h2 class="section-title">Restore dari File .zip</h2>
        <p class="meta-text">
          Unggah file backup hasil ekspor CMS (maks. {{ maxUploadMb }} MB). Sistem memverifikasi CRC-32
          &amp; SHA-256 dan membuat snapshot pengaman <code>pre-restore-*.zip</code> sebelum menimpa data.
        </p>

        <form class="panel-form" @submit.prevent="submitUploadRestore">
          <div class="field-group">
            <label for="restore-archive-input" class="field-label">Pilih berkas arsip (.zip)</label>
            <input
              id="restore-archive-input"
              type="file"
              accept=".zip,application/zip"
              class="file-picker"
              @change="handleFileSelect"
            />
            <div v-if="uploadForm.archive" class="meta-text tabular-nums">
              Terpilih: {{ uploadForm.archive.name }} ({{ formatMb(uploadForm.archive.size) }})
            </div>
            <div v-if="uploadForm.errors.archive" class="field-err">
              {{ uploadForm.errors.archive }}
            </div>
          </div>

          <div class="restore-checks">
            <label class="inline-check">
              <input v-model="uploadForm.restore_database" type="checkbox" class="scope-input" />
              <span>Pulihkan database</span>
            </label>
            <label class="inline-check">
              <input v-model="uploadForm.restore_public_images" type="checkbox" class="scope-input" />
              <span>Pulihkan foto publik</span>
            </label>
            <label class="inline-check">
              <input v-model="uploadForm.restore_storage_files" type="checkbox" class="scope-input" />
              <span>Pulihkan file storage</span>
            </label>
            <label class="inline-check">
              <input v-model="uploadForm.replace_existing_files" type="checkbox" class="scope-input" />
              <span>Hapus berkas tambahan di folder target yang tidak ada di arsip</span>
            </label>
          </div>

          <div class="field-group">
            <label for="restore-upload-confirm" class="field-label">
              Ketik <code>RESTORE</code> untuk konfirmasi
            </label>
            <input
              id="restore-upload-confirm"
              v-model="uploadForm.confirm_text"
              type="text"
              autocomplete="off"
              class="field-input"
              placeholder="RESTORE"
            />
          </div>

          <button type="submit" class="btn-secondary full-btn" :disabled="!uploadConfirmReady">
            <AppIcon name="upload" :size="18" />
            <span>{{ uploadForm.processing ? 'Memulihkan data...' : 'Pulihkan Data dari Arsip' }}</span>
          </button>
        </form>
      </article>
    </section>

    <section class="backups-section" aria-label="Daftar arsip backup">
      <div class="section-head">
        <h2 class="section-title">Arsip Backup Tersimpan ({{ backups.length }})</h2>
      </div>

      <div v-if="backups.length === 0" class="surface-card empty-box">
        Belum ada arsip backup tersimpan. Klik "Buat Backup (.zip)" untuk membuat snapshot pertama.
      </div>

      <div v-else class="backups-list">
        <article v-for="item in backups" :key="item.filename" class="surface-card backup-row">
          <div class="backup-main">
            <div class="backup-title-row">
              <strong class="backup-name">{{ item.filename }}</strong>
              <span v-if="item.isSafetySnapshot" class="status-pill pending">Safety Snapshot</span>
              <span v-else class="status-pill ok">{{ item.sizeLabel }}</span>
            </div>

            <div class="meta-text tabular-nums">
              {{ item.createdAtLabel }} &middot; Oleh {{ item.createdBy }}
              <template v-if="item.isSafetySnapshot"> &middot; {{ item.sizeLabel }}</template>
            </div>

            <div v-if="item.note" class="backup-note">{{ item.note }}</div>

            <div class="scope-badges tabular-nums">
              <span v-if="item.scope.includeDatabase" class="status-pill neutral">
                DB ({{ item.tableRows }} baris)
              </span>
              <span v-if="item.scope.includePublicImages" class="status-pill neutral">
                Foto Publik
              </span>
              <span v-if="item.scope.includeStorageFiles" class="status-pill neutral">
                Storage
              </span>
              <span class="meta-text">{{ item.fileCount }} berkas</span>
            </div>
          </div>

          <div class="backup-actions">
            <a
              :href="`/cms/backups/${encodeURIComponent(item.filename)}`"
              class="btn-secondary act-btn"
              download
            >
              <AppIcon name="download" :size="16" />
              <span>Unduh</span>
            </a>
            <button type="button" class="btn-secondary act-btn" @click="openRestoreModal(item)">
              <AppIcon name="refresh" :size="16" />
              <span>Restore</span>
            </button>
            <button
              type="button"
              class="btn-secondary act-btn is-danger"
              @click="deleteModalTarget = item"
            >
              <AppIcon name="trash" :size="16" />
              <span>Hapus</span>
            </button>
          </div>
        </article>
      </div>
    </section>

    <details class="surface-card table-details">
      <summary class="details-summary">
        <span>Rincian {{ inventory.tables.length }} Tabel Database</span>
        <span class="meta-text tabular-nums">Total {{ inventory.totalDbRows }} baris</span>
      </summary>
      <div class="table-wrap">
        <table class="inventory-table">
          <thead>
            <tr>
              <th>Nama Tabel</th>
              <th class="num-col">Jumlah Baris</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="t in inventory.tables" :key="t.name">
              <td><code>{{ t.name }}</code></td>
              <td class="num-col tabular-nums">{{ t.rowCount }}</td>
            </tr>
          </tbody>
        </table>
      </div>
    </details>

    <ShellModal
      :open="restoreModalTarget !== null"
      title="Konfirmasi Restore Arsip Server"
      @close="restoreModalTarget = null"
    >
      <div v-if="restoreModalTarget" class="modal-stack">
        <p class="meta-text">
          Kamu akan memulihkan data dari <strong>{{ restoreModalTarget.filename }}</strong> ({{
            restoreModalTarget.createdAtLabel
          }}). Sistem otomatis membuat backup pengaman <code>pre-restore-*.zip</code> sebelum
          perubahan diterapkan.
        </p>

        <div class="restore-checks">
          <label v-if="restoreModalTarget.scope.includeDatabase" class="inline-check">
            <input v-model="savedRestoreForm.restore_database" type="checkbox" class="scope-input" />
            <span>Pulihkan database ({{ restoreModalTarget.tableRows }} baris)</span>
          </label>
          <label v-if="restoreModalTarget.scope.includePublicImages" class="inline-check">
            <input
              v-model="savedRestoreForm.restore_public_images"
              type="checkbox"
              class="scope-input"
            />
            <span>Pulihkan semua foto publik</span>
          </label>
          <label v-if="restoreModalTarget.scope.includeStorageFiles" class="inline-check">
            <input
              v-model="savedRestoreForm.restore_storage_files"
              type="checkbox"
              class="scope-input"
            />
            <span>Pulihkan semua file storage</span>
          </label>
          <label class="inline-check">
            <input
              v-model="savedRestoreForm.replace_existing_files"
              type="checkbox"
              class="scope-input"
            />
            <span>Hapus berkas tambahan di folder target yang tidak ada di arsip</span>
          </label>
        </div>

        <div class="field-group">
          <label for="saved-restore-confirm" class="field-label">
            Ketik <code>RESTORE</code> untuk melanjutkan
          </label>
          <input
            id="saved-restore-confirm"
            v-model="savedRestoreForm.confirm_text"
            type="text"
            autocomplete="off"
            class="field-input"
            placeholder="RESTORE"
          />
        </div>

        <div class="modal-actions">
          <button type="button" class="btn-secondary" @click="restoreModalTarget = null">
            Batal
          </button>
          <button
            type="button"
            class="btn-primary"
            :disabled="!savedRestoreReady"
            @click="submitSavedRestore"
          >
            {{ savedRestoreForm.processing ? 'Memulihkan...' : 'Mulai Restore' }}
          </button>
        </div>
      </div>
    </ShellModal>

    <ShellModal
      :open="deleteModalTarget !== null"
      title="Hapus Arsip Backup?"
      @close="deleteModalTarget = null"
    >
      <div v-if="deleteModalTarget" class="modal-stack">
        <p class="meta-text">
          Arsip <strong>{{ deleteModalTarget.filename }}</strong> ({{ deleteModalTarget.sizeLabel }})
          akan dihapus permanen dari penyimpanan server. Pastikan kamu sudah mengunduh salinan bila masih
          diperlukan.
        </p>
        <div class="modal-actions">
          <button type="button" class="btn-secondary" @click="deleteModalTarget = null">
            Batal
          </button>
          <button
            type="button"
            class="btn-primary danger-confirm"
            :disabled="deletingBackup"
            @click="confirmDeleteBackup"
          >
            {{ deletingBackup ? 'Menghapus...' : 'Hapus Permanen' }}
          </button>
        </div>
      </div>
    </ShellModal>
  </div>
</template>

<style scoped>
.cms-backup-page {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.eyebrow {
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--accent);
  margin-bottom: 6px;
}

.page-sub {
  margin: 8px 0 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 22px;
  max-width: 68ch;
}

.inventory-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}

@media (min-width: 780px) {
  .inventory-grid {
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
}

.stat-box {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.stat-head {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--muted);
}

.stat-num {
  font-family: var(--font-display);
  font-size: 22px;
  font-weight: 800;
  color: var(--ink);
}

.action-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 16px;
}

@media (min-width: 860px) {
  .action-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.panel-card {
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.panel-form {
  display: flex;
  flex-direction: column;
  gap: 14px;
  margin-top: 4px;
}

.scope-check {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 12px;
  border-radius: 14px;
  background: var(--raised);
  border: 1px solid var(--border);
  cursor: pointer;
}

.scope-check span {
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 14px;
}

.scope-check small {
  font-size: 13px;
  line-height: 18px;
  color: var(--muted);
}

.scope-input {
  width: 20px;
  height: 20px;
  margin-top: 2px;
  flex-shrink: 0;
  accent-color: var(--accent);
}

.restore-checks {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.inline-check {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-height: 36px;
  font-size: 14px;
  line-height: 20px;
  color: var(--ink);
  cursor: pointer;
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

.file-picker {
  width: 100%;
  padding: 12px;
  border-radius: 14px;
  border: 1px dashed var(--border-strong);
  background: var(--raised);
  color: var(--ink);
  font-size: 14px;
}

.field-err {
  font-size: 13px;
  color: var(--danger);
}

.full-btn {
  width: 100%;
}

.backups-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.empty-box {
  padding: 20px;
  color: var(--muted);
  font-size: 15px;
}

.backups-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.backup-row {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

@media (min-width: 780px) {
  .backup-row {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
  }
}

.backup-main {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.backup-title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}

.backup-name {
  font-size: 15px;
  word-break: break-all;
}

.backup-note {
  font-size: 14px;
  color: var(--ink);
}

.scope-badges {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  margin-top: 2px;
}

.backup-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  flex-shrink: 0;
}

.act-btn {
  min-height: 44px;
  padding: 0 14px;
}

.act-btn.is-danger {
  color: var(--danger);
  border-color: rgba(255, 135, 147, 0.35);
}

.table-details {
  padding: 16px 18px;
}

.details-summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-weight: 700;
  font-size: 15px;
  cursor: pointer;
}

.table-wrap {
  margin-top: 14px;
  overflow-x: auto;
}

.inventory-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 14px;
}

.inventory-table th,
.inventory-table td {
  padding: 10px 8px;
  border-bottom: 1px solid var(--border);
  text-align: left;
}

.inventory-table .num-col {
  text-align: right;
}

.modal-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.modal-actions {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.danger-confirm {
  background: var(--danger);
  color: #16090c;
}
</style>
