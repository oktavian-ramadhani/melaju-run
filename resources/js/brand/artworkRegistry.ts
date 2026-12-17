export type ArtworkCategory =
  | 'surakarta-heritage'
  | 'local-culture'
  | 'running-community'
  | 'trail-running'
  | 'indonesian-culinary'
  | 'experimental-sports'
  | (string & {});

export interface ArtworkEntry {
  id: string;
  title: string;
  source: string;
  splashSource: string;
  category: ArtworkCategory;
  categoryLabel: string;
  focalPoint: string;
  scale: number;
  enabled: boolean;
  priority: number;
  artist: string;
  campaign?: string;
  eventSlug?: string;
  mediaType?: 'illustration' | 'photo';
}

export interface ArtworkSelectionOptions {
  count: number;
  category?: ArtworkCategory | 'all';
  campaign?: string;
  finalArtworkId?: string | null;
}

const BASE_ARTWORKS: ArtworkEntry[] = [
  {
    id: 'budaya-01',
    title: 'Batik Parang Motion',
    source: '/images/artwork/budaya-01.webp',
    splashSource: '/images/artwork/splash/budaya-01.webp',
    category: 'local-culture',
    categoryLabel: 'Local Culture',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 100,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'budaya-02',
    title: 'Wayang Pacu Senja',
    source: '/images/artwork/budaya-02.webp',
    splashSource: '/images/artwork/splash/budaya-02.webp',
    category: 'local-culture',
    categoryLabel: 'Local Culture',
    focalPoint: '50% 45%',
    scale: 1.08,
    enabled: true,
    priority: 95,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'budaya-03',
    title: 'Topeng Irama Lari',
    source: '/images/artwork/budaya-03.webp',
    splashSource: '/images/artwork/splash/budaya-03.webp',
    category: 'local-culture',
    categoryLabel: 'Local Culture',
    focalPoint: '50% 44%',
    scale: 1.08,
    enabled: true,
    priority: 90,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'budaya-04',
    title: 'Tenun Nusantara Stride',
    source: '/images/artwork/budaya-04.webp',
    splashSource: '/images/artwork/splash/budaya-04.webp',
    category: 'local-culture',
    categoryLabel: 'Local Culture',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 88,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'komunitas-01',
    title: 'Minggu Pagi Pelari Kota',
    source: '/images/artwork/komunitas-01.webp',
    splashSource: '/images/artwork/splash/komunitas-01.webp',
    category: 'running-community',
    categoryLabel: 'Running Community',
    focalPoint: '50% 42%',
    scale: 1.08,
    enabled: true,
    priority: 100,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'komunitas-02',
    title: 'Ritme Pace Kelompok',
    source: '/images/artwork/komunitas-02.webp',
    splashSource: '/images/artwork/splash/komunitas-02.webp',
    category: 'running-community',
    categoryLabel: 'Running Community',
    focalPoint: '50% 46%',
    scale: 1.08,
    enabled: true,
    priority: 94,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'komunitas-03',
    title: 'Cheering Zone Finis',
    source: '/images/artwork/komunitas-03.webp',
    splashSource: '/images/artwork/splash/komunitas-03.webp',
    category: 'running-community',
    categoryLabel: 'Running Community',
    focalPoint: '50% 45%',
    scale: 1.08,
    enabled: true,
    priority: 90,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'komunitas-04',
    title: 'Sepatu Lari Subuh',
    source: '/images/artwork/komunitas-04.webp',
    splashSource: '/images/artwork/splash/komunitas-04.webp',
    category: 'running-community',
    categoryLabel: 'Running Community',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 86,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'lawu-01',
    title: 'Kabut Puncak Lawu',
    source: '/images/artwork/lawu-01.webp',
    splashSource: '/images/artwork/splash/lawu-01.webp',
    category: 'trail-running',
    categoryLabel: 'Trail Running',
    focalPoint: '50% 45%',
    scale: 1.08,
    enabled: true,
    priority: 98,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'lawu-02',
    title: 'Jalur Tanjakan Pinus',
    source: '/images/artwork/lawu-02.webp',
    splashSource: '/images/artwork/splash/lawu-02.webp',
    category: 'trail-running',
    categoryLabel: 'Trail Running',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 92,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'lawu-03',
    title: 'Punggungan Sabana',
    source: '/images/artwork/lawu-03.webp',
    splashSource: '/images/artwork/splash/lawu-03.webp',
    category: 'trail-running',
    categoryLabel: 'Trail Running',
    focalPoint: '50% 44%',
    scale: 1.08,
    enabled: true,
    priority: 89,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'lawu-04',
    title: 'Kontur Elevasi Ultra',
    source: '/images/artwork/lawu-04.webp',
    splashSource: '/images/artwork/splash/lawu-04.webp',
    category: 'trail-running',
    categoryLabel: 'Trail Running',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 85,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'solo-01',
    title: 'Koridor Slamet Riyadi',
    source: '/images/artwork/solo-01.webp',
    splashSource: '/images/artwork/splash/solo-01.webp',
    category: 'surakarta-heritage',
    categoryLabel: 'Surakarta Heritage',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 99,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'solo-02',
    title: 'Gapura Keraton Pagi',
    source: '/images/artwork/solo-02.webp',
    splashSource: '/images/artwork/splash/solo-02.webp',
    category: 'surakarta-heritage',
    categoryLabel: 'Surakarta Heritage',
    focalPoint: '50% 46%',
    scale: 1.08,
    enabled: true,
    priority: 93,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'solo-03',
    title: 'Becak & Pelari Kota',
    source: '/images/artwork/solo-03.webp',
    splashSource: '/images/artwork/splash/solo-03.webp',
    category: 'surakarta-heritage',
    categoryLabel: 'Surakarta Heritage',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 90,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'solo-04',
    title: 'Pasar Gede Fajar',
    source: '/images/artwork/solo-04.webp',
    splashSource: '/images/artwork/splash/solo-04.webp',
    category: 'surakarta-heritage',
    categoryLabel: 'Surakarta Heritage',
    focalPoint: '50% 46%',
    scale: 1.08,
    enabled: true,
    priority: 87,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'grafis-01',
    title: 'Neon Sprint Poster',
    source: '/images/artwork/grafis-01.webp',
    splashSource: '/images/artwork/splash/grafis-01.webp',
    category: 'experimental-sports',
    categoryLabel: 'Experimental Sports Graphics',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 97,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'grafis-02',
    title: 'Halftone Tempo Track',
    source: '/images/artwork/grafis-02.webp',
    splashSource: '/images/artwork/splash/grafis-02.webp',
    category: 'experimental-sports',
    categoryLabel: 'Experimental Sports Graphics',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 91,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'grafis-03',
    title: 'Tipografi Kinetik 5K',
    source: '/images/artwork/grafis-03.webp',
    splashSource: '/images/artwork/splash/grafis-03.webp',
    category: 'experimental-sports',
    categoryLabel: 'Experimental Sports Graphics',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 88,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'grafis-04',
    title: 'Risograph Cadence',
    source: '/images/artwork/grafis-04.webp',
    splashSource: '/images/artwork/splash/grafis-04.webp',
    category: 'experimental-sports',
    categoryLabel: 'Experimental Sports Graphics',
    focalPoint: '50% 50%',
    scale: 1.08,
    enabled: true,
    priority: 85,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'kuliner-01',
    title: 'Es Dawet Setelah Finis',
    source: '/images/artwork/kuliner-01.webp',
    splashSource: '/images/artwork/splash/kuliner-01.webp',
    category: 'indonesian-culinary',
    categoryLabel: 'Indonesian Culinary Culture',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 96,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'kuliner-02',
    title: 'Serabi Pagi Pelari',
    source: '/images/artwork/kuliner-02.webp',
    splashSource: '/images/artwork/splash/kuliner-02.webp',
    category: 'indonesian-culinary',
    categoryLabel: 'Indonesian Culinary Culture',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 90,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'kuliner-03',
    title: 'Teh Tubruk Recovery',
    source: '/images/artwork/kuliner-03.webp',
    splashSource: '/images/artwork/splash/kuliner-03.webp',
    category: 'indonesian-culinary',
    categoryLabel: 'Indonesian Culinary Culture',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 86,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
  {
    id: 'kuliner-04',
    title: 'Nasi Liwet Water Station',
    source: '/images/artwork/kuliner-04.webp',
    splashSource: '/images/artwork/splash/kuliner-04.webp',
    category: 'indonesian-culinary',
    categoryLabel: 'Indonesian Culinary Culture',
    focalPoint: '50% 48%',
    scale: 1.08,
    enabled: true,
    priority: 84,
    artist: 'Melaju Art-01',
    mediaType: 'illustration',
  },
];

const dynamicManifest: ArtworkEntry[] = [...BASE_ARTWORKS];

export function registerArtworks(entries: ArtworkEntry[]): void {
  const byId = new Map(dynamicManifest.map((item) => [item.id, item]));
  for (const entry of entries) {
    byId.set(entry.id, entry);
  }
  dynamicManifest.splice(0, dynamicManifest.length, ...byId.values());
}

export function getArtworkManifest(): ArtworkEntry[] {
  return [...dynamicManifest];
}

export function getEnabledArtworks(filter?: {
  category?: ArtworkCategory | 'all';
  campaign?: string;
}): ArtworkEntry[] {
  return dynamicManifest.filter((entry) => {
    if (!entry.enabled) return false;
    if (filter?.category && filter.category !== 'all' && entry.category !== filter.category) {
      return false;
    }
    if (filter?.campaign && entry.campaign !== filter.campaign) {
      return false;
    }
    return true;
  });
}

export function getArtworkCategories(): Array<{ id: ArtworkCategory; label: string; count: number }> {
  const map = new Map<ArtworkCategory, { label: string; count: number }>();
  for (const item of dynamicManifest) {
    if (!item.enabled) continue;
    const existing = map.get(item.category);
    if (existing) {
      existing.count += 1;
    } else {
      map.set(item.category, { label: item.categoryLabel, count: 1 });
    }
  }
  return Array.from(map.entries()).map(([id, data]) => ({
    id,
    label: data.label,
    count: data.count,
  }));
}

export function shuffleFisherYates<T>(items: T[], rng: () => number = Math.random): T[] {
  const copy = [...items];
  for (let i = copy.length - 1; i > 0; i -= 1) {
    const j = Math.floor(rng() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

export function selectArtworkSequence(options: ArtworkSelectionOptions): ArtworkEntry[] {
  const targetCount = Math.max(1, options.count);
  const pool = getEnabledArtworks({
    category: options.category,
    campaign: options.campaign,
  });

  if (!pool.length) {
    return [];
  }

  let finalArtwork: ArtworkEntry | undefined;
  if (options.finalArtworkId) {
    finalArtwork = pool.find((entry) => entry.id === options.finalArtworkId)
      ?? dynamicManifest.find((entry) => entry.id === options.finalArtworkId);
  }

  const remainingPool = finalArtwork
    ? pool.filter((entry) => entry.id !== finalArtwork?.id)
    : pool;

  const shuffled = shuffleFisherYates(remainingPool);
  const neededBeforeFinal = finalArtwork ? Math.max(0, targetCount - 1) : targetCount;
  const chosen: ArtworkEntry[] = [];
  const unused = [...shuffled];

  while (chosen.length < neededBeforeFinal && unused.length > 0) {
    const prevCategory = chosen.length > 0 ? chosen[chosen.length - 1].category : null;
    const nextDifferentIndex = prevCategory
      ? unused.findIndex((candidate) => candidate.category !== prevCategory)
      : 0;
    const pickIndex = nextDifferentIndex >= 0 ? nextDifferentIndex : 0;
    const [picked] = unused.splice(pickIndex, 1);
    if (picked) {
      chosen.push(picked);
    }
  }

  if (finalArtwork) {
    if (chosen.length > 0 && chosen[chosen.length - 1].category === finalArtwork.category) {
      const swapIdx = chosen.findIndex(
        (candidate, idx) =>
          idx < chosen.length - 1
          && candidate.category !== finalArtwork?.category
          && (idx === 0 || chosen[idx - 1].category !== chosen[chosen.length - 1].category),
      );
      if (swapIdx >= 0) {
        const lastIdx = chosen.length - 1;
        [chosen[swapIdx], chosen[lastIdx]] = [chosen[lastIdx], chosen[swapIdx]];
      }
    }
    chosen.push(finalArtwork);
  }

  return chosen.slice(0, targetCount);
}

export interface PreloadResult {
  loadedIds: string[];
  failedIds: string[];
  timedOut: boolean;
}

export function decodeImageUrl(src: string): Promise<boolean> {
  if (typeof Image === 'undefined') {
    return Promise.resolve(false);
  }
  return new Promise((resolve) => {
    const img = new Image();
    img.decoding = 'async';
    let settled = false;

    const finish = (ok: boolean) => {
      if (settled) return;
      settled = true;
      resolve(ok);
    };

    img.onload = () => {
      if (typeof img.decode === 'function') {
        img.decode().then(() => finish(true)).catch(() => finish(img.naturalWidth > 0));
      } else {
        finish(img.naturalWidth > 0);
      }
    };
    img.onerror = () => finish(false);
    img.src = src;
  });
}

export async function preloadAndDecodeArtworks(
  entries: ArtworkEntry[],
  options: { timeoutMs?: number; useSplashVariant?: boolean } = {},
): Promise<PreloadResult> {
  const timeoutMs = options.timeoutMs ?? 1300;
  const useSplashVariant = options.useSplashVariant ?? true;
  const loadedIds: string[] = [];
  const failedIds: string[] = [];

  if (!entries.length || typeof window === 'undefined') {
    return { loadedIds, failedIds, timedOut: false };
  }

  const tasks = entries.map(async (entry) => {
    const src = useSplashVariant ? entry.splashSource : entry.source;
    const ok = await decodeImageUrl(src);
    if (ok) {
      loadedIds.push(entry.id);
    } else {
      failedIds.push(entry.id);
    }
  });

  let timedOut = false;
  await Promise.race([
    Promise.all(tasks),
    new Promise<void>((resolve) => {
      window.setTimeout(() => {
        timedOut = true;
        resolve();
      }, timeoutMs);
    }),
  ]);

  return { loadedIds, failedIds, timedOut };
}
