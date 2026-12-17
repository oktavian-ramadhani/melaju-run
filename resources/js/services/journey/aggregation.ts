import type {
  JourneyCityItem,
  JourneyMedalItem,
  JourneyMonthGroup,
  JourneyPersonalBest,
  JourneySummary,
  MediaAssetRecord,
  RewindChapter,
  RunnerResultRecord,
} from './types';

const MONTHS_FULL_ID = [
  'Januari',
  'Februari',
  'Maret',
  'April',
  'Mei',
  'Juni',
  'Juli',
  'Agustus',
  'September',
  'Oktober',
  'November',
  'Desember',
];

const MONTHS_SHORT_ID = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'Mei',
  'Jun',
  'Jul',
  'Agu',
  'Sep',
  'Okt',
  'Nov',
  'Des',
];

export interface ParsedResultDate {
  valid: boolean;
  year: number;
  month: number;
  day: number;
  monthKey: string;
  monthLabel: string;
  shortDate: string;
  fullDate: string;
}

export function parseCivilResultDate(rawDate: string): ParsedResultDate {
  const match = (rawDate || '').trim().match(/^(\d{4})-(\d{2})-(\d{2})/);
  if (!match) {
    return {
      valid: false,
      year: 0,
      month: 0,
      day: 0,
      monthKey: '0000-00',
      monthLabel: 'Jadwal menyusul',
      shortDate: rawDate || 'Jadwal menyusul',
      fullDate: rawDate || 'Jadwal menyusul',
    };
  }
  const year = Number.parseInt(match[1], 10);
  const month = Number.parseInt(match[2], 10);
  const day = Number.parseInt(match[3], 10);
  const fullMonth = MONTHS_FULL_ID[month - 1] ?? '';
  const shortMonth = MONTHS_SHORT_ID[month - 1] ?? '';

  return {
    valid: true,
    year,
    month,
    day,
    monthKey: `${year}-${String(month).padStart(2, '0')}`,
    monthLabel: `${fullMonth} ${year}`,
    shortDate: `${day} ${shortMonth} ${year}`,
    fullDate: `${day} ${fullMonth} ${year}`,
  };
}

export function deduplicateResults(results: readonly RunnerResultRecord[]): RunnerResultRecord[] {
  const byId = new Map<string, RunnerResultRecord>();
  for (const row of results) {
    const prev = byId.get(row.id);
    if (!prev || (row.revision ?? 1) >= (prev.revision ?? 1)) {
      byId.set(row.id, row);
    }
  }
  return Array.from(byId.values());
}

export function formatDuration(seconds: number | null | undefined): string {
  if (typeof seconds !== 'number' || !Number.isFinite(seconds) || seconds <= 0) {
    return '-';
  }
  const rounded = Math.round(seconds);
  const h = Math.floor(rounded / 3600);
  const m = Math.floor((rounded % 3600) / 60);
  const s = rounded % 60;
  if (h > 0) {
    return `${h}:${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
}

export function formatPace(seconds: number | null | undefined, distanceM: number | null | undefined): string {
  if (
    typeof seconds !== 'number' ||
    !Number.isFinite(seconds) ||
    seconds <= 0 ||
    typeof distanceM !== 'number' ||
    !Number.isFinite(distanceM) ||
    distanceM <= 0
  ) {
    return '-';
  }
  const km = distanceM / 1000;
  const paceSeconds = Math.round(seconds / km);
  const mins = Math.floor(paceSeconds / 60);
  const secs = paceSeconds % 60;
  return `${mins}:${String(secs).padStart(2, '0')}/km`;
}

export function formatDistanceLabelFromMeters(meters: number | null | undefined): string {
  if (typeof meters !== 'number' || !Number.isFinite(meters) || meters <= 0) {
    return '-';
  }
  const km = meters / 1000;
  if (Number.isInteger(km)) {
    return `${km}K`;
  }
  return `${km.toFixed(1).replace('.', ',')}K`;
}

export function formatTotalDistanceKm(totalMeters: number): string {
  if (!Number.isFinite(totalMeters) || totalMeters <= 0) {
    return '0';
  }
  const km = totalMeters / 1000;
  return km.toLocaleString('id-ID', {
    minimumFractionDigits: km % 1 === 0 ? 0 : 1,
    maximumFractionDigits: 2,
  });
}

export function getAuthorizedPhotos(
  mediaRegistry: readonly MediaAssetRecord[],
  ownerId: string,
  photoIds?: readonly string[],
): MediaAssetRecord[] {
  const idSet = photoIds ? new Set(photoIds) : null;
  return mediaRegistry.filter(
    (m) =>
      m.ownerId === ownerId &&
      m.confirmed &&
      m.privateAllowed &&
      !m.revoked &&
      (idSet === null || idSet.has(m.id)),
  );
}

export function aggregateJourney(
  rawResults: readonly RunnerResultRecord[],
  mediaRegistry: readonly MediaAssetRecord[],
  ownerId: string,
  options: { yearFilter?: string; distanceFilterM?: number | null } = {},
): JourneySummary {
  const yearFilter = options.yearFilter ?? 'all';
  const distanceFilterM = options.distanceFilterM ?? null;

  const uniqueResults = deduplicateResults(rawResults);
  const finishedAll = uniqueResults.filter((r) => r.state === 'finished');

  const yearsSet = new Set<string>();
  for (const r of uniqueResults) {
    const parsed = parseCivilResultDate(r.date);
    if (parsed.valid) yearsSet.add(String(parsed.year));
  }
  const availableYears = Array.from(yearsSet).sort((a, b) => b.localeCompare(a));

  const finishedYears = Array.from(
    new Set(
      finishedAll
        .map((r) => parseCivilResultDate(r.date))
        .filter((d) => d.valid)
        .map((d) => String(d.year)),
    ),
  ).sort((a, b) => b.localeCompare(a));
  const latestFinishedYear = finishedYears[0] ?? null;

  const byYearFinished = finishedAll.filter((r) => {
    if (yearFilter === 'all') return true;
    const d = parseCivilResultDate(r.date);
    return d.valid && String(d.year) === yearFilter;
  });

  const upcomingResults = uniqueResults
    .filter((r) => {
      if (r.state !== 'registered' && r.state !== 'paid' && r.state !== 'checked_in' && r.state !== 'rpc_collected') {
        return false;
      }
      if (yearFilter === 'all') return true;
      const d = parseCivilResultDate(r.date);
      return d.valid && String(d.year) === yearFilter;
    })
    .sort((a, b) => a.date.localeCompare(b.date));

  const finishedResults = [...byYearFinished].sort((a, b) => b.date.localeCompare(a.date));

  const uniqueEventIds = new Set(finishedResults.map((r) => r.eventId));
  let totalDistanceM = 0;
  let distanceCoverageCount = 0;
  for (const r of finishedResults) {
    if (typeof r.distanceM === 'number' && r.distanceM > 0) {
      totalDistanceM += r.distanceM;
      distanceCoverageCount += 1;
    }
  }

  const medalSeen = new Set<string>();
  const medals: JourneyMedalItem[] = [];
  for (const r of finishedResults) {
    if (!r.medalId || medalSeen.has(r.medalId)) continue;
    medalSeen.add(r.medalId);
    const parsed = parseCivilResultDate(r.date);
    medals.push({
      medalId: r.medalId,
      resultId: r.id,
      eventName: r.name,
      medalName: r.medalName || `Finisher ${r.name}`,
      year: parsed.valid ? parsed.year : 0,
      distanceLabel: formatDistanceLabelFromMeters(r.distanceM),
      finishTimeLabel: r.netSeconds ? formatDuration(r.netSeconds) : null,
    });
  }

  const cityMap = new Map<string, JourneyCityItem>();
  const chronoAsc = [...finishedResults].sort((a, b) => a.date.localeCompare(b.date));
  for (const r of chronoAsc) {
    if (!r.cityId && !r.city) continue;
    const cid = r.cityId || r.city.toLowerCase();
    const prev = cityMap.get(cid);
    if (prev) {
      prev.finishCount += 1;
      if (!prev.events.includes(r.name)) prev.events.push(r.name);
    } else {
      cityMap.set(cid, {
        cityId: cid,
        city: r.city,
        finishCount: 1,
        events: [r.name],
      });
    }
  }
  const cities = Array.from(cityMap.values());

  // Jarak favorit: frekuensi terbanyak; bila seri ditandai favoriteDistanceTie.
  const distFreq = new Map<number, number>();
  for (const r of finishedResults) {
    if (typeof r.distanceM === 'number' && r.distanceM > 0) {
      distFreq.set(r.distanceM, (distFreq.get(r.distanceM) ?? 0) + 1);
    }
  }
  let favoriteDistanceM: number | null = null;
  let favoriteDistanceTie = false;
  if (distFreq.size > 0) {
    const ranked = Array.from(distFreq.entries()).sort((a, b) => b[1] - a[1]);
    favoriteDistanceM = ranked[0][0];
    favoriteDistanceTie = ranked.length > 1 && ranked[1][1] === ranked[0][1];
  }

  // Personal Best dikelompokkan per (distanceM, raceType, timingKind) yang setara.
  const targetDistance = favoriteDistanceM ?? finishedResults.find((r) => r.distanceM)?.distanceM ?? null;
  let personalBest: JourneyPersonalBest | null = null;
  if (targetDistance) {
    const candidates = finishedResults.filter(
      (r) =>
        r.distanceM === targetDistance &&
        typeof r.netSeconds === 'number' &&
        r.netSeconds > 0,
    );
    const primaryType = candidates[0]?.raceType ?? 'road';
    const primaryTiming = candidates[0]?.timingKind ?? 'net';
    const comparable = candidates.filter(
      (r) => (r.raceType ?? 'road') === primaryType && (r.timingKind ?? 'net') === primaryTiming,
    );
    if (comparable.length > 0) {
      const sortedFastest = [...comparable].sort((a, b) => a.netSeconds! - b.netSeconds!);
      const best = sortedFastest[0];
      const chronoComparable = [...comparable].sort((a, b) => a.date.localeCompare(b.date));
      const earliest = chronoComparable[0];
      let improvementLabel: string | null = null;
      if (comparable.length >= 2 && earliest.netSeconds! > best.netSeconds!) {
        const diffSec = earliest.netSeconds! - best.netSeconds!;
        const diffMin = Math.round(diffSec / 60);
        improvementLabel =
          diffMin >= 1
            ? `Lebih cepat ${diffMin} menit sejak ${earliest.name}`
            : `Lebih cepat ${diffSec} detik sejak ${earliest.name}`;
      }
      personalBest = {
        distanceM: targetDistance,
        distanceLabel: formatDistanceLabelFromMeters(targetDistance),
        raceType: primaryType,
        timingKind: primaryTiming,
        bestSeconds: best.netSeconds!,
        bestTimeLabel: formatDuration(best.netSeconds!),
        paceLabel: formatPace(best.netSeconds!, targetDistance),
        bestEventId: best.eventId,
        bestResultId: best.id,
        bestEventName: best.name,
        bestDateLabel: parseCivilResultDate(best.date).fullDate,
        improvementLabel,
        comparableCount: comparable.length,
      };
    }
  }

  // Filter timeline berdasarkan chip jarak bila aktif
  const timelineSource =
    distanceFilterM !== null
      ? finishedResults.filter((r) => r.distanceM === distanceFilterM)
      : finishedResults;

  const groupMap = new Map<string, JourneyMonthGroup>();
  for (const r of timelineSource) {
    const parsed = parseCivilResultDate(r.date);
    let grp = groupMap.get(parsed.monthKey);
    if (!grp) {
      grp = {
        groupKey: parsed.monthKey,
        groupLabel: parsed.monthLabel,
        items: [],
      };
      groupMap.set(parsed.monthKey, grp);
    }
    grp.items.push(r);
  }

  const allConfirmedPhotoIds = new Set<string>();
  for (const r of finishedResults) {
    const allowed = getAuthorizedPhotos(mediaRegistry, ownerId, r.photoIds);
    for (const p of allowed) allConfirmedPhotoIds.add(p.id);
  }

  return {
    yearFilter,
    distanceFilterM,
    availableYears,
    latestFinishedYear,
    finishesCount: finishedResults.length,
    uniqueEventsCount: uniqueEventIds.size,
    totalDistanceM,
    totalDistanceKmLabel: formatTotalDistanceKm(totalDistanceM),
    distanceCoverageCount,
    medalsCount: medals.length,
    citiesCount: cities.length,
    cities,
    medals,
    favoriteDistanceM,
    favoriteDistanceLabel: favoriteDistanceM ? formatDistanceLabelFromMeters(favoriteDistanceM) : null,
    favoriteDistanceTie,
    personalBest,
    timelineGroups: Array.from(groupMap.values()),
    finishedResults,
    upcomingResults,
    confirmedPhotosCount: allConfirmedPhotoIds.size,
  };
}

export function buildRewindChapters(
  summary: JourneySummary,
  mediaRegistry: readonly MediaAssetRecord[],
  ownerId: string,
  ownerName: string,
  yearLabel: string,
): RewindChapter[] {
  if (summary.finishesCount === 0) {
    return [];
  }

  const finishPhotoIds = summary.finishedResults.flatMap((r) => r.photoIds);
  const authorizedPhotos = getAuthorizedPhotos(mediaRegistry, ownerId, finishPhotoIds);
  const leadPhoto = authorizedPhotos[0]?.url;

  if (summary.finishesCount === 1) {
    const single = summary.finishedResults[0];
    return [
      {
        id: 'intro',
        eyebrow: `Rewind ${yearLabel}`,
        headline: `${ownerName}, ini garis finis pertamamu.`,
        subline: `${single.name} di ${single.city} tercatat resmi dalam perjalananmu.`,
        photoUrl: leadPhoto,
        durationMs: 3600,
      },
      {
        id: 'distance',
        eyebrow: single.city,
        headline: `${summary.totalDistanceKmLabel} km tercapai.`,
        subline: summary.personalBest
          ? `Waktu finis ${summary.personalBest.bestTimeLabel} dengan pace ${summary.personalBest.paceLabel}.`
          : `Diselesaikan pada ${parseCivilResultDate(single.date).fullDate}.`,
        statBig: `${summary.totalDistanceKmLabel} km`,
        durationMs: 4000,
      },
      {
        id: 'closing',
        eyebrow: 'Sampai jumpa di garis start',
        headline: 'Perjalanan baru dimulai.',
        subline: 'Simpan poster tahunan ini atau lanjut jelajahi lomba berikutnya.',
        photoUrl: leadPhoto,
        durationMs: 0,
      },
    ];
  }

  const chapters: RewindChapter[] = [
    {
      id: 'intro',
      eyebrow: `Melaju Rewind ${yearLabel}`,
      headline: `${ownerName}, ingat awalnya?`,
      subline: 'Dari garis start pertama sampai finis terbaru di tahun ini.',
      photoUrl: leadPhoto,
      durationMs: 3500,
    },
    {
      id: 'distance',
      eyebrow: 'Total jarak event',
      headline: `${summary.totalDistanceKmLabel} km melewati ${summary.finishesCount} garis finis.`,
      subline: `${summary.medalsCount} medali resmi masuk ke koleksimu.`,
      statBig: `${summary.totalDistanceKmLabel} km`,
      durationMs: 4000,
    },
  ];

  if (summary.cities.length > 0) {
    chapters.push({
      id: 'cities',
      eyebrow: 'Kota yang dijejak',
      headline: `${summary.cities.map((c) => c.city).join('. ')}.`,
      subline: `${summary.citiesCount} kota menjadi saksi langkahmu sepanjang ${yearLabel}.`,
      statBig: `${summary.citiesCount} kota`,
      durationMs: 4000,
    });
  }

  if (summary.favoriteDistanceLabel && !summary.favoriteDistanceTie) {
    chapters.push({
      id: 'favorite',
      eyebrow: 'Jarak favorit',
      headline: `Kamu paling sering pilih ${summary.favoriteDistanceLabel}.`,
      subline: 'Ritme yang konsisten di setiap lomba pilihanmu.',
      statBig: summary.favoriteDistanceLabel,
      durationMs: 3500,
    });
  }

  if (summary.personalBest) {
    chapters.push({
      id: 'best_time',
      eyebrow: `Catatan terbaik ${summary.personalBest.distanceLabel}`,
      headline: `${summary.personalBest.bestTimeLabel} di ${summary.personalBest.bestEventName}.`,
      subline:
        summary.personalBest.improvementLabel ??
        `Pace rata-rata ${summary.personalBest.paceLabel}.`,
      statBig: summary.personalBest.bestTimeLabel,
      durationMs: 4000,
    });
  }

  if (authorizedPhotos.length > 0) {
    chapters.push({
      id: 'memories',
      eyebrow: 'Kenangan terpilih',
      headline: 'Masih ingat momen ini?',
      subline: 'Dokumentasi terkonfirmasi dari lomba yang kamu selesaikan.',
      memoryUrls: authorizedPhotos.slice(0, 3).map((p) => p.url),
      durationMs: 5000,
    });
  }

  chapters.push({
    id: 'closing',
    eyebrow: `Rewind ${yearLabel}`,
    headline: 'Sampai jumpa di garis start berikutnya.',
    subline: `${summary.finishesCount} finis, ${summary.totalDistanceKmLabel} km, ${summary.citiesCount} kota.`,
    photoUrl: leadPhoto,
    durationMs: 0,
  });

  return chapters;
}
