<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import AppIcon from '@/components/AppIcon.vue';

export type ActiveTab = 'explore' | 'tickets' | 'profile';

withDefaults(
    defineProps<{
        activeTab?: ActiveTab;
        showBottomNav?: boolean;
        toastMessage?: string | null;
    }>(),
    {
        activeTab: 'explore',
        showBottomNav: true,
        toastMessage: null,
    },
);

const emit = defineEmits<{
    (e: 'dismiss-toast'): void;
}>();

const hostMode = ref<'browser' | 'webview'>('browser');
const isNavigating = ref(false);
let removeStartListener: (() => void) | null = null;
let removeFinishListener: (() => void) | null = null;

onMounted(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get('host') === 'webview') {
        sessionStorage.setItem('melaju_host_mode', 'webview');
    } else if (params.get('host') === 'browser') {
        sessionStorage.removeItem('melaju_host_mode');
    }
    if (sessionStorage.getItem('melaju_host_mode') === 'webview') {
        hostMode.value = 'webview';
    }

    removeStartListener = router.on('start', () => {
        isNavigating.value = true;
    });
    removeFinishListener = router.on('finish', () => {
        isNavigating.value = false;
    });
});

onBeforeUnmount(() => {
    removeStartListener?.();
    removeFinishListener?.();
});
</script>

<template>
    <div
        class="participant-stage"
        :data-host="hostMode === 'webview' ? 'webview' : undefined"
    >
        <div class="participant-app">
            <header class="app-header">
                <div class="app-header-inner">
                    <slot name="header" />
                </div>
            </header>

            <main class="app-main" tabindex="-1">
                <div
                    v-if="isNavigating"
                    class="shell-progress"
                    role="progressbar"
                    aria-label="Memuat halaman"
                >
                    <div class="shell-progress-bar" />
                </div>

                <div class="app-main-inner">
                    <slot />
                </div>
            </main>

            <footer class="app-actions">
                <div class="app-actions-inner">
                    <slot name="footer">
                        <nav
                            v-if="showBottomNav"
                            class="bottom-nav"
                            aria-label="Navigasi utama peserta"
                        >
                            <Link
                                href="/"
                                class="bottom-nav-item"
                                :aria-current="activeTab === 'explore' ? 'page' : undefined"
                            >
                                <AppIcon name="explore" :size="20" />
                                <span>Jelajah</span>
                            </Link>

                            <Link
                                href="/me/tickets"
                                class="bottom-nav-item"
                                :aria-current="activeTab === 'tickets' ? 'page' : undefined"
                            >
                                <AppIcon name="ticket" :size="20" />
                                <span>Tiket</span>
                            </Link>

                            <Link
                                href="/me/profile"
                                class="bottom-nav-item"
                                :aria-current="activeTab === 'profile' ? 'page' : undefined"
                            >
                                <AppIcon name="profile" :size="20" />
                                <span>Profil</span>
                            </Link>
                        </nav>
                    </slot>
                </div>
            </footer>

            <div
                v-if="toastMessage"
                class="shell-toast"
                role="status"
                aria-live="polite"
            >
                <span>{{ toastMessage }}</span>
                <button
                    type="button"
                    class="toast-close-btn"
                    aria-label="Tutup notifikasi"
                    @click="emit('dismiss-toast')"
                >
                    <AppIcon name="close" :size="16" />
                </button>
            </div>

            <div id="shell-overlay-root" class="shell-overlay-root" />
        </div>
    </div>
</template>

<style scoped>
.toast-close-btn {
    background: transparent;
    border: 0;
    color: #ffffff;
    min-width: 32px;
    min-height: 32px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
}
</style>
