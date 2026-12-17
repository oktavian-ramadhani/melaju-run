import type { EventListItem } from '../../types';

export interface ParsedEventDate {
  valid: boolean;
  year: number;
  month: number;
  day: number;
  dayPadded: string;
  monthShort: string;
  monthTitleShort: string;
  monthFull: string;
  weekdayShort: string;
  weekdayFull: string;
  shortDateLabel: string;
  fullDayDateLabel: string;
  filterLabel: string;
  timeLabel: string | null;
  groupKey: string;
  groupLabel: string;
  isoDate: string;
  accessibleDate: string;
}

export interface CalendarMonthFilter {
  key: string;
  label: string;
  count: number;
}

export interface CalendarStatusBadge {
  shortLabel: string;
  fullLabel: string;
  tone: 'open' | 'upcoming' | 'limited' | 'sold_out' | 'finished' | 'closed';
}

const MONTH_MAP: Record<
  string,
  { num: number; short: string; titleShort: string; full: string }
> = {
  jan: { num: 1, short: 'JAN', titleShort: 'Jan', full: 'Januari' },
  januari: { num: 1, short: 'JAN', titleShort: 'Jan', full: 'Januari' },
  feb: { num: 2, short: 'FEB', titleShort: 'Feb', full: 'Februari' },
  februari: { num: 2, short: 'FEB', titleShort: 'Feb', full: 'Februari' },
  mar: { num: 3, short: 'MAR', titleShort: 'Mar', full: 'Maret' },
  maret: { num: 3, short: 'MAR', titleShort: 'Mar', full: 'Maret' },
  apr: { num: 4, short: 'APR', titleShort: 'Apr', full: 'April' },
  april: { num: 4, short: 'APR', titleShort: 'Apr', full: 'April' },
  mei: { num: 5, short: 'MEI', titleShort: 'Mei', full: 'Mei' },
  may: { num: 5, short: 'MEI', titleShort: 'Mei', full: 'Mei' },
  jun: { num: 6, short: 'JUN', titleShort: 'Jun', full: 'Juni' },
  juni: { num: 6, short: 'JUN', titleShort: 'Jun', full: 'Juni' },
  jul: { num: 7, short: 'JUL', titleShort: 'Jul', full: 'Juli' },
  juli: { num: 7, short: 'JUL', titleShort: 'Jul', full: 'Juli' },
  agu: { num: 8, short: 'AGU', titleShort: 'Agu', full: 'Agustus' },
  agt: { num: 8, short: 'AGU', titleShort: 'Agu', full: 'Agustus' },
  agustus: { num: 8, short: 'AGU', titleShort: 'Agu', full: 'Agustus' },
  aug: { num: 8, short: 'AGU', titleShort: 'Agu', full: 'Agustus' },
  sep: { num: 9, short: 'SEP', titleShort: 'Sep', full: 'September' },
  sept: { num: 9, short: 'SEP', titleShort: 'Sep', full: 'September' },
  september: { num: 9, short: 'SEP', titleShort: 'Sep', full: 'September' },
  okt: { num: 10, short: 'OKT', titleShort: 'Okt', full: 'Oktober' },
  oct: { num: 10, short: 'OKT', titleShort: 'Okt', full: 'Oktober' },
  oktober: { num: 10, short: 'OKT', titleShort: 'Okt', full: 'Oktober' },
  nov: { num: 11, short: 'NOV', titleShort: 'Nov', full: 'November' },
  november: { num: 11, short: 'NOV', titleShort: 'Nov', full: 'November' },
  des: { num: 12, short: 'DES', titleShort: 'Des', full: 'Desember' },
  dec: { num: 12, short: 'DES', titleShort: 'Des', full: 'Desember' },
  desember: { num: 12, short: 'DES', titleShort: 'Des', full: 'Desember' },
};

const WEEKDAYS_SHORT_ID = ['Min', 'Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab'];
const WEEKDAYS_FULL_ID = [
  'Minggu',
  'Senin',
  'Selasa',
  'Rabu',
  'Kamis',
  'Jumat',
  'Sabtu',
];

const DATE_PART_RE = /(\d{1,2})\s+([A-Za-z]+)\s+(\d{4})/;
const TIME_PART_RE = /(\d{1,2})[:.](\d{2})(?:\s*(WIB|WITA|WIT))?/i;

export function parseEventCivilDate(rawLabel: string | null | undefined): ParsedEventDate {
  const input = (rawLabel ?? '').trim();
  const dateMatch = input.match(DATE_PART_RE);

  if (!dateMatch) {
    return {
      valid: false,
      year: 0,
      month: 0,
      day: 0,
      dayPadded: '',
      monthShort: '',
      monthTitleShort: '',
      monthFull: '',
      weekdayShort: '',
      weekdayFull: '',
      shortDateLabel: 'Jadwal menyusul',
      fullDayDateLabel: 'Jadwal menyusul',
      filterLabel: 'Jadwal menyusul',
      timeLabel: null,
      groupKey: '9999-99',
      groupLabel: 'Jadwal menyusul',
      isoDate: '',
      accessibleDate: 'Jadwal belum ditentukan',
    };
  }

  const dayNum = Number.parseInt(dateMatch[1], 10);
  const monthInfo = MONTH_MAP[dateMatch[2].toLowerCase()];
  const yearNum = Number.parseInt(dateMatch[3], 10);

  if (
    !monthInfo ||
    !Number.isFinite(dayNum) ||
    dayNum < 1 ||
    dayNum > 31 ||
    !Number.isFinite(yearNum) ||
    yearNum < 2000
  ) {
    return {
      valid: false,
      year: 0,
      month: 0,
      day: 0,
      dayPadded: '',
      monthShort: '',
      monthTitleShort: '',
      monthFull: '',
      weekdayShort: '',
      weekdayFull: '',
      shortDateLabel: 'Jadwal menyusul',
      fullDayDateLabel: 'Jadwal menyusul',
      filterLabel: 'Jadwal menyusul',
      timeLabel: null,
      groupKey: '9999-99',
      groupLabel: 'Jadwal menyusul',
      isoDate: '',
      accessibleDate: 'Jadwal belum ditentukan',
    };
  }

  const dayPadded = String(dayNum).padStart(2, '0');
  const monthPadded = String(monthInfo.num).padStart(2, '0');
  // Hitung hari kalender memakai UTC civil date agar kebal terhadap offset timezone browser.
  const weekdayIdx = new Date(Date.UTC(yearNum, monthInfo.num - 1, dayNum)).getUTCDay();
  const weekdayShort = WEEKDAYS_SHORT_ID[weekdayIdx] ?? '';
  const weekdayFull = WEEKDAYS_FULL_ID[weekdayIdx] ?? '';

  const timeMatch = input.match(TIME_PART_RE);
  let timeLabel: string | null = null;
  if (timeMatch) {
    const hh = timeMatch[1].padStart(2, '0');
    const mm = timeMatch[2].padStart(2, '0');
    const tz = (timeMatch[3] || 'WIB').toUpperCase();
    timeLabel = `${hh}.${mm} ${tz}`;
  }

  return {
    valid: true,
    year: yearNum,
    month: monthInfo.num,
    day: dayNum,
    dayPadded,
    monthShort: monthInfo.short,
    monthTitleShort: monthInfo.titleShort,
    monthFull: monthInfo.full,
    weekdayShort,
    weekdayFull,
    shortDateLabel: `${weekdayShort}, ${dayNum} ${monthInfo.titleShort}`,
    fullDayDateLabel: `${weekdayFull}, ${dayNum} ${monthInfo.full} ${yearNum}`,
    filterLabel: `${monthInfo.titleShort} ${yearNum}`,
    timeLabel,
    groupKey: `${yearNum}-${monthPadded}`,
    groupLabel: `${monthInfo.full} ${yearNum}`,
    isoDate: `${yearNum}-${monthPadded}-${dayPadded}`,
    accessibleDate: `${weekdayFull}, ${dayNum} ${monthInfo.full} ${yearNum}`,
  };
}

export function detectCrossYearMonths(parsedList: readonly ParsedEventDate[]): Set<number> {
  const yearsByMonth = new Map<number, Set<number>>();
  for (const item of parsedList) {
    if (!item.valid) continue;
    let set = yearsByMonth.get(item.month);
    if (!set) {
      set = new Set<number>();
      yearsByMonth.set(item.month, set);
    }
    set.add(item.year);
  }
  const collisions = new Set<number>();
  for (const [month, years] of yearsByMonth.entries()) {
    if (years.size > 1) collisions.add(month);
  }
  return collisions;
}

export function buildMonthFilters(events: readonly EventListItem[]): CalendarMonthFilter[] {
  const buckets = new Map<string, CalendarMonthFilter>();
  for (const ev of events) {
    const parsed = parseEventCivilDate(ev.sessionDateLabel);
    const existing = buckets.get(parsed.groupKey);
    if (existing) {
      existing.count += 1;
    } else {
      buckets.set(parsed.groupKey, {
        key: parsed.groupKey,
        label: parsed.filterLabel,
        count: 1,
      });
    }
  }

  const ordered = Array.from(buckets.values()).sort((a, b) => a.key.localeCompare(b.key));
  return [{ key: 'all', label: 'Semua', count: events.length }, ...ordered];
}

export function formatIdrCompact(amount: number): string {
  if (amount <= 0) return 'Gratis';
  const digits = Math.round(amount).toString();
  const formatted = digits.replace(/\B(?=(\d{3})+(?!\d))/g, '.');
  return `Rp${formatted}`;
}

export function formatCalendarPrice(event: EventListItem): string {
  const cats = event.categories;
  if (!cats || cats.length === 0) {
    return 'Harga belum tersedia';
  }

  const prices = cats.map((cat) => cat.priceIdr);
  const hasFree = prices.some((p) => p <= 0);
  const paidPrices = prices.filter((p) => p > 0);

  if (hasFree && paidPrices.length === 0) {
    return 'Gratis';
  }
  if (hasFree && paidPrices.length > 0) {
    return 'Mulai gratis';
  }

  const minPaid = Math.min(...paidPrices);
  const uniquePaid = new Set(paidPrices);
  if (uniquePaid.size > 1) {
    return `Mulai ${formatIdrCompact(minPaid)}`;
  }
  return formatIdrCompact(minPaid);
}

function formatDistanceLabelFromMeters(meters: number): string {
  if (meters % 1000 === 0) {
    return `${meters / 1000}K`;
  }
  const km = meters / 1000;
  return `${km.toFixed(1).replace('.', ',')}K`;
}

export function formatUniqueDistanceSummary(event: EventListItem): string {
  const cats = event.categories;
  if (!cats || cats.length === 0) {
    return event.categorySummary || '';
  }

  const uniqueMeters = Array.from(
    new Set(cats.map((c) => c.distanceMeters).filter((m) => Number.isFinite(m) && m > 0)),
  ).sort((a, b) => a - b);

  if (uniqueMeters.length > 0) {
    return uniqueMeters.map(formatDistanceLabelFromMeters).join(' \u00B7 ');
  }

  return `${cats.length} kategori`;
}

export function formatOriginalCategories(event: EventListItem): string {
  const cats = event.categories;
  if (!cats || cats.length === 0) {
    return event.categorySummary || 'Belum tersedia';
  }
  return cats
    .map((c) => c.code.trim())
    .filter(Boolean)
    .join(' \u00B7 ');
}

export function resolveCalendarStatus(serverStatus: string): CalendarStatusBadge {
  switch (serverStatus) {
    case 'open':
      return { shortLabel: 'Dibuka', fullLabel: 'Pendaftaran dibuka', tone: 'open' };
    case 'upcoming':
      return { shortLabel: 'Segera dibuka', fullLabel: 'Segera dibuka', tone: 'upcoming' };
    case 'limited':
      return { shortLabel: 'Kuota terbatas', fullLabel: 'Kuota terbatas', tone: 'limited' };
    case 'sold_out':
      return { shortLabel: 'Kuota habis', fullLabel: 'Kuota habis', tone: 'sold_out' };
    case 'finished':
      return { shortLabel: 'Selesai', fullLabel: 'Event selesai', tone: 'finished' };
    default:
      return { shortLabel: 'Ditutup', fullLabel: 'Pendaftaran ditutup', tone: 'closed' };
  }
}
