<script setup lang="ts">
import { computed, ref } from 'vue';
import { Link } from '@inertiajs/vue3';
import type { EventListItem } from '../../types';
import { resolveEventCover } from '../../utils/covers';
import { prefersReducedMotion } from '../../composables/useGsapMotion';
import AppIcon from '../AppIcon.vue';
import {
  formatCalendarPrice,
  formatOriginalCategories,
  formatUniqueDistanceSummary,
  resolveCalendarStatus,
  type ParsedEventDate,
} from './calendarFormat';

const props = withDefaults(
  defineProps<{
    event: EventListItem;
    parsedDate: ParsedEventDate;
    showYearSuffix?: boolean;
    expanded?: boolean;
    savePending?: boolean;
    saveError?: string | null;
  }>(),
  {
    showYearSuffix: false,
    expanded: false,
    savePending: false,
    saveError: null,
  },
);

const emit = defineEmits<{
  (e: 'toggle-expand', eventId: number): void;
  (e: 'toggle-save', eventId: number): void;
}>();

const rowEl = ref<HTMLElement | null>(null);
const saveBtnEl = ref<HTMLButtonElement | null>(null);
const coverFailed = ref(false);

const resolvedCover = computed(() => resolveEventCover(props.event.coverImageUrl));
const hasCover = computed(() => Boolean(resolvedCover.value) && !coverFailed.value);

const dateMonthText = computed(() => {
  if (!props.parsedDate.valid) return '';
  if (props.showYearSuffix) {
    return `${props.parsedDate.monthShort} ${String(props.parsedDate.year).slice(-2)}`;
  }
  return props.parsedDate.monthShort;
});

const distanceSummary = computed(() => formatUniqueDistanceSummary(props.event));
const originalCategories = computed(() => formatOriginalCategories(props.event));
const priceText = computed(() => formatCalendarPrice(props.event));
const statusInfo = computed(() => resolveCalendarStatus(props.event.serverStatus));

function handleSave() {
  if (props.savePending) return;
  const svg = saveBtnEl.value?.querySelector('svg');
  if (svg && !prefersReducedMotion() && typeof svg.animate === 'function') {
    svg.animate(
      [
        { transform: 'scale(0.85)' },
        { transform: 'scale(1.17)' },
        { transform: 'scale(1)' },
      ],
      { duration: 240, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
    );
  }
  emit('toggle-save', props.event.id);
}

defineExpose({ rowEl });
</script>

<template>
  <article
    ref="rowEl"
    class="rc-row"
    :class="{ 'is-expanded': expanded, 'has-photo': hasCover }"
    :style="{ '--row-atmo': event.atmosphereColor || '#ff5365' }"
    :data-event-id="event.id"
  >
    <div class="rc-row-wash" aria-hidden="true"></div>
    <div v-if="hasCover" class="rc-row-photo" aria-hidden="true">
      <img
        :src="resolvedCover!"
        alt=""
        loading="lazy"
        class="rc-row-photo-img"
        @error="coverFailed = true"
      />
    </div>

    <button
      type="button"
      class="rc-open"
      :aria-expanded="expanded"
      :aria-controls="`rc-extra-${event.id}`"
      @click="emit('toggle-expand', event.id)"
    >
      <time
        v-if="parsedDate.valid"
        class="rc-date"
        :datetime="parsedDate.isoDate"
        :aria-label="parsedDate.accessibleDate"
      >
        <b class="rc-day" aria-hidden="true">{{ parsedDate.dayPadded }}</b>
        <small class="rc-mon" aria-hidden="true">{{ dateMonthText }}</small>
      </time>
      <span v-else class="rc-date is-tba" aria-label="Jadwal menyusul">
        <b class="rc-day is-tba-label" aria-hidden="true">TBA</b>
      </span>

      <span class="rc-title">{{ event.name }}</span>

      <span class="rc-meta">
        <span v-if="event.city" class="rc-city">{{ event.city }}</span>
        <span v-if="event.city && distanceSummary" class="rc-meta-sep" aria-hidden="true">&middot;</span>
        <span class="rc-km-col">
          <span v-if="parsedDate.timeLabel" class="rc-desktop-clock tabular-nums">
            {{ parsedDate.timeLabel }}
          </span>
          <span v-if="distanceSummary" class="rc-km tabular-nums">{{ distanceSummary }}</span>
        </span>
      </span>

      <span class="rc-fare tabular-nums">
        <span class="rc-price">{{ priceText }}</span>
        <i class="rc-fare-dot" aria-hidden="true"></i>
        <em class="rc-status" :class="`is-${statusInfo.tone}`">{{ statusInfo.shortLabel }}</em>
      </span>
    </button>

    <button
      ref="saveBtnEl"
      type="button"
      class="rc-save"
      :class="{ 'is-saved': event.saved }"
      :aria-pressed="event.saved"
      :aria-label="`Simpan ${event.name}`"
      :disabled="savePending"
      @click.stop.prevent="handleSave"
    >
      <AppIcon :name="event.saved ? 'bookmark-filled' : 'bookmark'" :size="20" />
    </button>

    <p v-if="saveError" class="rc-save-error" role="status">{{ saveError }}</p>

    <div
      :id="`rc-extra-${event.id}`"
      class="rc-extra"
      :aria-hidden="!expanded"
      :inert="!expanded ? true : undefined"
    >
      <div class="rc-extra-clip">
        <dl class="rc-details">
          <div class="rc-detail-pair">
            <dt>Hari</dt>
            <dd>{{ parsedDate.valid ? parsedDate.fullDayDateLabel : 'Jadwal menyusul' }}</dd>
          </div>
          <div v-if="parsedDate.timeLabel" class="rc-detail-pair">
            <dt>Waktu</dt>
            <dd class="tabular-nums">{{ parsedDate.timeLabel }}</dd>
          </div>
          <div class="rc-detail-pair">
            <dt>Kategori</dt>
            <dd class="tabular-nums">{{ originalCategories }}</dd>
          </div>
          <div class="rc-detail-pair">
            <dt>Status</dt>
            <dd>{{ statusInfo.fullLabel }}</dd>
          </div>
        </dl>

        <div class="rc-extra-actions">
          <Link :href="`/event/${event.slug}`" class="rc-detail-link">
            <span>Lihat detail event</span>
            <AppIcon name="chevron-right" :size="16" />
          </Link>
        </div>
      </div>
    </div>
  </article>
</template>

<style scoped>
.rc-row {
  position: relative;
  isolation: isolate;
  overflow: hidden;
  display: grid;
  grid-template-columns: minmax(0, 1fr) 44px;
  align-items: start;
  padding: 19px 16px;
  row-gap: 0;
}

.rc-row-wash {
  position: absolute;
  inset: 0;
  pointer-events: none;
  z-index: 0;
  background: radial-gradient(
    ellipse 78% 145% at 96% 45%,
    var(--row-atmo, #ff5365),
    transparent 74%
  );
  opacity: 0.16;
  transition: opacity 220ms ease;
}

.rc-row:hover .rc-row-wash,
.rc-row.is-expanded .rc-row-wash {
  opacity: 0.22;
}

.rc-row-photo {
  position: absolute;
  inset-block: 0;
  inset-inline-end: 0;
  width: 48%;
  max-width: 320px;
  pointer-events: none;
  z-index: 0;
  overflow: hidden;
  -webkit-mask-image: linear-gradient(
    to right,
    transparent 0%,
    rgba(0, 0, 0, 0.44) 48%,
    rgba(0, 0, 0, 0.92) 100%
  );
  mask-image: linear-gradient(
    to right,
    transparent 0%,
    rgba(0, 0, 0, 0.44) 48%,
    rgba(0, 0, 0, 0.92) 100%
  );
}

.rc-row-photo-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  object-position: 50% 28%;
  opacity: 0.22;
  display: block;
  transition: opacity 220ms ease;
}

.rc-row:hover .rc-row-photo-img,
.rc-row.is-expanded .rc-row-photo-img {
  opacity: 0.28;
}

.rc-open,
.rc-save,
.rc-save-error,
.rc-extra {
  position: relative;
  z-index: 1;
}

.rc-row + .rc-row {
  border-top: 1px solid #ffffff12;
}

.rc-open {
  min-width: 0;
  width: 100%;
  display: grid;
  grid-template-columns: 3rem minmax(0, 1fr);
  column-gap: 12px;
  align-items: start;
  text-align: left;
  background: none;
  border: none;
  padding: 0;
  color: inherit;
  cursor: pointer;
  transition: transform 150ms cubic-bezier(0.22, 1, 0.36, 1);
}

.rc-open:active {
  transform: scale(0.98);
}

.rc-open:focus-visible {
  outline: 2px solid #9ccfff;
  outline-offset: 4px;
  border-radius: 8px;
}

.rc-date {
  grid-column: 1;
  grid-row: 1 / span 3;
  text-align: center;
  font-variant-numeric: tabular-nums;
  padding-top: 1px;
}

.rc-day {
  display: block;
  font-size: 2rem;
  font-weight: 700;
  line-height: 1;
  letter-spacing: -0.05em;
  color: var(--ink);
}

.rc-day.is-tba-label {
  font-size: 0.875rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  color: var(--muted);
  padding-top: 6px;
}

.rc-mon {
  display: block;
  margin-top: 4px;
  color: #ff657a;
  font-size: 0.6875rem;
  font-weight: 700;
  line-height: 1.27;
  letter-spacing: 0.1em;
}

.rc-title {
  grid-column: 2;
  display: block;
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: 1.0625rem;
  font-weight: 700;
  line-height: 1.2;
  letter-spacing: -0.025em;
  color: var(--ink);
}

.rc-meta {
  grid-column: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 3px 6px;
  margin-top: 5px;
  font-size: 0.8125rem;
  line-height: 1.38;
  color: var(--muted);
  min-width: 0;
  overflow-wrap: anywhere;
}

.rc-km-col {
  display: inline-flex;
  flex-wrap: wrap;
  gap: 3px 6px;
}

.rc-desktop-clock {
  display: none;
  color: var(--ink);
  font-weight: 500;
}

.rc-fare {
  grid-column: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 3px 7px;
  margin-top: 9px;
  font-size: 0.8125rem;
  line-height: 1.38;
  font-weight: 600;
  color: #ececf0;
  min-width: 0;
}

.rc-fare-dot {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: #82828d;
  flex-shrink: 0;
}

.rc-status {
  font-size: 0.75rem;
  line-height: 1.41;
  font-weight: 500;
  font-style: normal;
}

.rc-status.is-open {
  color: #81dfb2;
}

.rc-status.is-upcoming {
  color: #90c4ff;
}

.rc-status.is-limited {
  color: #ffd17c;
}

.rc-status.is-sold_out {
  color: #ff8793;
}

.rc-status.is-finished,
.rc-status.is-closed {
  color: var(--muted);
}

.rc-save {
  width: 44px;
  height: 44px;
  display: grid;
  place-items: center;
  padding: 0;
  border: none;
  background: none;
  border-radius: 10px;
  color: #cdced9;
  cursor: pointer;
  transition: color 200ms ease;
}

.rc-save:hover:not(:disabled) {
  color: var(--ink);
}

.rc-save.is-saved {
  color: #ff657a;
}

.rc-save:disabled {
  cursor: wait;
  opacity: 0.68;
}

.rc-save:focus-visible {
  outline: 2px solid #9ccfff;
  outline-offset: 2px;
}

.rc-save-error {
  grid-column: 1 / -1;
  margin: 8px 0 0 60px;
  font-size: 0.75rem;
  color: var(--danger);
}

.rc-extra {
  grid-column: 1 / -1;
  display: grid;
  grid-template-rows: 0fr;
  transition: grid-template-rows 320ms cubic-bezier(0.22, 1, 0.36, 1);
}

.rc-row.is-expanded .rc-extra {
  grid-template-rows: 1fr;
}

.rc-extra-clip {
  overflow: hidden;
  opacity: 0;
  transform: translateY(-5px);
  transition:
    opacity 160ms ease,
    transform 250ms cubic-bezier(0.22, 1, 0.36, 1);
}

.rc-row.is-expanded .rc-extra-clip {
  opacity: 1;
  transform: none;
  transition-delay: 60ms;
}

.rc-details {
  font-size: 0.8125rem;
  line-height: 1.46;
  margin: 14px 0 0 60px;
  padding-top: 12px;
  border-top: 1px solid #ffffff12;
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.rc-detail-pair {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  gap: 6px 12px;
  align-items: baseline;
}

.rc-details dt {
  color: var(--muted);
  font-weight: 400;
}

.rc-details dd {
  margin: 0;
  text-align: right;
  color: var(--ink);
  font-weight: 500;
  overflow-wrap: anywhere;
}

.rc-extra-actions {
  margin: 10px 0 0 60px;
  display: flex;
  justify-content: flex-end;
}

.rc-detail-link {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 0 4px;
  font-size: 0.8125rem;
  font-weight: 700;
  color: #ff657a;
  text-decoration: none;
  border-radius: 8px;
}

.rc-detail-link:hover {
  text-decoration: underline;
  text-underline-offset: 4px;
}

.rc-detail-link:focus-visible {
  outline: 2px solid #9ccfff;
  outline-offset: 2px;
}

@container raceAgenda (width < 370px) {
  .rc-row {
    padding-inline: 12px;
  }

  .rc-open {
    grid-template-columns: 2.375rem minmax(0, 1fr);
    column-gap: 8px;
  }

  .rc-day {
    font-size: 1.6875rem;
  }

  .rc-title {
    font-size: 1rem;
  }

  .rc-fare-dot {
    display: none;
  }

  .rc-fare {
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }

  .rc-save-error,
  .rc-details,
  .rc-extra-actions {
    margin-left: 0;
  }
}

@container raceAgenda (width >= 900px) {
  .rc-row {
    padding-inline: 24px;
  }

  .rc-open {
    grid-template-columns: 4.25rem minmax(0, 1fr) 9.6875rem 11.25rem;
    grid-template-areas:
      'date title km fare'
      'date city km fare';
    column-gap: 16px;
    align-items: center;
  }

  .rc-date {
    grid-area: date;
    grid-row: 1 / span 2;
    padding-top: 0;
  }

  .rc-title {
    grid-area: title;
    align-self: end;
  }

  .rc-meta {
    display: contents;
  }

  .rc-city {
    grid-area: city;
    align-self: start;
    margin-top: 4px;
    font-size: 0.8125rem;
    line-height: 1.38;
    color: var(--muted);
  }

  .rc-meta-sep {
    display: none;
  }

  .rc-km-col {
    grid-area: km;
    display: flex;
    flex-direction: column;
    gap: 2px;
    font-size: 0.8125rem;
    line-height: 1.38;
  }

  .rc-desktop-clock {
    display: block;
  }

  .rc-km {
    color: var(--muted);
  }

  .rc-fare {
    grid-area: fare;
    margin-top: 0;
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }

  .rc-fare-dot {
    display: none;
  }

  .rc-save-error,
  .rc-details,
  .rc-extra-actions {
    margin-left: 5.25rem;
  }
}

[data-motion='reduced'] .rc-open,
[data-motion='reduced'] .rc-extra,
[data-motion='reduced'] .rc-extra-clip,
[data-motion='reduced'] .rc-save,
[data-motion='reduced'] .rc-row-wash,
[data-motion='reduced'] .rc-row-photo-img {
  transition: none !important;
}

@media (prefers-reduced-motion: reduce) {
  .rc-open,
  .rc-extra,
  .rc-extra-clip,
  .rc-save,
  .rc-row-wash,
  .rc-row-photo-img {
    transition: none !important;
  }
}
</style>
