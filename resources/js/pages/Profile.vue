<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { Link, router, usePage } from '@inertiajs/vue3';
import type {
  EventListItem,
  MedalItemData,
  ProfileStatsData,
  SharedPageProps,
  TicketCardData,
} from '../types';
import AppIcon from '../components/AppIcon.vue';
import EventCard from '../components/EventCard.vue';
import RunnerPosterHero from '../components/profile/RunnerPosterHero.vue';
import MedalCarousel from '../components/profile/MedalCarousel.vue';
import StackedMemories from '../components/profile/StackedMemories.vue';
import { aggregateJourney, getAuthorizedPhotos } from '../services/journey/aggregation';
import {
  consumeLastProfileSaveNotice,
  getJourneyRevisionTick,
  loadRunnerMemoryPhotos,
  loadSavedPosterConfig,
  resolveActiveJourneyContext,
  resolveMediaAsset,
} from '../services/journey/posterStore';

const props = defineProps<{
  ticketCount: number;
  stats: ProfileStatsData;
  medals: MedalItemData[];
  savedEvents: EventListItem[];
  historyTickets: TicketCardData[];
  atmosphereColor: string;
  ownedEvents: Array<{ id: number; name: string; slug: string }>;
  demoLoginEnabled: boolean;
}>();

const page = usePage<SharedPageProps>();
const currentUser = computed(() => page.props.auth.user);
const isCmsOperator = computed(() => {
  const role = currentUser.value?.role;
  return role === 'superadmin' || role === 'organizer';
});

const visitorPreview = ref(false);
const liveSaveNotice = ref<string | null>(null);
const guestBgFailed = ref(false);
const guestCutoutFailed = ref(false);

onMounted(() => {
  liveSaveNotice.value = consumeLastProfileSaveNotice();
});

const showPosterExperience = computed(() => Boolean(currentUser.value));

const journeyContext = computed(() => {
  void getJourneyRevisionTick();
  return resolveActiveJourneyContext({
    authUser: currentUser.value,
    demoEnabled: props.demoLoginEnabled,
    historyTickets: props.historyTickets,
  });
});

const posterConfig = computed(() => {
  void getJourneyRevisionTick();
  return loadSavedPosterConfig(
    journeyContext.value.identity.ownerId,
    journeyContext.value.isStandardAccount,
  );
});

const subjectAsset = computed(() =>
  resolveMediaAsset(posterConfig.value.subject.assetId, journeyContext.value.identity.ownerId),
);

const summary = computed(() =>
  aggregateJourney(
    journeyContext.value.results,
    journeyContext.value.mediaRegistry,
    journeyContext.value.identity.ownerId,
    { yearFilter: 'all' },
  ),
);

const stackedMemories = computed(() => {
  void getJourneyRevisionTick();
  const seen = new Set<string>();
  const out: Array<{ media: ReturnType<typeof getAuthorizedPhotos>[number]; resultId: string }> = [];
  for (const media of loadRunnerMemoryPhotos(journeyContext.value.identity.ownerId)) {
    if (seen.has(media.id)) continue;
    seen.add(media.id);
    out.push({ media, resultId: 'personal' });
  }
  for (const res of summary.value.finishedResults) {
    const photos = getAuthorizedPhotos(
      journeyContext.value.mediaRegistry,
      journeyContext.value.identity.ownerId,
      res.photoIds,
    );
    for (const media of photos) {
      if (seen.has(media.id)) continue;
      seen.add(media.id);
      out.push({ media, resultId: res.id });
    }
  }
  return out;
});

const rewindSentence = computed(() => {
  const count = summary.value.finishesCount;
  if (count === 1) return 'Satu garis finis tercatat sebagai awal ceritamu.';
  if (count === 3) return 'Tiga garis finis dalam satu cerita.';
  return `${count} garis finis terangkum dalam satu cerita.`;
});

const rewindHeroPhoto = computed(() => stackedMemories.value[0]?.media.url ?? null);

function toggleSave(eventId: number) {
  router.post(`/me/saved/${eventId}`, {}, { preserveScroll: true });
}

function demoLoginAs(email: string) {
  router.post('/demo-login', { email, next: '/profil' }, { preserveScroll: false });
}
</script>

<template>
  <div class="profile-root">
    <div class="sr-live" role="status" aria-live="polite">{{ liveSaveNotice || '' }}</div>

    <section v-if="!showPosterExperience" class="guest-profile-shell">
      <div class="guest-poster-col">
        <div class="guest-poster-stage">
          <img
            v-if="!guestBgFailed"
            src="/images/covers/solo-pagi.png"
            alt=""
            aria-hidden="true"
            class="guest-stage-bg"
            @error="guestBgFailed = true"
          />
          <div class="guest-stage-scrim" aria-hidden="true"></div>

          <div class="guest-stage-typo" aria-hidden="true">
            <span class="guest-stage-word">MELAJU</span>
          </div>

          <img
            v-if="!guestCutoutFailed"
            src="/images/runners/solo-pagi-cutout.png"
            alt=""
            aria-hidden="true"
            class="guest-stage-subject"
            @error="guestCutoutFailed = true"
          />

          <div class="guest-stage-bottom-fade" aria-hidden="true"></div>

          <div class="guest-stage-topbar">
            <span class="guest-stage-eyebrow">
              <span class="guest-stage-dot" aria-hidden="true"></span>
              <span>PRATINJAU POSTER</span>
            </span>
            <Link href="/kabar" class="guest-bell-btn" aria-label="Pemberitahuan">
              <AppIcon name="bell" :size="19" />
            </Link>
          </div>

          <div class="guest-stage-caption">
            <span>Poster 5-Layer</span>
            <span aria-hidden="true">·</span>
            <span>Medali Resmi</span>
            <span aria-hidden="true">·</span>
            <span>Tiket QR</span>
          </div>
        </div>
      </div>

      <div class="guest-content-col">
        <div class="guest-auth-block">
          <span class="guest-kicker">PROFIL PELARI MELAJU</span>
          <h1 class="guest-display-title" data-page-heading tabindex="-1">
            Identitas larimu, satu tempat.
          </h1>
          <p class="guest-copy">
            Masuk untuk menyusun poster pelari 5-layer, menyimpan tiket QR race pack, dan merekam setiap garis finis.
          </p>
          <div class="guest-cta-row">
            <Link href="/masuk?next=%2Fprofil" class="guest-cta-primary">Masuk</Link>
            <Link href="/daftar?next=%2Fprofil" class="guest-cta-secondary">Buat akun</Link>
          </div>
        </div>

        <ul class="guest-pillars" aria-label="Fitur akun pelari">
          <li class="guest-pillar-row">
            <span class="guest-pillar-ico" aria-hidden="true">
              <AppIcon name="sliders" :size="18" />
            </span>
            <div class="guest-pillar-text">
              <h2 class="guest-pillar-title">Poster Pelari 5-Layer</h2>
              <p class="guest-pillar-desc">Potong latar otomatis, filter sinematik, dan parallax saat digulir.</p>
            </div>
          </li>
          <li class="guest-pillar-row">
            <span class="guest-pillar-ico" aria-hidden="true">
              <AppIcon name="qr" :size="18" />
            </span>
            <div class="guest-pillar-text">
              <h2 class="guest-pillar-title">Tiket QR &amp; Race Pack</h2>
              <p class="guest-pillar-desc">Akses tiket lomba, nomor BIB, dan titik start dalam satu ketukan.</p>
            </div>
          </li>
          <li class="guest-pillar-row">
            <span class="guest-pillar-ico" aria-hidden="true">
              <AppIcon name="trophy" :size="18" />
            </span>
            <div class="guest-pillar-text">
              <h2 class="guest-pillar-title">Medali &amp; Kenangan Lomba</h2>
              <p class="guest-pillar-desc">Simpan koleksi medali resmi dan galeri foto lari pribadimu.</p>
            </div>
          </li>
        </ul>

        <section v-if="demoLoginEnabled" class="guest-demo-panel" aria-label="Akses cepat uji lokal">
          <div class="guest-demo-head">
            <span class="guest-demo-label">Akses cepat uji lokal</span>
            <span class="status-pill pending">Simulasi</span>
          </div>
          <div class="guest-demo-list">
            <button
              type="button"
              class="demo-account-btn is-featured"
              @click="demoLoginAs('demo.oktavianramadhani@melaju.run')"
            >
              <span class="demo-account-avatar" aria-hidden="true">OR</span>
              <span class="demo-account-meta">
                <span class="demo-account-top">
                  <span class="demo-account-name">Oktavian Ramadhani</span>
                  <span class="demo-account-role">Pelari</span>
                </span>
                <span class="demo-account-email">demo.oktavianramadhani@melaju.run</span>
              </span>
              <span class="demo-account-chevron" aria-hidden="true">
                <AppIcon name="chevron-right" :size="18" />
              </span>
            </button>

            <button
              type="button"
              class="demo-account-btn"
              @click="demoLoginAs('testrun202@gmail.com')"
            >
              <span class="demo-account-avatar" aria-hidden="true">EO</span>
              <span class="demo-account-meta">
                <span class="demo-account-top">
                  <span class="demo-account-name">Penyelenggara Bandung</span>
                  <span class="demo-account-role">EO</span>
                </span>
                <span class="demo-account-email">testrun202@gmail.com</span>
              </span>
              <span class="demo-account-chevron" aria-hidden="true">
                <AppIcon name="chevron-right" :size="18" />
              </span>
            </button>
          </div>
        </section>

        <div class="surface-card utility-card">
          <Link href="/preferensi" class="utility-row">
            <span>Preferensi lari</span>
            <AppIcon name="chevron-right" :size="18" />
          </Link>
          <Link href="/intro" class="utility-row">
            <span>Putar ulang pengenalan</span>
            <AppIcon name="chevron-right" :size="18" />
          </Link>
          <Link href="/dev/mailbox" class="utility-row">
            <span>Kotak email uji (Dev Mailbox)</span>
            <AppIcon name="chevron-right" :size="18" />
          </Link>
        </div>
      </div>
    </section>

    <div v-else class="runner-profile-layout">
      <div v-if="liveSaveNotice" class="save-banner-wrap">
        <div class="surface-card save-banner" role="status">
          <AppIcon name="check" :size="17" class="ok-ico" />
          <span>{{ liveSaveNotice }}</span>
        </div>
      </div>

      <div class="profile-desktop-grid">
        <div class="profile-poster-col">
          <RunnerPosterHero
            :identity="journeyContext.identity"
            :poster="posterConfig"
            :media="subjectAsset"
            :subject-url="subjectAsset?.url ?? currentUser?.avatarUrl ?? null"
            :summary="summary"
            :visitor-preview="visitorPreview"
            @toggle-visitor-preview="visitorPreview = !visitorPreview"
          />
        </div>

        <div class="profile-content-col">
          <MedalCarousel :medals="summary.medals" />

          <StackedMemories
            :memories="stackedMemories"
            :owner-id="journeyContext.identity.ownerId"
          />

          <section v-if="summary.latestFinishedYear" class="rewind-teaser-sec" aria-label="Melaju Rewind">
            <Link
              :href="`/profile/journey/rewind/${summary.latestFinishedYear}`"
              class="rewind-teaser-card"
            >
              <img
                v-if="rewindHeroPhoto"
                :src="rewindHeroPhoto"
                alt=""
                class="rewind-teaser-bg"
                loading="lazy"
                aria-hidden="true"
              />
              <div class="rewind-teaser-scrim" aria-hidden="true"></div>
              <div class="rewind-teaser-body">
                <div class="rewind-badges">
                  <span class="status-pill accent">Rewind {{ summary.latestFinishedYear }}</span>
                  <span v-if="journeyContext.isDemoData" class="status-pill pending">Data contoh</span>
                </div>
                <h2 class="rewind-teaser-title">Putar Rewind {{ summary.latestFinishedYear }}</h2>
                <p class="rewind-teaser-sub">{{ rewindSentence }}</p>
              </div>
              <span class="rewind-play-circle" aria-hidden="true">
                <AppIcon name="play" :size="18" />
              </span>
            </Link>
          </section>

          <template v-if="currentUser && !visitorPreview">
            <section class="profile-section" aria-label="Event tersimpan">
              <div class="section-head">
                <h2 class="section-title">Event tersimpan</h2>
                <Link href="/jelajah" class="text-link">Jelajah</Link>
              </div>

              <div v-if="savedEvents.length > 0" class="saved-grid">
                <EventCard
                  v-for="ev in savedEvents"
                  :key="ev.id"
                  :event="ev"
                  variant="list"
                  :saved="true"
                  @toggle-save="toggleSave"
                />
              </div>
              <div v-else class="surface-card empty-box">
                <p class="empty-copy">
                  Belum ada event yang disimpan. Ketuk ikon penanda di Jelajah atau Kalender Lari untuk menyimpannya di sini.
                </p>
              </div>
            </section>

            <section v-if="ownedEvents.length > 0 || isCmsOperator" class="profile-section" aria-label="Area penyelenggara">
              <div class="section-head">
                <h2 class="section-title">Meja penyelenggara (EO)</h2>
              </div>
              <div class="surface-card utility-card">
                <Link
                  v-for="ev in ownedEvents"
                  :key="ev.id"
                  :href="`/client/events/${ev.id}/orders`"
                  class="utility-row"
                >
                  <span>Kelola pesanan: {{ ev.name }}</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
                <Link v-if="isCmsOperator" href="/cms/backup" class="utility-row">
                  <span>Backup &amp; Restore Semua Data (CMS)</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
              </div>
            </section>

            <section class="profile-section" aria-label="Alat bantu akun">
              <div class="section-head">
                <h2 class="section-title">Akun &amp; pengaturan</h2>
              </div>
              <div class="surface-card utility-card">
                <Link href="/profil/edit" class="utility-row">
                  <span>Edit data akun</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
                <Link href="/preferensi" class="utility-row">
                  <span>Preferensi lari</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
                <Link href="/pengaturan" class="utility-row">
                  <span>Pengaturan akun, keamanan &amp; keluar</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
                <Link v-if="demoLoginEnabled" href="/dev/mailbox" class="utility-row">
                  <span>Kotak email uji (Dev Mailbox)</span>
                  <AppIcon name="chevron-right" :size="18" />
                </Link>
              </div>
            </section>
          </template>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.profile-root {
  max-width: 1160px;
  margin: 0 auto;
  padding-bottom: 40px;
}

.sr-live {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0 0 0 0);
  white-space: nowrap;
}

.guest-profile-shell {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 20px;
}

.guest-poster-col {
  min-width: 0;
}

.guest-poster-stage {
  position: relative;
  container-type: inline-size;
  overflow: hidden;
  min-height: 360px;
  height: clamp(360px, 52dvh, 460px);
  background: linear-gradient(166deg, #1b2232 0%, #10121a 72%, var(--canvas) 100%);
}

.guest-stage-bg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 24%;
  filter: brightness(0.76) saturate(1.06);
  z-index: 0;
  pointer-events: none;
}

.guest-stage-scrim {
  position: absolute;
  inset: 0;
  z-index: 1;
  background:
    linear-gradient(180deg, rgba(9, 9, 12, 0.48) 0%, rgba(9, 9, 12, 0.14) 38%, rgba(9, 9, 12, 0.34) 100%);
  pointer-events: none;
}

.guest-stage-typo {
  position: absolute;
  inset: 22% 4% auto;
  z-index: 2;
  display: flex;
  justify-content: center;
  text-align: center;
  pointer-events: none;
}

.guest-stage-word {
  font-family: 'Barlow Condensed', var(--font-display), sans-serif;
  font-weight: 800;
  font-size: clamp(4.2rem, 25cqi, 7.6rem);
  line-height: 0.86;
  letter-spacing: -0.02em;
  color: rgba(250, 250, 252, 0.92);
  text-shadow: 0 12px 32px rgba(0, 0, 0, 0.42);
  user-select: none;
}

.guest-stage-subject {
  position: absolute;
  inset: -4% 0 -2%;
  width: 100%;
  height: 106%;
  object-fit: cover;
  object-position: 50% 22%;
  z-index: 3;
  filter: drop-shadow(0 18px 30px rgba(0, 0, 0, 0.55));
  pointer-events: none;
}

.guest-stage-bottom-fade {
  position: absolute;
  inset: auto 0 0;
  height: 52%;
  z-index: 4;
  background: linear-gradient(
    to top,
    var(--canvas) 0%,
    rgba(9, 9, 12, 0.78) 44%,
    transparent 100%
  );
  pointer-events: none;
}

.guest-stage-topbar {
  position: relative;
  z-index: 5;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: calc(var(--safe-top) + 12px) 16px 0;
}

.guest-stage-eyebrow {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  background: rgba(9, 9, 12, 0.72);
  border: 1px solid rgba(250, 250, 252, 0.16);
  color: var(--ink);
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  border-radius: 999px;
  padding: 6px 12px;
}

.guest-stage-dot {
  width: 7px;
  height: 7px;
  border-radius: 999px;
  background: var(--accent);
  flex-shrink: 0;
}

.guest-bell-btn {
  width: 44px;
  height: 44px;
  border-radius: 999px;
  background: rgba(9, 9, 12, 0.72);
  border: 1px solid rgba(250, 250, 252, 0.18);
  color: var(--ink);
  display: grid;
  place-items: center;
  text-decoration: none;
  transition: background-color 140ms ease, transform 90ms var(--ease-enter);
}

.guest-bell-btn:hover {
  background: rgba(23, 23, 28, 0.92);
}

.guest-bell-btn:active {
  transform: scale(0.96);
}

.guest-stage-caption {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: 5;
  padding: 0 20px 18px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: 8px;
  font-size: 12px;
  font-weight: 600;
  color: rgba(250, 250, 252, 0.84);
}

.guest-content-col {
  min-width: 0;
  padding-inline: var(--gutter);
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.guest-auth-block {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 10px;
}

.guest-kicker {
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.12em;
  color: var(--accent);
}

.guest-display-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: clamp(28px, 6.8vw, 38px);
  font-weight: 800;
  line-height: 1.08;
  letter-spacing: -0.03em;
  color: var(--ink);
}

.guest-display-title:focus {
  outline: none;
}

.guest-copy {
  margin: 0;
  color: var(--muted);
  font-size: 15px;
  line-height: 23px;
  max-width: 500px;
}

.guest-cta-row {
  width: 100%;
  display: grid;
  grid-template-columns: 1fr;
  gap: 10px;
  margin-top: 8px;
}

@media (min-width: 400px) {
  .guest-cta-row {
    grid-template-columns: 1fr 1fr;
  }
}

.guest-cta-primary,
.guest-cta-secondary {
  min-height: 54px;
  padding: 0 20px;
  border-radius: 18px;
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 800;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  transition: transform 90ms var(--ease-enter), background-color 140ms ease, border-color 140ms ease;
}

.guest-cta-primary {
  background: var(--ink);
  color: var(--canvas);
}

.guest-cta-primary:hover {
  background: #ffffff;
}

.guest-cta-secondary {
  background: var(--surface);
  border: 1px solid rgba(250, 250, 252, 0.18);
  color: var(--ink);
}

.guest-cta-secondary:hover {
  background: var(--raised);
  border-color: rgba(250, 250, 252, 0.28);
}

.guest-cta-primary:active,
.guest-cta-secondary:active {
  transform: scale(0.985);
}

.guest-pillars {
  margin: 0;
  padding: 0;
  list-style: none;
  border-bottom: 1px solid var(--border);
}

.guest-pillar-row {
  border-top: 1px solid var(--border);
  padding: 14px 0;
  display: grid;
  grid-template-columns: 38px minmax(0, 1fr);
  gap: 14px;
  align-items: start;
}

.guest-pillar-ico {
  width: 38px;
  height: 38px;
  border-radius: 12px;
  background: #141419;
  border: 1px solid var(--border);
  color: var(--ink);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.guest-pillar-text {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
}

.guest-pillar-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 700;
  line-height: 20px;
  color: var(--ink);
}

.guest-pillar-desc {
  margin: 0;
  font-size: 13px;
  line-height: 19px;
  color: var(--muted);
}

.guest-demo-panel {
  background: #141419;
  border: 1px solid var(--border);
  border-radius: 22px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.guest-demo-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.guest-demo-label {
  font-size: 13px;
  font-weight: 700;
  color: var(--ink);
}

.guest-demo-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.demo-account-btn {
  display: grid;
  grid-template-columns: 40px minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  width: 100%;
  min-height: 60px;
  padding: 10px 12px;
  border-radius: 16px;
  border: 1px solid rgba(250, 250, 252, 0.14);
  background: var(--surface);
  color: var(--ink);
  text-align: left;
  cursor: pointer;
  transition: transform 90ms var(--ease-enter), border-color 140ms ease, background-color 140ms ease;
}

.demo-account-btn:hover {
  background: var(--raised);
  border-color: rgba(250, 250, 252, 0.26);
}

.demo-account-btn:active {
  transform: scale(0.99);
}

.demo-account-btn.is-featured {
  border-color: rgba(250, 250, 252, 0.28);
  background: #1b1b22;
}

.demo-account-avatar {
  width: 40px;
  height: 40px;
  border-radius: 12px;
  background: var(--raised);
  color: var(--ink);
  font-family: var(--font-display);
  font-size: 13px;
  font-weight: 700;
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.demo-account-btn.is-featured .demo-account-avatar {
  background: var(--ink);
  color: var(--canvas);
  font-weight: 800;
}

.demo-account-meta {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.demo-account-top {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
}

.demo-account-name {
  font-size: 14px;
  font-weight: 700;
  line-height: 19px;
  color: var(--ink);
}

.demo-account-role {
  font-size: 11px;
  font-weight: 700;
  line-height: 1;
  padding: 3px 7px;
  border-radius: 999px;
  background: rgba(250, 250, 252, 0.1);
  color: var(--ink);
}

.demo-account-email {
  font-size: 12px;
  line-height: 17px;
  color: var(--muted);
  overflow-wrap: anywhere;
}

.demo-account-chevron {
  color: var(--muted);
  display: grid;
  place-items: center;
}

@media (min-width: 900px) {
  .guest-profile-shell {
    grid-template-columns: minmax(350px, 42%) minmax(0, 1fr);
    align-items: start;
    gap: 36px;
    padding: 16px var(--gutter) 0;
  }

  .guest-poster-col {
    position: sticky;
    top: 24px;
  }

  .guest-poster-stage {
    height: clamp(540px, 74dvh, 660px);
    border-radius: 28px;
    border: 1px solid var(--border);
    box-shadow: 0 24px 60px -28px rgba(0, 0, 0, 0.72);
  }

  .guest-stage-topbar {
    padding: 16px 18px 0;
  }

  .guest-content-col {
    padding-inline: 0;
    padding-top: 8px;
  }
}

.save-banner-wrap {
  padding: 12px var(--gutter) 0;
}

.save-banner {
  padding: 11px 16px;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  border-color: rgba(112, 230, 172, 0.35);
}

.ok-ico {
  color: var(--success);
}

.profile-desktop-grid {
  display: grid;
  grid-template-columns: minmax(0, 1fr);
  gap: 28px;
}

@media (min-width: 900px) {
  .profile-desktop-grid {
    grid-template-columns: minmax(340px, 40%) minmax(0, 1fr);
    align-items: start;
    gap: 32px;
    padding-inline: var(--gutter);
    padding-top: 16px;
  }

  .profile-poster-col {
    position: sticky;
    top: 24px;
    border-radius: 28px;
    overflow: hidden;
    border: 1px solid var(--border);
    background: var(--canvas);
  }

  .profile-content-col {
    padding-inline: 0 !important;
  }
}

.profile-content-col {
  padding-inline: var(--gutter);
  display: flex;
  flex-direction: column;
  gap: 30px;
}

.demo-switch-bar {
  padding: 10px var(--gutter);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  border-top: 1px solid var(--border);
  font-size: 13px;
}

.switch-link {
  background: none;
  border: none;
  padding: 6px 0;
  color: var(--accent);
  font-weight: 700;
  cursor: pointer;
}

.rewind-teaser-card {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 20px 18px;
  border-radius: 24px;
  overflow: hidden;
  background: linear-gradient(145deg, #272133 0%, #15151a 100%);
  border: 1px solid var(--border-strong);
  text-decoration: none;
  color: var(--ink);
}

.rewind-teaser-bg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  opacity: 0.34;
}

.rewind-teaser-scrim {
  position: absolute;
  inset: 0;
  background: linear-gradient(95deg, rgba(9, 9, 12, 0.92) 0%, rgba(9, 9, 12, 0.56) 100%);
}

.rewind-teaser-body {
  position: relative;
  z-index: 1;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.rewind-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.rewind-teaser-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 1.25rem;
  font-weight: 800;
}

.rewind-teaser-sub {
  margin: 0;
  font-size: 0.875rem;
  color: var(--muted);
}

.rewind-play-circle {
  position: relative;
  z-index: 1;
  width: 48px;
  height: 48px;
  border-radius: 999px;
  background: var(--accent);
  color: var(--on-accent);
  display: grid;
  place-items: center;
  flex-shrink: 0;
}

.profile-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.text-link {
  color: var(--accent);
  text-decoration: none;
  font-weight: 700;
  font-size: 14px;
  min-height: 44px;
  display: inline-flex;
  align-items: center;
}

.saved-grid {
  display: grid;
  gap: 10px;
}

.empty-box {
  padding: 18px;
}

.empty-copy {
  margin: 0;
  color: var(--muted);
  font-size: 14px;
}

.utility-card {
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.utility-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 54px;
  padding: 12px 16px;
  text-decoration: none;
  color: var(--ink);
  font-size: 15px;
  font-weight: 600;
  border-bottom: 1px solid var(--border);
}

.utility-row:last-child {
  border-bottom: none;
}

.row-title {
  font-size: 15px;
  font-weight: 700;
}
</style>
