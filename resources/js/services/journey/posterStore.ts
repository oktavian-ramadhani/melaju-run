import { reactive } from 'vue';
import {
  createDefaultPosterConfig,
  DEMO_MEDIA_REGISTRY,
  OKTAVIAN_PORTRAIT_ASSET,
  STANDARD_DEMO_ACCOUNT_EMAIL,
} from './demoFixture';
import type {
  MediaAssetRecord,
  PosterBackgroundKind,
  PosterFilterKey,
  ProfilePosterConfig,
  RunnerIdentityProfile,
  RunnerResultRecord,
} from './types';
import type { SharedUser, TicketCardData } from '../../types';

const POSTER_STORAGE_PREFIX = 'melaju_profile_poster_v4_';
const UPLOADED_MEDIA_STORAGE_PREFIX = 'melaju_poster_media_v1_';
const RUNNER_MEMORIES_STORAGE_PREFIX = 'melaju_runner_memories_v1_';
const RECAP_COVER_STORAGE_PREFIX = 'melaju_recap_covers_v1_';
const SESSION_DEMO_PREF_KEY = 'melaju_journey_use_demo_v1';

const sessionLocalMedia = new Map<string, MediaAssetRecord>();
const sessionRunnerMemories = new Map<string, MediaAssetRecord[]>();

interface PendingBannerDraftHandoff {
  assetId: string;
  returnTo: string;
  sourceResultId: string;
}

const transientState = reactive<{
  pendingBannerDraft: PendingBannerDraftHandoff | null;
  revisionTick: number;
  lastSaveNotice: string | null;
}>({
  pendingBannerDraft: null,
  revisionTick: 0,
  lastSaveNotice: null,
});

export function bumpJourneyStateRevision() {
  transientState.revisionTick += 1;
}

export function getJourneyRevisionTick(): number {
  return transientState.revisionTick;
}

export function setLastProfileSaveNotice(msg: string | null) {
  transientState.lastSaveNotice = msg;
}

export function consumeLastProfileSaveNotice(): string | null {
  const msg = transientState.lastSaveNotice;
  transientState.lastSaveNotice = null;
  return msg;
}

export function setPendingBannerDraft(handoff: PendingBannerDraftHandoff) {
  transientState.pendingBannerDraft = handoff;
}

export function peekPendingBannerDraft(): PendingBannerDraftHandoff | null {
  return transientState.pendingBannerDraft;
}

export function consumePendingBannerDraft(): PendingBannerDraftHandoff | null {
  const val = transientState.pendingBannerDraft;
  transientState.pendingBannerDraft = null;
  return val;
}

export function clearPendingBannerDraft() {
  transientState.pendingBannerDraft = null;
}

function loadPersistedServerMedia(ownerId: string): MediaAssetRecord[] {
  if (typeof window === 'undefined') return [];
  try {
    const raw = window.localStorage.getItem(`${UPLOADED_MEDIA_STORAGE_PREFIX}${ownerId}`);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? (parsed as MediaAssetRecord[]) : [];
  } catch {
    return [];
  }
}

function savePersistedServerMedia(ownerId: string, item: MediaAssetRecord) {
  if (typeof window === 'undefined') return;
  try {
    const list = loadPersistedServerMedia(ownerId).filter((m) => m.id !== item.id);
    list.unshift(item);
    window.localStorage.setItem(
      `${UPLOADED_MEDIA_STORAGE_PREFIX}${ownerId}`,
      JSON.stringify(list.slice(0, 12)),
    );
  } catch {
    // Ignore storage quota issues
  }
}

export function loadRunnerMemoryPhotos(ownerId: string): MediaAssetRecord[] {
  const byId = new Map<string, MediaAssetRecord>();
  const inMemory = sessionRunnerMemories.get(ownerId) ?? [];
  for (const item of inMemory) {
    if (item && item.ownerId === ownerId && item.confirmed && !item.revoked) {
      byId.set(item.id, item);
    }
  }
  if (typeof window !== 'undefined') {
    try {
      const raw = window.localStorage.getItem(`${RUNNER_MEMORIES_STORAGE_PREFIX}${ownerId}`);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (Array.isArray(parsed)) {
          for (const item of parsed as MediaAssetRecord[]) {
            if (item && item.ownerId === ownerId && item.confirmed && !item.revoked && !byId.has(item.id)) {
              byId.set(item.id, item);
            }
          }
        }
      }
    } catch {
      // Ignore storage restriction
    }
  }
  return Array.from(byId.values());
}

export function addRunnerMemoryPhoto(ownerId: string, item: MediaAssetRecord): MediaAssetRecord {
  const normalized: MediaAssetRecord = {
    ...item,
    ownerId,
    confirmed: true,
    privateAllowed: true,
  };
  sessionLocalMedia.set(normalized.id, normalized);
  const existingMem = (sessionRunnerMemories.get(ownerId) ?? []).filter((m) => m.id !== normalized.id);
  sessionRunnerMemories.set(ownerId, [normalized, ...existingMem].slice(0, 24));

  if (typeof window !== 'undefined' && normalized.url.startsWith('/profile/poster/media/')) {
    try {
      const current = loadRunnerMemoryPhotos(ownerId).filter(
        (m) => m.id !== normalized.id && m.url.startsWith('/profile/poster/media/'),
      );
      window.localStorage.setItem(
        `${RUNNER_MEMORIES_STORAGE_PREFIX}${ownerId}`,
        JSON.stringify([normalized, ...current].slice(0, 24)),
      );
    } catch {
      // Ignore storage quota failure
    }
  }
  bumpJourneyStateRevision();
  return normalized;
}

export function removeRunnerMemoryPhoto(ownerId: string, assetId: string) {
  sessionLocalMedia.delete(assetId);
  const nextMem = (sessionRunnerMemories.get(ownerId) ?? []).filter((m) => m.id !== assetId);
  sessionRunnerMemories.set(ownerId, nextMem);
  if (typeof window !== 'undefined') {
    try {
      const storedRaw = window.localStorage.getItem(`${RUNNER_MEMORIES_STORAGE_PREFIX}${ownerId}`);
      if (storedRaw) {
        const parsed = JSON.parse(storedRaw) as MediaAssetRecord[];
        const next = parsed.filter((m) => m.id !== assetId);
        window.localStorage.setItem(`${RUNNER_MEMORIES_STORAGE_PREFIX}${ownerId}`, JSON.stringify(next));
      }
    } catch {
      // Ignore storage restriction
    }
  }
  bumpJourneyStateRevision();
}

export function registerUploadedCutoutMedia(
  ownerId: string,
  payload: {
    id: string;
    title: string;
    originalUrl: string;
    cutoutUrl: string | null;
  },
): MediaAssetRecord {
  const record: MediaAssetRecord = {
    id: payload.id,
    ownerId,
    eventId: 'uploaded',
    eventName: 'Kenangan Melaju',
    title: payload.title || 'Foto poster pelari',
    url: payload.originalUrl,
    cutoutUrl: payload.cutoutUrl,
    source: 'local_upload',
    confirmed: true,
    privateAllowed: true,
    exportAllowed: true,
  };
  sessionLocalMedia.set(record.id, record);
  if (payload.originalUrl.startsWith('/profile/poster/media/')) {
    savePersistedServerMedia(ownerId, record);
  }
  bumpJourneyStateRevision();
  return record;
}

export function registerSessionLocalMedia(
  ownerId: string,
  file: File,
  eventName = 'Kenangan Melaju',
): MediaAssetRecord {
  const id = `local-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
  const url = URL.createObjectURL(file);
  const record: MediaAssetRecord = {
    id,
    ownerId,
    eventId: 'local',
    eventName,
    title: file.name || 'Unggahan lokal',
    url,
    cutoutUrl: null,
    source: 'local_upload',
    confirmed: true,
    privateAllowed: true,
    exportAllowed: true,
  };
  sessionLocalMedia.set(id, record);
  return record;
}

export function getSessionLocalMediaList(ownerId: string): MediaAssetRecord[] {
  const persisted = loadPersistedServerMedia(ownerId);
  const byId = new Map<string, MediaAssetRecord>();
  for (const item of persisted) {
    if (item.ownerId === ownerId) byId.set(item.id, item);
  }
  for (const item of loadRunnerMemoryPhotos(ownerId)) {
    if (item.ownerId === ownerId) byId.set(item.id, item);
  }
  for (const item of sessionLocalMedia.values()) {
    if (item.ownerId === ownerId) byId.set(item.id, item);
  }
  return Array.from(byId.values());
}

export function resolveMediaAsset(
  assetId: string | null | undefined,
  ownerId: string,
): MediaAssetRecord | null {
  if (!assetId) return null;
  const local = sessionLocalMedia.get(assetId);
  if (local && local.ownerId === ownerId) {
    return local;
  }
  const persisted = loadPersistedServerMedia(ownerId).find((m) => m.id === assetId);
  if (persisted) return persisted;
  const memory = loadRunnerMemoryPhotos(ownerId).find((m) => m.id === assetId);
  if (memory) return memory;
  if (assetId === OKTAVIAN_PORTRAIT_ASSET.id || assetId === 'demo-photo-oktavian-108') {
    return { ...OKTAVIAN_PORTRAIT_ASSET, ownerId };
  }
  const demo = DEMO_MEDIA_REGISTRY.find(
    (m) => m.id === assetId && m.confirmed && m.privateAllowed && !m.revoked,
  );
  return demo ?? null;
}

export function listSelectableMedia(ownerId: string, isStandardAccount: boolean): MediaAssetRecord[] {
  const byId = new Map<string, MediaAssetRecord>();
  for (const item of getSessionLocalMediaList(ownerId)) {
    byId.set(item.id, item);
  }
  if (isStandardAccount) {
    byId.set(OKTAVIAN_PORTRAIT_ASSET.id, { ...OKTAVIAN_PORTRAIT_ASSET, ownerId });
  }
  return Array.from(byId.values());
}

const VALID_FILTERS = new Set<PosterFilterKey>([
  'natural',
  'cinematic',
  'warm_film',
  'midnight',
  'monochrome',
]);

const VALID_BG_KINDS = new Set<PosterBackgroundKind>(['photo', 'dynamic', 'preset', 'solid']);

export function loadSavedPosterConfig(
  ownerId: string,
  isStandardAccount = false,
): ProfilePosterConfig {
  const fallback = createDefaultPosterConfig(ownerId, { isStandardAccount });
  if (typeof window === 'undefined') return fallback;
  try {
    const raw = window.localStorage.getItem(`${POSTER_STORAGE_PREFIX}${ownerId}`);
    if (!raw) return fallback;
    const parsed = JSON.parse(raw) as Partial<ProfilePosterConfig>;
    if (!parsed || typeof parsed !== 'object') return fallback;

    const subjectAssetId = parsed.subject?.assetId ?? fallback.subject.assetId;
    const persistedOwned = loadPersistedServerMedia(ownerId).some((m) => m.id === subjectAssetId);
    const validSubjectId =
      subjectAssetId &&
      subjectAssetId.startsWith('local-') &&
      !sessionLocalMedia.has(subjectAssetId) &&
      !persistedOwned
        ? fallback.subject.assetId
        : subjectAssetId;

    const rawKind = parsed.background?.kind as PosterBackgroundKind | undefined;
    const bgKind: PosterBackgroundKind =
      rawKind && VALID_BG_KINDS.has(rawKind) ? rawKind : fallback.background.kind;

    const rawFilter = parsed.filter as PosterFilterKey | undefined;
    const filter: PosterFilterKey =
      rawFilter && VALID_FILTERS.has(rawFilter) ? rawFilter : fallback.filter;

    return {
      schemaVersion: 2,
      ownerId,
      revision: typeof parsed.revision === 'number' ? parsed.revision : fallback.revision,
      theme: parsed.theme ?? fallback.theme,
      typeStyle: parsed.typeStyle ?? fallback.typeStyle,
      headlineText:
        typeof parsed.headlineText === 'string' ? parsed.headlineText : fallback.headlineText,
      headlineY:
        typeof parsed.headlineY === 'number' ? parsed.headlineY : fallback.headlineY,
      depthEffect:
        typeof parsed.depthEffect === 'boolean' ? parsed.depthEffect : fallback.depthEffect,
      filter,
      effects: {
        grain: parsed.effects?.grain ?? fallback.effects.grain,
        glow: parsed.effects?.glow ?? fallback.effects.glow,
        shadow: parsed.effects?.shadow ?? fallback.effects.shadow,
      },
      background: {
        kind: bgKind,
        assetId: parsed.background?.assetId ?? fallback.background.assetId,
        solidColor: parsed.background?.solidColor,
        blur: Boolean(parsed.background?.blur),
      },
      subject: {
        assetId: validSubjectId,
        mode: parsed.subject?.mode ?? fallback.subject.mode,
        x: typeof parsed.subject?.x === 'number' ? parsed.subject.x : fallback.subject.x,
        y: typeof parsed.subject?.y === 'number' ? parsed.subject.y : fallback.subject.y,
        zoom: typeof parsed.subject?.zoom === 'number' ? parsed.subject.zoom : fallback.subject.zoom,
      },
      stickers: Array.isArray(parsed.stickers) ? parsed.stickers.slice(0, 2) : fallback.stickers,
      motion: parsed.motion === 'static' ? 'static' : 'subtle',
      visibility: parsed.visibility === 'preview' ? 'preview' : 'private',
    };
  } catch {
    return fallback;
  }
}

export function savePosterConfig(
  config: ProfilePosterConfig,
  expectedRevision?: number,
): { ok: true; saved: ProfilePosterConfig } | { ok: false; conflict: boolean; message: string } {
  if (typeof window === 'undefined') {
    return { ok: false, conflict: false, message: 'Penyimpanan lokal tidak tersedia.' };
  }
  const current = loadSavedPosterConfig(config.ownerId);
  if (typeof expectedRevision === 'number' && current.revision !== expectedRevision) {
    return {
      ok: false,
      conflict: true,
      message: 'Versi tampilan berubah di sesi lain. Muat ulang versi terbaru atau simpan draf ini.',
    };
  }
  const next: ProfilePosterConfig = {
    ...config,
    schemaVersion: 2,
    revision: current.revision + 1,
  };
  try {
    window.localStorage.setItem(`${POSTER_STORAGE_PREFIX}${config.ownerId}`, JSON.stringify(next));
    bumpJourneyStateRevision();
    return { ok: true, saved: next };
  } catch {
    return { ok: false, conflict: false, message: 'Gagal menyimpan ke penyimpanan peramban.' };
  }
}

export function loadRecapCoverOverrides(ownerId: string): Record<string, string> {
  if (typeof window === 'undefined') return {};
  try {
    const raw = window.localStorage.getItem(`${RECAP_COVER_STORAGE_PREFIX}${ownerId}`);
    if (!raw) return {};
    return JSON.parse(raw) as Record<string, string>;
  } catch {
    return {};
  }
}

export function setRecapCoverOverride(ownerId: string, resultId: string, assetId: string) {
  if (typeof window === 'undefined') return;
  const current = loadRecapCoverOverrides(ownerId);
  current[resultId] = assetId;
  try {
    window.localStorage.setItem(`${RECAP_COVER_STORAGE_PREFIX}${ownerId}`, JSON.stringify(current));
    bumpJourneyStateRevision();
  } catch {
    // Ignore quota failure
  }
}

export function getDemoJourneyPreference(defaultDemo: boolean): boolean {
  if (typeof window === 'undefined') return defaultDemo;
  try {
    const raw = window.sessionStorage.getItem(SESSION_DEMO_PREF_KEY);
    if (raw === 'demo') return true;
    if (raw === 'account') return false;
  } catch {
    // Ignore storage restriction
  }
  return defaultDemo;
}

export function setDemoJourneyPreference(useDemo: boolean) {
  if (typeof window === 'undefined') return;
  try {
    window.sessionStorage.setItem(SESSION_DEMO_PREF_KEY, useDemo ? 'demo' : 'account');
    bumpJourneyStateRevision();
  } catch {
    // Ignore storage restriction
  }
}

export function buildRealResultsFromTickets(
  tickets: readonly TicketCardData[],
): RunnerResultRecord[] {
  return tickets.map((tk) => ({
    id: `reg-${tk.id}`,
    eventId: `ev-${tk.eventId}`,
    name: tk.eventName,
    date: tk.sessionDateLabel,
    cityId: tk.city.toLowerCase(),
    city: tk.city,
    distanceM: tk.distanceMeters,
    categoryLabel: tk.categoryCode,
    raceType: 'road',
    timingKind: 'net',
    state: tk.finishStatus === 'finished' && tk.resultPublished ? 'finished' : 'registered',
    netSeconds: null,
    medalId: tk.finishStatus === 'finished' && tk.resultPublished ? `med-${tk.id}` : null,
    medalName: tk.medalLabel ?? undefined,
    photoIds: [],
    revision: 1,
    source: 'official',
  }));
}

export function resolveActiveJourneyContext(options: {
  authUser: SharedUser | null;
  demoEnabled: boolean;
  historyTickets?: readonly TicketCardData[];
}): {
  identity: RunnerIdentityProfile;
  results: RunnerResultRecord[];
  mediaRegistry: MediaAssetRecord[];
  isDemoData: boolean;
  isStandardAccount: boolean;
} {
  const u = options.authUser;
  const email = u?.email?.toLowerCase() ?? '';
  const isStandardAccount =
    email === STANDARD_DEMO_ACCOUNT_EMAIL || email === 'surel.oktavianramadhan@gmail.com';
  const ownerId = u ? `user-${u.id}` : 'guest-empty';

  const resolvedRunningType =
    u && u.runningType !== null && u.runningType !== undefined
      ? u.runningType
      : u?.terrainPreference === 'trail'
        ? 'Trail Runner'
        : 'Road Runner';
  const resolvedFavoriteCategory =
    u && u.distancePreferences.length > 0
      ? u.distancePreferences[0]
      : u && u.runningType !== null && u.runningType !== undefined
        ? ''
        : '5K';
  const resolvedBio =
    u && u.runnerBio !== null && u.runnerBio !== undefined
      ? u.runnerBio
      : isStandardAccount
        ? 'Pace boleh 11:11, dokumentasi harus cinematic.'
        : '';

  const identity: RunnerIdentityProfile = {
    ownerId,
    displayName: u?.displayName || 'Oktavian Ramadhani',
    initials: u?.initials || 'OR',
    runningType: resolvedRunningType,
    city: u ? u.city || '' : 'Surakarta',
    favoriteCategory: resolvedFavoriteCategory,
    bio: resolvedBio,
    isDemoData: false,
  };

  return {
    identity,
    results: options.historyTickets ? buildRealResultsFromTickets(options.historyTickets) : [],
    mediaRegistry: getSessionLocalMediaList(ownerId),
    isDemoData: false,
    isStandardAccount,
  };
}
