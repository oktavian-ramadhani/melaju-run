export type PosterThemeKey = 'sky' | 'asphalt' | 'summit' | 'velocity' | 'sunrise' | 'minimal';
export type PosterTypeStyle = 'rounded' | 'bold' | 'condensed' | 'serif';
export type PosterStickerKey = 'medal' | 'fire' | 'shoe' | 'mountain' | 'flag';
export type PosterFilterKey = 'natural' | 'cinematic' | 'warm_film' | 'midnight' | 'monochrome';
export type PosterBackgroundKind = 'photo' | 'dynamic' | 'preset' | 'solid';

export interface DynamicColorPalette {
  topColor: string;
  bottomColor: string;
  accentColor: string;
  solidColor: string;
  isLight: boolean;
}

export type ResultState =
  | 'finished'
  | 'registered'
  | 'paid'
  | 'checked_in'
  | 'rpc_collected'
  | 'dns'
  | 'dnf'
  | 'cancelled'
  | 'refunded';

export type RaceType = 'road' | 'trail';
export type TimingKind = 'net' | 'gun' | 'personal';

export interface RunnerResultRecord {
  id: string;
  eventId: string;
  name: string;
  date: string;
  cityId: string;
  city: string;
  distanceM: number | null;
  categoryLabel?: string;
  raceType?: RaceType;
  timingKind?: TimingKind;
  state: ResultState;
  netSeconds: number | null;
  medalId: string | null;
  medalName?: string;
  photoIds: string[];
  revision?: number;
  source?: 'demo' | 'official' | 'personal';
}

export interface MediaAssetRecord {
  id: string;
  ownerId: string;
  eventId: string;
  eventName: string;
  title: string;
  url: string;
  cutoutUrl?: string | null;
  source: 'demo' | 'saved_memory' | 'ai_candidate' | 'local_upload';
  confirmed: boolean;
  privateAllowed: boolean;
  exportAllowed: boolean;
  revoked?: boolean;
}

export interface PosterStickerItem {
  key: PosterStickerKey;
  x: number;
  y: number;
  scale: number;
  rotation: number;
}

export interface ProfilePosterConfig {
  schemaVersion: number;
  ownerId: string;
  revision: number;
  theme: PosterThemeKey;
  typeStyle: PosterTypeStyle;
  headlineText?: string;
  headlineY: number;
  depthEffect: boolean;
  filter: PosterFilterKey;
  effects: {
    grain: boolean;
    glow: boolean;
    shadow: boolean;
  };
  background: {
    kind: PosterBackgroundKind;
    assetId: string | null;
    solidColor?: string;
    blur?: boolean;
  };
  subject: {
    assetId: string | null;
    mode: 'cutout' | 'portrait' | 'original';
    x: number;
    y: number;
    zoom: number;
  };
  stickers: PosterStickerItem[];
  motion: 'subtle' | 'static';
  visibility: 'private' | 'preview';
}

export interface PosterThemePreset {
  key: PosterThemeKey;
  label: string;
  desc: string;
  topColor: string;
  bottomColor: string;
  accentColor: string;
  haloColor: string;
  isLightHeader: boolean;
  showHalo: boolean;
}

export interface RunnerIdentityProfile {
  ownerId: string;
  displayName: string;
  initials: string;
  runningType: string;
  city: string;
  favoriteCategory: string;
  bio: string;
  isDemoData: boolean;
}

export interface JourneyCityItem {
  cityId: string;
  city: string;
  finishCount: number;
  events: string[];
}

export interface JourneyMedalItem {
  medalId: string;
  resultId: string;
  eventName: string;
  medalName: string;
  year: number;
  distanceLabel: string;
  finishTimeLabel: string | null;
}

export interface JourneyMonthGroup {
  groupKey: string;
  groupLabel: string;
  items: RunnerResultRecord[];
}

export interface JourneyPersonalBest {
  distanceM: number;
  distanceLabel: string;
  raceType: RaceType;
  timingKind: TimingKind;
  bestSeconds: number;
  bestTimeLabel: string;
  paceLabel: string;
  bestEventId: string;
  bestResultId: string;
  bestEventName: string;
  bestDateLabel: string;
  improvementLabel: string | null;
  comparableCount: number;
}

export interface JourneySummary {
  yearFilter: string;
  distanceFilterM: number | null;
  availableYears: string[];
  latestFinishedYear: string | null;
  finishesCount: number;
  uniqueEventsCount: number;
  totalDistanceM: number;
  totalDistanceKmLabel: string;
  distanceCoverageCount: number;
  medalsCount: number;
  citiesCount: number;
  cities: JourneyCityItem[];
  medals: JourneyMedalItem[];
  favoriteDistanceM: number | null;
  favoriteDistanceLabel: string | null;
  favoriteDistanceTie: boolean;
  personalBest: JourneyPersonalBest | null;
  timelineGroups: JourneyMonthGroup[];
  finishedResults: RunnerResultRecord[];
  upcomingResults: RunnerResultRecord[];
  confirmedPhotosCount: number;
}

export interface RewindChapter {
  id: 'intro' | 'distance' | 'cities' | 'favorite' | 'best_time' | 'memories' | 'closing';
  eyebrow: string;
  headline: string;
  subline: string;
  statBig?: string;
  photoUrl?: string;
  memoryUrls?: string[];
  durationMs: number;
}

export interface PosterExportOptions {
  title: string;
  subtitle: string;
  statPrimary: string;
  statSecondary: string;
  footerLine: string;
  runnerName: string;
  cityLine: string;
  timeLine: string;
  theme: PosterThemeKey;
  photoUrl: string | null;
  photoExportAllowed: boolean;
  showName: boolean;
  showTime: boolean;
  showLocation: boolean;
  isDemoData: boolean;
  filename: string;
}
