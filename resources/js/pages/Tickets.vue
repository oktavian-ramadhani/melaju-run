<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { Link } from '@inertiajs/vue3';
import type { TicketCardData } from '../types';
import { animateTabPill, prefersReducedMotion } from '../composables/useGsapMotion';
import BrandMark from '../components/BrandMark.vue';
import TicketQrModal from '../components/TicketQrModal.vue';
import AppIcon from '../components/AppIcon.vue';
import gsap from 'gsap';

const props = defineProps<{
  isGuest?: boolean;
  tickets: TicketCardData[];
  activeTickets?: TicketCardData[];
  pendingTickets?: TicketCardData[];
  historyTickets?: TicketCardData[];
}>();

const currentTab = ref<'active' | 'pending' | 'history'>('active');
const activeQrTicket = ref<TicketCardData | null>(null);
const tabPillEl = ref<HTMLElement | null>(null);
const listEl = ref<HTMLElement | null>(null);

const activeList = computed(() => props.activeTickets ?? props.tickets);
const pendingList = computed(() => props.pendingTickets ?? []);
const historyList = computed(() => props.historyTickets ?? []);

const currentTabIndex = computed(() => {
  if (currentTab.value === 'pending') return 1;
  if (currentTab.value === 'history') return 2;
  return 0;
});

const displayedList = computed(() => {
  if (currentTab.value === 'pending') return pendingList.value;
  if (currentTab.value === 'history') return historyList.value;
  return activeList.value;
});

watch(currentTabIndex, async (idx) => {
  animateTabPill(tabPillEl.value, idx, false);
  await nextTick();
  if (listEl.value && !prefersReducedMotion()) {
    gsap.killTweensOf(listEl.value);
    gsap.fromTo(
      listEl.value,
      { opacity: 0, y: 6 },
      { opacity: 1, y: 0, duration: 0.22, ease: 'power3.out', force3D: true, clearProps: 'transform,opacity' },
    );
  }
});

onMounted(() => {
  if (tabPillEl.value) {
    animateTabPill(tabPillEl.value, currentTabIndex.value, true);
  }
});
</script>

<template>
  <div class="tickets-page">
    <header class="tickets-header">
      <h1 class="display-title" data-page-heading tabindex="-1">Tiket</h1>
      <p class="meta-text">Pass lomba aktif, pesanan tertunda, serta riwayat keikutsertaanmu.</p>
    </header>

    <div v-if="isGuest" class="surface-card guest-card">
      <h2 class="section-title">Masuk untuk membuka tiket di akunmu</h2>
      <p class="meta-text">
        Sudah mendaftar sebagai tamu? Kamu juga tetap bisa membuka tiket langsung lewat tautan email tanpa harus login.
      </p>
      <div class="guest-actions">
        <Link href="/masuk?next=/tiket" class="btn-primary">Masuk</Link>
        <Link href="/jelajah" class="btn-secondary">Jelajah event</Link>
      </div>
    </div>

    <template v-else>
      <div class="tab-bar" role="tablist" aria-label="Kategori status tiket">
        <span ref="tabPillEl" class="tab-pill-bg" aria-hidden="true"></span>
        <button
          type="button"
          role="tab"
          class="tab-btn"
          :class="{ 'is-active': currentTab === 'active' }"
          :aria-selected="currentTab === 'active'"
          @click="currentTab = 'active'"
        >
          Aktif ({{ activeList.length }})
        </button>
        <button
          type="button"
          role="tab"
          class="tab-btn"
          :class="{ 'is-active': currentTab === 'pending' }"
          :aria-selected="currentTab === 'pending'"
          @click="currentTab = 'pending'"
        >
          Menunggu ({{ pendingList.length }})
        </button>
        <button
          type="button"
          role="tab"
          class="tab-btn"
          :class="{ 'is-active': currentTab === 'history' }"
          :aria-selected="currentTab === 'history'"
          @click="currentTab = 'history'"
        >
          Riwayat ({{ historyList.length }})
        </button>
      </div>

      <div ref="listEl">
        <div v-if="displayedList.length === 0" class="surface-card empty-card">
          <div class="section-title">
            {{
              currentTab === 'active'
                ? 'Belum ada tiket aktif'
                : currentTab === 'pending'
                  ? 'Tidak ada pesanan tertunda'
                  : 'Belum ada riwayat event selesai'
            }}
          </div>
          <p class="meta-text">Mulai cari event terdekat yang cocok dengan jadwal dan jarak larimu.</p>
          <Link href="/jelajah" class="btn-primary">Cari event pertamamu</Link>
        </div>

        <div v-else class="ticket-list">
          <article v-for="t in displayedList" :key="t.id" class="pass-card surface-card">
            <div class="pass-top">
              <div class="pass-top-left">
                <BrandMark variant="mark" size="sm" />
                <span class="status-pill accent">{{ t.eventName }} &middot; {{ t.categoryCode }}</span>
              </div>
              <span class="status-pill" :class="t.status === 'confirmed' ? 'ok' : 'pending'">
                {{ t.rpcStatusLabel }}
              </span>
            </div>

            <div class="pass-bib-row">
              <div>
                <div class="pass-bib-label">Nomor BIB</div>
                <div class="pass-bib tabular-nums">{{ t.bibNumber || 'Belum dibagikan' }}</div>
              </div>
              <div class="pass-meta-right">
                <div class="pass-runner">{{ t.bibDisplayName || t.participantDisplayName }}</div>
                <div class="meta-text tabular-nums">{{ t.city }} &middot; {{ t.sessionDateLabel }}</div>
              </div>
            </div>

            <div class="pass-actions">
              <button
                v-if="t.rpcToken"
                type="button"
                class="btn-primary pass-action-btn"
                @click="activeQrTicket = t"
              >
                <AppIcon name="qr" :size="18" />
                <span>Perbesar QR</span>
              </button>
              <Link
                :href="t.guestTicketPath || `/tiket/${t.id}`"
                class="btn-secondary pass-action-btn"
              >
                <span>Buka detail</span>
                <AppIcon name="chevron-right" :size="17" />
              </Link>
            </div>
          </article>
        </div>
      </div>
    </template>

    <TicketQrModal
      :open="activeQrTicket !== null"
      :event-name="activeQrTicket?.eventName || ''"
      :participant-name="activeQrTicket?.participantDisplayName || ''"
      :category-code="activeQrTicket?.categoryCode || ''"
      :bib-number="activeQrTicket?.bibNumber || null"
      :rpc-token="activeQrTicket?.rpcToken || null"
      @close="activeQrTicket = null"
    />
  </div>
</template>

<style scoped>
.tickets-page {
  padding: 16px var(--gutter) 28px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.guest-card,
.empty-card {
  padding: 20px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 12px;
}

.guest-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 10px;
}

.tab-bar {
  position: relative;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 0;
  padding: 5px;
  border-radius: 18px;
  background: var(--surface);
  border: 1px solid var(--border);
}

.tab-pill-bg {
  position: absolute;
  top: 5px;
  bottom: 5px;
  left: 5px;
  width: calc((100% - 10px) / 3);
  border-radius: 14px;
  background: var(--raised);
  pointer-events: none;
  will-change: transform;
}

.tab-btn {
  position: relative;
  z-index: 1;
  min-height: 44px;
  border: none;
  border-radius: 14px;
  background: transparent;
  color: var(--muted);
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  transition: color 180ms ease;
}

.tab-btn.is-active {
  color: var(--ink);
}

.ticket-list {
  display: grid;
  gap: 14px;
}

@media (min-width: 820px) {
  .ticket-list {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.pass-card {
  position: relative;
  overflow: hidden;
  padding: 18px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.pass-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.pass-top-left {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.pass-bib-row {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 12px;
}

.pass-bib-label {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  color: var(--muted);
}

.pass-bib {
  font-family: var(--font-display);
  font-size: 38px;
  font-weight: 800;
  line-height: 1;
}

.pass-meta-right {
  text-align: right;
}

.pass-runner {
  font-size: 15px;
  font-weight: 700;
}

.pass-actions {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
}

.pass-action-btn {
  width: 100%;
}
</style>
