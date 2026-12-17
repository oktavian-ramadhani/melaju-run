<script setup lang="ts">
import { ref } from 'vue';
import { Link, router } from '@inertiajs/vue3';
import BrandMark from '../components/BrandMark.vue';
import AppIcon from '../components/AppIcon.vue';
import { captureAuthOrigin, prepareWelcomeToAuth } from '../composables/useAuthFlow';

const welcomeLockupRef = ref<HTMLElement | null>(null);

function browseGuestFirst() {
  router.post('/intro/selesai', { next: '/home' });
}

function handleEnterLogin() {
  captureAuthOrigin('/welcome');
  prepareWelcomeToAuth(welcomeLockupRef.value);
}
</script>

<template>
  <div class="welcome-stage">
    <img
      src="/images/covers/solo-pagi.png"
      alt=""
      aria-hidden="true"
      class="welcome-backdrop"
    />
    <div class="welcome-scrim" aria-hidden="true"></div>

    <div class="welcome-content">
      <header class="welcome-top">
        <span ref="welcomeLockupRef" class="welcome-lockup-anchor">
          <BrandMark variant="lockup" size="lg" :animate="true" data-brand-lockup-target />
        </span>
        <Link href="/masuk?next=/home" class="btn-ghost guest-skip-btn" @click="handleEnterLogin">
          Masuk
        </Link>
      </header>

      <div class="welcome-hero-copy">
        <h1 class="display-title" data-page-heading tabindex="-1">Setiap langkah punya cerita.</h1>
        <p class="welcome-sub">
          Temukan event, bertemu komunitas, dan nikmati setiap perjalanan dengan caramu sendiri.
        </p>

        <div class="welcome-actions">
          <Link href="/intro" class="btn-primary welcome-cta">
            <span>Mulai Melaju</span>
            <AppIcon name="chevron-right" :size="20" />
          </Link>
          <button type="button" class="btn-secondary welcome-login" @click="browseGuestFirst">
            Jelajahi Event
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.welcome-stage {
  position: relative;
  min-height: 100dvh;
  background: var(--canvas);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.welcome-lockup-anchor {
  display: inline-flex;
}

.welcome-backdrop {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: center;
}

.welcome-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    rgba(9, 9, 12, 0.45) 0%,
    rgba(9, 9, 12, 0.25) 45%,
    rgba(9, 9, 12, 0.92) 72%,
    #09090c 100%
  );
}

.welcome-content {
  position: relative;
  z-index: 2;
  flex: 1;
  width: 100%;
  max-width: 560px;
  margin-inline: auto;
  padding: max(16px, var(--safe-top)) var(--gutter) max(28px, var(--safe-bottom));
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}

.welcome-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 56px;
}

.guest-skip-btn {
  padding-inline: 12px;
  color: var(--ink);
  background: rgba(9, 9, 12, 0.48);
  border: 1px solid var(--border);
}

.welcome-hero-copy {
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.welcome-sub {
  margin: 0;
  font-size: 16px;
  line-height: 24px;
  color: var(--muted);
}

.welcome-actions {
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-top: 8px;
}

.welcome-cta,
.welcome-login {
  width: 100%;
}
</style>
