<script setup lang="ts">
import { computed } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import type { NotificationItemData } from '../types';
import AppIcon from '../components/AppIcon.vue';

const props = defineProps<{
  isGuest: boolean;
  today: NotificationItemData[];
  earlier: NotificationItemData[];
}>();

const hasUnread = computed(
  () => props.today.some((n) => !n.isRead) || props.earlier.some((n) => !n.isRead),
);

function markAllRead() {
  router.post('/kabar/baca', {}, { preserveScroll: true });
}
</script>

<template>
  <div class="notif-page">
    <header class="notif-topbar">
      <div class="left-head">
        <Link href="/home" class="icon-btn" aria-label="Kembali ke beranda">
          <AppIcon name="back" :size="20" />
        </Link>
        <h1 class="top-title" data-page-heading tabindex="-1">Kabar</h1>
      </div>

      <button
        v-if="!isGuest && hasUnread"
        type="button"
        class="btn-secondary read-btn"
        @click="markAllRead"
      >
        Tandai dibaca
      </button>
    </header>

    <section v-if="isGuest" class="surface-card empty-card">
      <h2 class="empty-title">Masuk untuk melihat kabar event</h2>
      <p class="empty-copy">
        Pembaruan jadwal start, informasi pengambilan race pack, dan pengingat pendaftaran event
        tersimpan akan muncul di sini.
      </p>
      <Link href="/masuk?next=%2Fkabar" class="btn-primary">Masuk</Link>
    </section>

    <template v-else>
      <section v-if="today.length > 0" class="notif-group">
        <h2 class="group-title">Hari ini</h2>
        <div class="notif-list">
          <Link
            v-for="item in today"
            :key="item.id"
            :href="item.targetUrl"
            class="surface-card notif-card"
            :class="{ unread: !item.isRead }"
          >
            <div class="notif-top">
              <span class="notif-source">{{ item.sourceLabel }}</span>
              <span class="meta-text tabular-nums">{{ item.timeLabel }}</span>
            </div>
            <div class="notif-title">{{ item.title }}</div>
            <p class="notif-body">{{ item.body }}</p>
          </Link>
        </div>
      </section>

      <section v-if="earlier.length > 0" class="notif-group">
        <h2 class="group-title">Sebelumnya</h2>
        <div class="notif-list">
          <Link
            v-for="item in earlier"
            :key="item.id"
            :href="item.targetUrl"
            class="surface-card notif-card"
            :class="{ unread: !item.isRead }"
          >
            <div class="notif-top">
              <span class="notif-source">{{ item.sourceLabel }}</span>
              <span class="meta-text tabular-nums">{{ item.timeLabel }}</span>
            </div>
            <div class="notif-title">{{ item.title }}</div>
            <p class="notif-body">{{ item.body }}</p>
          </Link>
        </div>
      </section>

      <section v-if="today.length === 0 && earlier.length === 0" class="surface-card empty-card">
        <h2 class="empty-title">Belum ada kabar terbaru</h2>
        <p class="empty-copy">
          Semua pengumuman resmi dari penyelenggara event yang kamu ikuti akan tampil di sini.
        </p>
        <Link href="/jelajah" class="btn-secondary">Jelajah event</Link>
      </section>
    </template>
  </div>
</template>

<style scoped>
.notif-page {
  max-width: 720px;
  margin: 0 auto;
  padding: 16px var(--gutter) 44px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.notif-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.left-head {
  display: flex;
  align-items: center;
  gap: 12px;
}

.top-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 24px;
  font-weight: 800;
}

.read-btn {
  min-height: 44px;
  padding: 0 14px;
  font-size: 13px;
}

.notif-group {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.group-title {
  margin: 0;
  font-size: 13px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
}

.notif-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.notif-card {
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  text-decoration: none;
}

.notif-card.unread {
  border-color: rgba(255, 83, 101, 0.45);
}

.notif-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.notif-source {
  font-size: 12px;
  font-weight: 700;
  color: var(--accent);
}

.meta-text {
  font-size: 12px;
  color: var(--muted);
}

.notif-title {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 700;
  color: var(--ink);
}

.notif-body {
  margin: 0;
  font-size: 14px;
  line-height: 20px;
  color: var(--muted);
}

.empty-card {
  padding: 24px;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.empty-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 700;
}

.empty-copy {
  margin: 0;
  font-size: 14px;
  line-height: 20px;
  color: var(--muted);
}
</style>
