<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link, useForm, usePage } from '@inertiajs/vue3';
import type { EventDetailData, SharedPageProps } from '../types';
import SizeGuideSheet from '../components/SizeGuideSheet.vue';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  event: EventDetailData;
  defaultCategoryId: number | null;
  prefillName: string;
  prefillBibName: string;
  prefillEmail: string;
  prefillPhone: string;
  initialIdempotencyKey: string;
  loginReturnUrl: string;
}>();

const page = usePage<SharedPageProps>();
const step = ref(1);
const sizeGuideOpen = ref(false);

const form = useForm({
  category_id: props.defaultCategoryId ?? props.event.categories[0]?.id ?? 0,
  participant_name: props.prefillName || '',
  bib_display_name: props.prefillBibName || '',
  ticket_email: props.prefillEmail || '',
  participant_phone: props.prefillPhone || '',
  emergency_contact_name: '',
  emergency_contact_phone: '',
  jersey_size: '',
  waiver_version: props.event.waiverVersion,
  consent: false,
  idempotency_key: props.initialIdempotencyKey,
});

const selectedCategory = computed(() =>
  props.event.categories.find((c) => c.id === form.category_id),
);

const isEventClosed = computed(() => props.event.serverStatus !== 'open');

const step2Valid = computed(() => {
  return (
    form.participant_name.trim().length >= 2 &&
    form.ticket_email.trim().includes('@')
  );
});

function formatIdr(val: number): string {
  if (val <= 0) return 'Gratis';
  return `Rp${val.toLocaleString('id-ID')}`;
}

function goStep2() {
  if (!selectedCategory.value || selectedCategory.value.isSoldOut) return;
  step.value = 2;
}

function goStep3() {
  if (!step2Valid.value) return;
  if (!form.bib_display_name.trim()) {
    form.bib_display_name = form.participant_name.trim().slice(0, 24);
  }
  step.value = 3;
}

function submitCheckout() {
  if (form.processing || !form.consent) return;
  form.post(`/event/${props.event.slug}/registrations`, {
    preserveScroll: true,
  });
}
</script>

<template>
  <div class="checkout-page">
    <header class="checkout-top">
      <Link
        v-if="step === 1"
        :href="`/event/${event.slug}`"
        class="icon-btn"
        aria-label="Kembali ke detail event"
      >
        <AppIcon name="back" :size="20" />
      </Link>
      <button
        v-else
        type="button"
        class="icon-btn"
        aria-label="Langkah sebelumnya"
        @click="step -= 1"
      >
        <AppIcon name="back" :size="20" />
      </button>

      <div>
        <div class="meta-text">{{ event.name }}</div>
        <h1 class="section-title" data-page-heading tabindex="-1">
          Langkah {{ step }} dari 3 ·
          {{ step === 1 ? 'Kategori' : step === 2 ? 'Data peserta' : 'Tinjau & konfirmasi' }}
        </h1>
      </div>
    </header>

    <div class="step-progress" aria-hidden="true">
      <span class="prog-seg" :class="{ 'is-on': step >= 1 }"></span>
      <span class="prog-seg" :class="{ 'is-on': step >= 2 }"></span>
      <span class="prog-seg" :class="{ 'is-on': step >= 3 }"></span>
    </div>

    <section v-if="step === 1" class="step-panel">
      <div class="cat-stack" role="radiogroup" aria-label="Pilih kategori pendaftaran">
        <button
          v-for="cat in event.categories"
          :key="cat.id"
          type="button"
          class="cat-option"
          :class="{
            'is-selected': form.category_id === cat.id,
            'is-disabled': cat.isSoldOut,
          }"
          :disabled="cat.isSoldOut"
          @click="form.category_id = cat.id"
        >
          <div class="cat-top">
            <span class="cat-title">{{ cat.name }}</span>
            <span class="cat-price tabular-nums">{{ cat.priceLabel }}</span>
          </div>
          <div class="meta-text tabular-nums">
            {{ cat.distanceLabel }} · Start {{ cat.flagOffLabel }} · {{ cat.cutoffLabel }}
          </div>
          <div class="cat-quota tabular-nums">
            <span v-if="cat.isSoldOut" class="status-pill danger">Kuota habis</span>
            <span v-else class="status-pill ok">Tersisa {{ cat.availableQuota }} kuota</span>
          </div>
        </button>
      </div>

      <button
        type="button"
        class="btn-primary full-btn"
        :disabled="isEventClosed || !selectedCategory || selectedCategory.isSoldOut"
        @click="goStep2"
      >
        Lanjut ke data peserta
      </button>
    </section>

    <section v-else-if="step === 2" class="step-panel">
      <div v-if="!page.props.auth.user" class="surface-card guest-hint">
        <div>
          <strong>Checkout cepat tanpa akun</strong>
          <div class="meta-text">Atau masuk terlebih dulu untuk mengisi data profil secara otomatis.</div>
        </div>
        <Link :href="`/masuk?next=${encodeURIComponent(loginReturnUrl)}`" class="btn-secondary">
          Masuk akun
        </Link>
      </div>

      <div class="surface-card form-card">
        <div class="field-group">
          <label for="participant_name" class="field-label">Nama resmi peserta</label>
          <input
            id="participant_name"
            v-model="form.participant_name"
            type="text"
            required
            autocomplete="name"
            placeholder="Sesuai kartu identitas"
            class="field-input"
          />
          <p v-if="form.errors.participant_name" class="field-error">{{ form.errors.participant_name }}</p>
        </div>

        <div class="field-group">
          <label for="bib_display_name" class="field-label">Nama cetak di BIB</label>
          <input
            id="bib_display_name"
            v-model="form.bib_display_name"
            type="text"
            maxlength="24"
            placeholder="Maksimal 24 huruf (opsional)"
            class="field-input"
          />
        </div>

        <div class="field-group">
          <label for="ticket_email" class="field-label">Email penerima tiket &amp; QR</label>
          <input
            id="ticket_email"
            v-model="form.ticket_email"
            type="email"
            required
            autocomplete="email"
            inputmode="email"
            placeholder="nama@email.com"
            class="field-input"
          />
          <p v-if="form.errors.ticket_email" class="field-error">{{ form.errors.ticket_email }}</p>
        </div>

        <div class="field-group">
          <label for="participant_phone" class="field-label">Nomor ponsel / WhatsApp (opsional)</label>
          <input
            id="participant_phone"
            v-model="form.participant_phone"
            type="tel"
            autocomplete="tel"
            placeholder="08..."
            class="field-input"
          />
        </div>

        <div v-if="selectedCategory?.jerseySizes?.length" class="field-group">
          <div class="jersey-head">
            <label class="field-label">Ukuran jersey</label>
            <button type="button" class="text-link-btn" @click="sizeGuideOpen = true">
              Panduan ukuran
            </button>
          </div>
          <div class="jersey-row">
            <button
              v-for="size in selectedCategory.jerseySizes"
              :key="size"
              type="button"
              class="jersey-chip"
              :class="{ 'is-selected': form.jersey_size === size }"
              @click="form.jersey_size = form.jersey_size === size ? '' : size"
            >
              {{ size }}
            </button>
          </div>
        </div>

        <div class="field-group">
          <label for="emergency_contact_name" class="field-label">Kontak darurat (opsional)</label>
          <div class="ec-grid">
            <input
              id="emergency_contact_name"
              v-model="form.emergency_contact_name"
              type="text"
              placeholder="Nama kontak darurat"
              class="field-input"
            />
            <input
              v-model="form.emergency_contact_phone"
              type="tel"
              placeholder="Nomor telepon darurat"
              aria-label="Nomor kontak darurat"
              class="field-input"
            />
          </div>
        </div>
      </div>

      <button type="button" class="btn-primary full-btn" :disabled="!step2Valid" @click="goStep3">
        Tinjau pendaftaran
      </button>
    </section>

    <section v-else class="step-panel">
      <div class="surface-card review-card">
        <div class="review-head">
          <span class="review-title">Kategori &amp; jadwal</span>
          <button type="button" class="text-link-btn" @click="step = 1">Edit</button>
        </div>
        <div class="review-val">{{ selectedCategory?.name }} · {{ selectedCategory?.flagOffLabel }}</div>
        <div class="meta-text">RPC: {{ event.rpcLocation }} ({{ event.rpcScheduleLabel }})</div>
      </div>

      <div class="surface-card review-card">
        <div class="review-head">
          <span class="review-title">Identitas peserta</span>
          <button type="button" class="text-link-btn" @click="step = 2">Edit</button>
        </div>
        <div class="review-val">{{ form.participant_name }}</div>
        <div class="meta-text">BIB: {{ form.bib_display_name || form.participant_name }}</div>
        <div class="meta-text">Email: {{ form.ticket_email }}</div>
        <div v-if="form.jersey_size" class="meta-text">Ukuran jersey: {{ form.jersey_size }}</div>
      </div>

      <div class="surface-card review-card tabular-nums">
        <div class="review-title">Rincian biaya</div>
        <div class="price-line">
          <span class="meta-text">Harga kategori</span>
          <span>{{ selectedCategory?.priceLabel }}</span>
        </div>
        <div class="price-line">
          <span class="meta-text">Biaya layanan</span>
          <span>{{ formatIdr(selectedCategory?.feeIdr || 0) }}</span>
        </div>
        <div class="price-line is-total">
          <strong>Total akhir</strong>
          <strong>{{ selectedCategory?.totalLabel }}</strong>
        </div>
      </div>

      <div class="surface-card waiver-card">
        <div class="review-head">
          <span class="review-title">Pernyataan &amp; pelepasan tanggung jawab</span>
          <span class="status-pill neutral">{{ event.waiverVersion }}</span>
        </div>
        <p class="waiver-copy">{{ event.waiverText }}</p>

        <label class="consent-row">
          <input v-model="form.consent" type="checkbox" class="consent-check" />
          <span>Saya sudah membaca, memahami, dan menyetujui pernyataan peserta versi {{ event.waiverVersion }}.</span>
        </label>
        <p v-if="form.errors.consent" class="field-error">{{ form.errors.consent }}</p>
      </div>

      <button
        type="button"
        class="btn-primary full-btn"
        :disabled="form.processing || !form.consent || isEventClosed"
        @click="submitCheckout"
      >
        <span v-if="form.processing">Memproses pendaftaran...</span>
        <span v-else-if="selectedCategory?.isFree">Konfirmasi pendaftaran</span>
        <span v-else>Bayar {{ selectedCategory?.totalLabel }}</span>
      </button>
    </section>

    <SizeGuideSheet :open="sizeGuideOpen" @close="sizeGuideOpen = false" />
  </div>
</template>

<style scoped>
.checkout-page {
  max-width: 600px;
  margin-inline: auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.checkout-top {
  display: flex;
  align-items: center;
  gap: 12px;
}

.step-progress {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 8px;
}

.prog-seg {
  height: 4px;
  border-radius: 999px;
  background: var(--raised);
}

.prog-seg.is-on {
  background: var(--accent);
}

.step-panel {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.cat-stack {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cat-option {
  width: 100%;
  padding: 16px;
  border-radius: 20px;
  border: 1.5px solid var(--border-strong);
  background: var(--surface);
  text-align: left;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.cat-option.is-selected {
  border-color: var(--accent);
  background: rgba(255, 83, 101, 0.12);
}

.cat-option.is-disabled {
  opacity: 0.52;
  cursor: not-allowed;
}

.cat-top {
  display: flex;
  justify-content: space-between;
  gap: 10px;
}

.cat-title {
  font-family: var(--font-display);
  font-size: 17px;
  font-weight: 800;
  color: var(--ink);
}

.cat-price {
  font-size: 16px;
  font-weight: 700;
}

.guest-hint {
  padding: 14px 16px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.form-card,
.review-card,
.waiver-card {
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.review-card {
  gap: 6px;
}

.review-head,
.jersey-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.review-title {
  font-size: 13px;
  font-weight: 700;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}

.review-val {
  font-size: 16px;
  font-weight: 700;
  color: var(--ink);
}

.text-link-btn {
  min-height: 36px;
  padding: 0 6px;
  border: none;
  background: transparent;
  color: var(--accent);
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: 14px;
  font-weight: 700;
  color: var(--ink);
}

.field-error {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--danger);
}

.jersey-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.jersey-chip {
  min-width: 52px;
  min-height: 46px;
  padding: 0 14px;
  border-radius: 12px;
  border: 1px solid var(--border-strong);
  background: var(--raised);
  color: var(--ink);
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
}

.jersey-chip.is-selected {
  background: var(--accent);
  border-color: var(--accent);
  color: var(--on-accent);
  font-weight: 800;
}

.ec-grid {
  display: grid;
  gap: 8px;
}

@media (min-width: 520px) {
  .ec-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.price-line {
  display: flex;
  justify-content: space-between;
  font-size: 15px;
}

.price-line.is-total {
  padding-top: 8px;
  margin-top: 4px;
  border-top: 1px solid var(--border);
  font-size: 17px;
  color: var(--ink);
}

.waiver-copy {
  margin: 0;
  font-size: 14px;
  line-height: 1.55;
  color: var(--muted);
}

.consent-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-height: 48px;
  padding-top: 6px;
  font-size: 14px;
  cursor: pointer;
}

.consent-check {
  width: 22px;
  height: 22px;
  margin-top: 2px;
  flex-shrink: 0;
}

.full-btn {
  width: 100%;
}
</style>
