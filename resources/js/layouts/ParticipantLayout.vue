<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import type { SharedPageProps } from '../types';
import { useShellState } from '../composables/useShellState';
import { animateDockPill, animatePageEnter, animateSidebarPill } from '../composables/useGsapMotion';
import { captureAuthOrigin, isAuthRoutePath } from '../composables/useAuthFlow';
import BrandMark from '../components/BrandMark.vue';
import AppIcon from '../components/AppIcon.vue';
import BrandIntro from '../components/brand/BrandIntro.vue';

const page = usePage<SharedPageProps>();
const overlayEl = ref<HTMLElement | null>(null);
const mainEl = ref<HTMLElement | null>(null);
const dockPillEl = ref<HTMLElement | null>(null);
const sidebarPillEl = ref<HTMLElement | null>(null);
const sidebarBrandRef = ref<InstanceType<typeof BrandMark> | null>(null);
const toastDismissed = ref(false);

const { hasOpenModal, registerContainers } = useShellState();

const currentPath = computed(() => (page.url || '/').split('?')[0]);

const isImmersiveRoute = computed(() => {
  const p = currentPath.value;
  return (
    p === '/welcome' ||
    p === '/intro' ||
    p === '/masuk' ||
    p === '/daftar' ||
    p === '/pulihkan' ||
    p.startsWith('/profile/appearance') ||
    p.startsWith('/profile/journey/rewind') ||
    (p === '/' && page.component === 'Welcome')
  );
});

const isBleedTop = computed(() => {
  const p = currentPath.value;
  return (
    p === '/' ||
    p === '/home' ||
    p === '/welcome' ||
    p === '/profil' ||
    p === '/profile' ||
    p === '/me/profile' ||
    p.startsWith('/event/') ||
    p.startsWith('/e/') ||
    /^\/photos\/[^/]+$/.test(p)
  );
});

const hideDock = computed(() => {
  const p = currentPath.value;
  if (isImmersiveRoute.value || hasOpenModal.value) return true;
  if (
    p === '/preferensi' ||
    p.startsWith('/event/') ||
    p.startsWith('/e/') ||
    /^\/photos\/[^/]+\/[^/]+/.test(p) ||
    p.startsWith('/pesanan/') ||
    p.startsWith('/tickets/') ||
    p.startsWith('/tiket/') ||
    p.startsWith('/me/tickets/') ||
    p.startsWith('/profil/edit') ||
    p.startsWith('/pengaturan') ||
    p.startsWith('/dev/brand-motion')
  ) {
    return true;
  }
  return false;
});

const activeTab = computed<'home' | 'explore' | 'tickets' | 'profile'>(() => {
  const p = currentPath.value;
  if (p.startsWith('/jelajah') || p.startsWith('/explore') || p.startsWith('/event/') || p.startsWith('/e/')) {
    return 'explore';
  }
  if (p.startsWith('/tiket') || p.startsWith('/me/tickets') || p.startsWith('/pesanan') || p.startsWith('/tickets/guest')) {
    return 'tickets';
  }
  if (p.startsWith('/profil') || p.startsWith('/profile') || p.startsWith('/me/profile') || p.startsWith('/pengaturan') || p.startsWith('/tickets/claim')) {
    return 'profile';
  }
  return 'home';
});

const activeTabIndex = computed(() => {
  switch (activeTab.value) {
    case 'explore':
      return 1;
    case 'tickets':
      return 2;
    case 'profile':
      return 3;
    default:
      return 0;
  }
});

watch(dockPillEl, (pillEl) => {
  if (pillEl) {
    void nextTick(() => animateDockPill(pillEl, activeTabIndex.value, true));
  }
});

watch(sidebarPillEl, (pillEl) => {
  if (pillEl) {
    void nextTick(() => animateSidebarPill(pillEl, activeTabIndex.value, true));
  }
});

watch(activeTabIndex, (idx) => {
  animateDockPill(dockPillEl.value, idx, false);
  animateSidebarPill(sidebarPillEl.value, idx, false);
});

const flashBanner = computed(() => {
  if (toastDismissed.value) return null;
  if (page.props.flash?.error) return { kind: 'danger', text: page.props.flash.error };
  if (page.props.flash?.status) return { kind: 'ok', text: page.props.flash.status };
  return null;
});

watch(
  () => [page.props.flash?.status, page.props.flash?.error],
  () => {
    toastDismissed.value = false;
  },
);

watch(
  () => [page.props.uiPrefs?.reduceMotion, page.props.uiPrefs?.reduceTransparency],
  ([rm, rt]) => {
    if (typeof document === 'undefined') return;
    document.documentElement.dataset.motion = rm ? 'reduced' : 'normal';
    document.documentElement.dataset.transparency = rt ? 'reduced' : 'normal';
  },
  { immediate: true },
);

function handleTabClick(tab: 'home' | 'explore' | 'tickets' | 'profile', ev: MouseEvent) {
  if (activeTab.value === tab && typeof window !== 'undefined' && window.scrollY > 40) {
    ev.preventDefault();
    window.scrollTo({ top: 0, behavior: page.props.uiPrefs?.reduceMotion ? 'auto' : 'smooth' });
  }
}

let removeBefore: (() => void) | null = null;
let removeFinish: (() => void) | null = null;
let lastPathname = '';

onMounted(() => {
  if (typeof window !== 'undefined') {
    lastPathname = window.location.pathname;
  }
  registerContainers({
    shell: document.body,
    scroll: document.documentElement,
    overlay: overlayEl.value,
  });

  removeBefore = router.on('before', (event) => {
    if (typeof window === 'undefined') return;
    const targetPath = event.detail.visit.url.pathname;
    if (isAuthRoutePath(targetPath) && !isAuthRoutePath(window.location.pathname)) {
      captureAuthOrigin(`${window.location.pathname}${window.location.search}`);
    }
  });

  removeFinish = router.on('finish', () => {
    const nextPath = window.location.pathname;
    if (nextPath !== lastPathname) {
      lastPathname = nextPath;
      if (!isBleedTop.value && !isAuthRoutePath(nextPath)) {
        animatePageEnter(mainEl.value);
      }
      requestAnimationFrame(() => {
        const heading = document.querySelector<HTMLElement>('[data-page-heading]');
        heading?.focus({ preventScroll: true });
      });
    }
  });
});

onBeforeUnmount(() => {
  removeBefore?.();
  removeFinish?.();
});
</script>

<template>
  <div class="app-shell" :class="{ 'has-sidebar': !isImmersiveRoute }">
    <BrandIntro />

    <aside v-if="!isImmersiveRoute" class="desktop-sidebar" aria-label="Navigasi samping">
      <div class="sidebar-panel">
        <button
          type="button"
          class="sidebar-brand-link"
          aria-label="Melaju - klik untuk animasi logo"
          @click="sidebarBrandRef?.playPillBurst('easter-egg')"
        >
          <BrandMark
            ref="sidebarBrandRef"
            variant="wordmark"
            size="md"
            :ident-ambient="true"
            :ident-delay-ms="5000"
            data-brand-lockup-target
          />
        </button>

        <nav class="sidebar-nav" aria-label="Menu utama">
          <div class="sidebar-primary-group">
            <span ref="sidebarPillEl" class="sidebar-active-pill" aria-hidden="true"></span>
            <Link
              href="/home"
              class="sidebar-link is-primary-item"
              :class="{ 'is-active': activeTab === 'home' }"
              :aria-current="activeTab === 'home' ? 'page' : undefined"
              @click="handleTabClick('home', $event)"
            >
              <AppIcon :name="activeTab === 'home' ? 'home-solid' : 'home'" :size="20" />
              <span>Beranda</span>
              <span v-if="activeTab === 'home'" class="sidebar-dot" aria-hidden="true"></span>
            </Link>

            <Link
              href="/jelajah"
              class="sidebar-link is-primary-item"
              :class="{ 'is-active': activeTab === 'explore' }"
              :aria-current="activeTab === 'explore' ? 'page' : undefined"
              @click="handleTabClick('explore', $event)"
            >
              <AppIcon :name="activeTab === 'explore' ? 'explore-solid' : 'explore'" :size="20" />
              <span>Jelajah</span>
              <span v-if="activeTab === 'explore'" class="sidebar-dot" aria-hidden="true"></span>
            </Link>

            <Link
              href="/tiket"
              class="sidebar-link is-primary-item"
              :class="{ 'is-active': activeTab === 'tickets' }"
              :aria-current="activeTab === 'tickets' ? 'page' : undefined"
              @click="handleTabClick('tickets', $event)"
            >
              <AppIcon :name="activeTab === 'tickets' ? 'ticket-solid' : 'ticket'" :size="20" />
              <span>Tiket</span>
              <span v-if="activeTab === 'tickets'" class="sidebar-dot" aria-hidden="true"></span>
            </Link>

            <Link
              href="/profil"
              class="sidebar-link is-primary-item"
              :class="{ 'is-active': activeTab === 'profile' }"
              :aria-current="activeTab === 'profile' ? 'page' : undefined"
              @click="handleTabClick('profile', $event)"
            >
              <AppIcon :name="activeTab === 'profile' ? 'profile-solid' : 'profile'" :size="20" />
              <span>Profil</span>
              <span v-if="activeTab === 'profile'" class="sidebar-dot" aria-hidden="true"></span>
            </Link>
          </div>

          <div class="sidebar-divider"></div>

          <div class="sidebar-secondary-group">
            <Link
              v-if="page.props.photosEnabled"
              href="/photos"
              class="sidebar-link"
              :class="{ 'is-active': currentPath.startsWith('/photos') }"
            >
              <AppIcon name="camera" :size="20" />
              <span>Foto Event</span>
            </Link>

            <Link
              href="/jelajah?saved=1"
              class="sidebar-link"
              :class="{ 'is-active': currentPath.startsWith('/jelajah') && page.url.includes('saved=1') }"
            >
              <AppIcon name="bookmark" :size="20" />
              <span>Event tersimpan</span>
            </Link>

            <Link
              href="/kabar"
              class="sidebar-link"
              :class="{ 'is-active': currentPath.startsWith('/kabar') }"
            >
              <AppIcon name="bell" :size="20" />
              <span>Kabar</span>
              <span v-if="page.props.unreadNotificationCount > 0" class="unread-badge tabular-nums">
                {{ page.props.unreadNotificationCount }}
              </span>
            </Link>

            <Link
              v-if="page.props.auth.user"
              href="/pengaturan"
              class="sidebar-link"
              :class="{ 'is-active': currentPath.startsWith('/pengaturan') }"
            >
              <AppIcon name="settings" :size="20" />
              <span>Pengaturan</span>
            </Link>

            <Link
              v-if="page.props.auth.user?.role === 'superadmin' || page.props.auth.user?.role === 'organizer'"
              href="/cms/backup"
              class="sidebar-link"
              :class="{ 'is-active': currentPath.startsWith('/cms/backup') }"
            >
              <AppIcon name="shield" :size="20" />
              <span>Backup &amp; Restore CMS</span>
            </Link>

            <Link v-if="page.props.demoLoginEnabled" href="/dev/brand-motion" class="sidebar-link">
              <AppIcon name="explore" :size="20" />
              <span>Brand Motion Studio</span>
            </Link>

            <Link v-if="page.props.demoLoginEnabled" href="/dev/mailbox" class="sidebar-link">
              <AppIcon name="mail" :size="20" />
              <span>Kotak Masuk Dev</span>
            </Link>
          </div>
        </nav>

        <Link
          v-if="page.props.auth.user"
          href="/profil"
          class="sidebar-account-card"
        >
          <span class="sidebar-avatar" aria-hidden="true">
            <img
              v-if="page.props.auth.user.avatarUrl"
              :src="page.props.auth.user.avatarUrl"
              alt=""
              class="sidebar-avatar-img"
            />
            <span v-else>{{ page.props.auth.user.initials }}</span>
          </span>
          <span class="sidebar-account-meta">
            <strong>{{ page.props.auth.user.displayName }}</strong>
            <small>{{ page.props.auth.user.city || 'Pelari Melaju' }}</small>
          </span>
        </Link>
        <Link
          v-else
          href="/masuk?next=/home"
          class="sidebar-account-card"
        >
          <span class="sidebar-avatar" aria-hidden="true">
            <AppIcon name="profile" :size="18" />
          </span>
          <span class="sidebar-account-meta">
            <strong>Masuk akun</strong>
            <small>Simpan event &amp; tiket</small>
          </span>
        </Link>
      </div>
    </aside>

    <div class="app-viewport" :class="{ 'is-immersive': isImmersiveRoute }">
      <div v-if="flashBanner" class="toast-region" role="status" aria-live="polite">
        <div class="toast-bar" :class="flashBanner.kind === 'danger' ? 'is-danger' : 'is-ok'">
          <AppIcon :name="flashBanner.kind === 'danger' ? 'alert' : 'check'" :size="18" />
          <span class="toast-copy">{{ flashBanner.text }}</span>
          <button
            type="button"
            class="toast-dismiss"
            aria-label="Tutup pemberitahuan"
            @click="toastDismissed = true"
          >
            <AppIcon name="close" :size="16" />
          </button>
        </div>
      </div>

      <main
        ref="mainEl"
        class="app-main"
        :class="[hideDock ? 'no-dock' : 'with-dock', { 'is-bleed-top': isBleedTop }]"
      >
        <slot />
      </main>
    </div>

    <div v-if="!hideDock" class="dock-wrap">
      <nav class="dock" aria-label="Navigasi utama">
        <span ref="dockPillEl" class="dock-active-pill" aria-hidden="true"></span>
        <Link
          href="/home"
          class="dock-item"
          :class="{ 'is-active': activeTab === 'home' }"
          :aria-current="activeTab === 'home' ? 'page' : undefined"
          @click="handleTabClick('home', $event)"
        >
          <AppIcon :name="activeTab === 'home' ? 'home-solid' : 'home'" :size="21" />
          <span>Beranda</span>
          <span v-if="activeTab === 'home'" class="dock-dot" aria-hidden="true"></span>
        </Link>

        <Link
          href="/jelajah"
          class="dock-item"
          :class="{ 'is-active': activeTab === 'explore' }"
          :aria-current="activeTab === 'explore' ? 'page' : undefined"
          @click="handleTabClick('explore', $event)"
        >
          <AppIcon :name="activeTab === 'explore' ? 'explore-solid' : 'explore'" :size="21" />
          <span>Jelajah</span>
          <span v-if="activeTab === 'explore'" class="dock-dot" aria-hidden="true"></span>
        </Link>

        <Link
          href="/tiket"
          class="dock-item"
          :class="{ 'is-active': activeTab === 'tickets' }"
          :aria-current="activeTab === 'tickets' ? 'page' : undefined"
          @click="handleTabClick('tickets', $event)"
        >
          <AppIcon :name="activeTab === 'tickets' ? 'ticket-solid' : 'ticket'" :size="21" />
          <span>Tiket</span>
          <span v-if="activeTab === 'tickets'" class="dock-dot" aria-hidden="true"></span>
        </Link>

        <Link
          href="/profil"
          class="dock-item"
          :class="{ 'is-active': activeTab === 'profile' }"
          :aria-current="activeTab === 'profile' ? 'page' : undefined"
          @click="handleTabClick('profile', $event)"
        >
          <AppIcon :name="activeTab === 'profile' ? 'profile-solid' : 'profile'" :size="21" />
          <span>Profil</span>
          <span v-if="activeTab === 'profile'" class="dock-dot" aria-hidden="true"></span>
        </Link>
      </nav>
    </div>

    <div id="participant-overlays" ref="overlayEl" class="app-overlays"></div>
  </div>
</template>

<style scoped>
.sidebar-brand-link {
  display: inline-flex;
  align-items: center;
  min-height: 44px;
  padding: 0 10px;
  background: transparent;
  border: none;
  cursor: pointer;
  text-align: left;
  text-decoration: none;
  transition: transform 110ms var(--ease-enter);
}

.sidebar-brand-link:active {
  transform: scale(0.97);
}

.unread-badge {
  margin-left: auto;
  min-width: 22px;
  height: 22px;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  font-size: 12px;
  font-weight: 800;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.toast-region {
  position: sticky;
  top: calc(10px + var(--safe-top));
  z-index: 40;
  padding: 8px var(--gutter) 0;
  pointer-events: none;
}

.toast-bar {
  pointer-events: auto;
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 48px;
  padding: 10px 10px 10px 14px;
  border-radius: 16px;
  border: 1px solid var(--border-strong);
  font-size: 14px;
  font-weight: 600;
  box-shadow: 0 12px 32px rgb(0 0 0 / 45%);
}

.toast-bar.is-ok {
  background: #13251e;
  color: var(--success);
  border-color: rgba(112, 230, 172, 0.3);
}

.toast-bar.is-danger {
  background: #2b1419;
  color: var(--danger);
  border-color: rgba(255, 135, 147, 0.35);
}

.toast-copy {
  flex: 1;
}

.toast-dismiss {
  display: grid;
  place-items: center;
  min-width: 36px;
  min-height: 36px;
  border: none;
  border-radius: 999px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}
</style>
