<script setup lang="ts">
import { ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import AppIcon from '../AppIcon.vue';
import { prefersReducedMotion } from '../../composables/useGsapMotion';
import type { JourneyMedalItem } from '../../services/journey/types';

defineProps<{
  medals: JourneyMedalItem[];
}>();

const shiningId = ref<string | null>(null);

function triggerSheen(medalId: string) {
  if (prefersReducedMotion()) return;
  shiningId.value = medalId;
  window.setTimeout(() => {
    if (shiningId.value === medalId) {
      shiningId.value = null;
    }
  }, 440);
}
</script>

<template>
  <section class="medal-section" aria-labelledby="medaliku-title">
    <div class="sec-head">
      <h2 id="medaliku-title" class="sec-title">Medaliku</h2>
      <Link v-if="medals.length > 0" href="/profile/journey" class="sec-link">
        Semua perjalanan
      </Link>
    </div>

    <div v-if="medals.length > 0" class="medal-rail">
      <Link
        v-for="medal in medals"
        :key="medal.medalId"
        :href="`/profile/journey/races/${encodeURIComponent(medal.resultId)}`"
        class="medal-card"
        :class="{ 'is-shining': shiningId === medal.medalId }"
        @pointerdown="triggerSheen(medal.medalId)"
      >
        <div class="medal-disc" aria-hidden="true">
          <div class="medal-sheen"></div>
          <AppIcon name="trophy" :size="28" />
        </div>
        <div class="medal-event">{{ medal.eventName }}</div>
        <div class="medal-sub tabular-nums">
          {{ medal.distanceLabel }} &middot; {{ medal.year }}
        </div>
      </Link>
    </div>

    <div v-else class="surface-card empty-medal-box">
      <div class="medal-disc is-muted" aria-hidden="true">
        <AppIcon name="trophy" :size="24" />
      </div>
      <p class="meta-text">Belum ada medali. Medali finisher akan terkumpul otomatis saat hasil resmi terbit.</p>
    </div>
  </section>
</template>

<style scoped>
.medal-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.sec-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.sec-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.3125rem;
  line-height: 1.24;
  font-weight: 700;
  color: var(--ink);
}

.sec-link {
  font-size: 0.875rem;
  font-weight: 700;
  color: var(--accent);
  text-decoration: none;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
}

.medal-rail {
  display: flex;
  gap: 12px;
  overflow-x: auto;
  scroll-snap-type: x mandatory;
  scrollbar-width: none;
  padding-bottom: 4px;
}

.medal-rail::-webkit-scrollbar {
  display: none;
}

.medal-card {
  position: relative;
  flex: 0 0 184px;
  scroll-snap-align: start;
  padding: 16px 14px;
  border-radius: 22px;
  background: linear-gradient(155deg, #212229, #15161b);
  border: 1px solid var(--border);
  text-decoration: none;
  color: var(--ink);
  display: flex;
  flex-direction: column;
  gap: 8px;
  overflow: hidden;
  transition: transform 150ms var(--ease-enter);
}

.medal-card:active {
  transform: scale(0.98);
}

.medal-disc {
  position: relative;
  width: 56px;
  height: 56px;
  border-radius: 999px;
  display: grid;
  place-items: center;
  color: #3d2806;
  background: linear-gradient(145deg, #ffe7aa 0%, #ffd17c 50%, #c68a2c 100%);
  box-shadow:
    inset 0 2px 3px rgba(255, 255, 255, 0.65),
    0 6px 14px rgba(0, 0, 0, 0.35);
  overflow: hidden;
}

.medal-disc.is-muted {
  background: var(--raised);
  color: var(--muted);
  box-shadow: none;
}

.medal-sheen {
  position: absolute;
  inset: -20%;
  background: linear-gradient(110deg, transparent 35%, rgba(255, 255, 255, 0.72) 50%, transparent 65%);
  transform: translateX(-120%);
  pointer-events: none;
}

.medal-card.is-shining .medal-sheen {
  transform: translateX(120%);
  transition: transform 420ms ease-out;
}

.medal-event {
  font-family: var(--font-display);
  font-size: 0.9375rem;
  font-weight: 700;
  line-height: 1.25;
}

.medal-sub {
  font-size: 0.8125rem;
  color: var(--muted);
}

.empty-medal-box {
  padding: 18px;
  display: flex;
  align-items: center;
  gap: 14px;
}

.empty-medal-box p {
  margin: 0;
}
</style>
