<script setup lang="ts">
import { computed } from 'vue';
import { Link, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import BrandMark from '../components/BrandMark.vue';
import AppIcon from '../components/AppIcon.vue';

const page = usePage<SharedPageProps>();
const flashStatus = computed(() => page.props.flash?.status);
const flashError = computed(() => page.props.flash?.error);
const currentPath = computed(() => (page.url || '/').split('?')[0]);
const isCmsOperator = computed(() => {
  const role = page.props.auth.user?.role;
  return role === 'superadmin' || role === 'organizer';
});
</script>

<template>
  <div class="ops-stage">
    <header class="ops-header">
      <div class="ops-header-inner">
        <div class="ops-brand-group">
          <Link href="/home" class="ops-brand-link">
            <BrandMark variant="wordmark" size="sm" />
          </Link>
          <span class="status-pill neutral">Area Operasional</span>
        </div>
        <nav class="ops-nav" aria-label="Navigasi operasional">
          <Link href="/home" class="ops-nav-link">
            <AppIcon name="home" :size="16" />
            <span>Beranda</span>
          </Link>
          <Link href="/jelajah" class="ops-nav-link">
            <AppIcon name="explore" :size="16" />
            <span>Jelajah</span>
          </Link>
          <Link v-if="isCmsOperator" href="/cms/backup" class="ops-nav-link" :class="{ 'is-active': currentPath.startsWith('/cms/backup') }">
            <AppIcon name="database" :size="16" />
            <span>Backup &amp; Restore</span>
          </Link>
          <Link v-if="page.props.demoLoginEnabled" href="/dev/mailbox" class="ops-nav-link">
            <AppIcon name="mail" :size="16" />
            <span>Kotak Masuk Dev</span>
          </Link>
          <Link href="/profil" class="ops-nav-link">
            <AppIcon name="profile" :size="16" />
            <span>Profil</span>
          </Link>
        </nav>
      </div>
    </header>

    <main class="ops-container">
      <div v-if="flashError" class="ops-banner is-err" role="alert">
        <AppIcon name="alert" :size="18" />
        <span>{{ flashError }}</span>
      </div>
      <div v-if="flashStatus" class="ops-banner is-ok" role="status">
        <AppIcon name="check" :size="18" />
        <span>{{ flashStatus }}</span>
      </div>
      <slot />
    </main>

    <div id="participant-overlays" class="app-overlays"></div>
  </div>
</template>

<style scoped>
.ops-header {
  width: calc(100% - 2 * var(--gutter));
  max-width: 1008px;
  margin: 14px auto 0;
  border-radius: 24px;
  background: var(--surface);
  border: 1px solid rgba(255, 255, 255, 0.12);
  box-shadow:
    inset 0 1px 0 rgba(255, 255, 255, 0.1),
    0 12px 32px rgba(0, 0, 0, 0.36);
}

.ops-header-inner {
  padding: 10px 16px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.ops-brand-group {
  display: flex;
  align-items: center;
  gap: 10px;
}

.ops-brand-link {
  text-decoration: none;
}

.ops-nav {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.ops-nav-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--raised);
  color: var(--ink);
  text-decoration: none;
  font-size: 14px;
  font-weight: 600;
}

.ops-nav-link.is-active {
  background: var(--ink);
  color: var(--canvas);
  border-color: var(--ink);
}

.ops-banner {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 16px;
  border-radius: 16px;
  margin-bottom: 16px;
  font-size: 14px;
  font-weight: 600;
}

.ops-banner.is-ok {
  background: var(--success-bg);
  color: var(--success);
}

.ops-banner.is-err {
  background: var(--danger-bg);
  color: var(--danger);
}
</style>
