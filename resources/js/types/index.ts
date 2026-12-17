export interface SharedUser {
  id: number;
  name: string;
  displayName: string;
  initials: string;
  avatarUrl: string | null;
  email: string;
  role: string;
  city: string | null;
  phone: string | null;
  runningType: string | null;
  runnerBio: string | null;
  distancePreferences: string[];
  terrainPreference: string;
  prefReduceMotion: boolean;
  prefReduceTransparency: boolean;
}

export interface UiPrefs {
  city: string | null;
  distances: string[];
  terrain: string;
  reduceMotion: boolean;
  reduceTransparency: boolean;
}

export interface SharedMapConfig {
  osmTileUrl: string;
  osmTileAttribution: string;
}

export interface EventPhotosEntry {
  enabled: boolean;
  available: boolean;
  statusLabel: string;
  href: string | null;
}

export interface SharedPageProps {
  [key: string]: unknown;
  appName: string;
  demoLoginEnabled: boolean;
  photosEnabled: boolean;
  mapConfig: SharedMapConfig;
  hasPendingClaim: boolean;
  unreadNotificationCount: number;
  uiPrefs: UiPrefs;
  auth: {
    user: SharedUser | null;
  };
  flash: {
    status: string | null;
    error: string | null;
  };
}

export interface FaqItem {
  q: string;
  a: string;
}

export interface CategoryView {
  id: number;
  code: string;
  name: string;
  priceIdr: number;
  feeIdr: number;
  totalIdr: number;
  priceLabel: string;
  totalLabel: string;
  distanceMeters: number;
  distanceLabel: string;
  cutoffMinutes: number;
  cutoffLabel: string;
  jerseySizes: string[];
  capacity: number;
  confirmedCount: number;
  activeReservedCount: number;
  availableQuota: number;
  flagOffLabel: string;
  isFree: boolean;
  isSoldOut: boolean;
}

export interface GeoJsonFeature {
  type: 'Feature';
  properties: Record<string, string>;
  geometry: {
    type: 'LineString' | 'Point';
    coordinates: number[] | number[][];
  };
}

export interface RouteGeoJson {
  type: 'FeatureCollection';
  features: GeoJsonFeature[];
}

export interface EventListItem {
  id: number;
  slug: string;
  name: string;
  organizerName: string;
  organizerSlug: string;
  organizerInitials: string;
  city: string;
  venue: string;
  meetingPoint: string;
  summary: string;
  coverVariant: string;
  coverImageUrl: string | null;
  atmosphereColor: string;
  accentColor: string;
  terrain: string;
  terrainLabel: string;
  isFeatured: boolean;
  isDemoData: boolean;
  serverStatus: 'open' | 'upcoming' | 'closed' | 'sold_out' | string;
  sessionDateLabel: string;
  opensAtLabel: string;
  closesAtLabel: string;
  categorySummary: string;
  lowestPriceIdr: number;
  lowestPriceLabel: string;
  totalAvailable: number;
  rpcLocation: string;
  rpcScheduleLabel: string;
  saved: boolean;
  categories: CategoryView[];
}

export interface EventDetailData {
  id: number;
  slug: string;
  name: string;
  organizerName: string;
  organizerSlug: string;
  organizerInitials: string;
  organizerContactEmail: string;
  organizerContactPhone: string | null;
  city: string;
  venue: string;
  meetingPoint: string;
  timezone: string;
  summary: string;
  coverVariant: string;
  coverImageUrl: string | null;
  atmosphereColor: string;
  accentColor: string;
  terrain: string;
  terrainLabel: string;
  isDemoData: boolean;
  serverStatus: 'open' | 'upcoming' | 'closed' | 'sold_out' | string;
  sessionDateLabel: string;
  opensAtLabel: string;
  closesAtLabel: string;
  rpcLocation: string;
  rpcScheduleLabel: string;
  rpcAddress: string;
  rpcLat: number | null;
  rpcLng: number | null;
  routeSummary: string;
  routeRevisionLabel: string;
  routePublished: boolean;
  routeGeojson: RouteGeoJson | null;
  waiverVersion: string;
  waiverText: string;
  facilities: string[];
  requirementsText: string;
  cancellationPolicy: string;
  faq: FaqItem[];
  organizerAnnouncement: string | null;
  organizerAnnouncementAtLabel: string | null;
  qrisRecipientName: string;
  saved: boolean;
  reminded: boolean;
  categories: CategoryView[];
}

export interface TicketCardData {
  id: number;
  eventId: number;
  eventSlug: string;
  eventName: string;
  organizerName: string;
  city: string;
  venue: string;
  atmosphereColor: string;
  sessionDateLabel: string;
  categoryCode: string;
  categoryName: string;
  distanceMeters: number;
  distanceLabel: string;
  priceLabel: string;
  subtotalIdr: number;
  feeIdr: number;
  discountIdr: number;
  totalIdr: number;
  totalLabel: string;
  isFree: boolean;
  flagOffLabel: string;
  participantDisplayName: string;
  bibDisplayName: string | null;
  ticketEmail: string | null;
  bibNumber: string | null;
  jerseySize: string | null;
  status: string;
  paymentStatus: string;
  paymentReference: string | null;
  paymentRejectionReason: string | null;
  paymentExpiresAtLabel: string | null;
  paymentProofUploaded: boolean;
  waiverVersion: string | null;
  updatedAtLabel: string;
  qrisRecipientName: string;
  qrisPayload: string;
  rpcStatus: string;
  rpcStatusLabel: string;
  rpcPickedUpAtLabel: string | null;
  rpcToken: string | null;
  rpcQrSvg: string | null;
  rpcLocation: string;
  rpcScheduleLabel: string;
  rpcAddress: string;
  rpcLat: number | null;
  rpcLng: number | null;
  requirementsText: string;
  routeSummary: string;
  routeRevisionLabel: string;
  routePublished: boolean;
  routeGeojson: RouteGeoJson | null;
  finishStatus: string;
  officialTimeLabel: string | null;
  resultPublished: boolean;
  medalLabel: string | null;
  claimConnected: boolean;
  guestTicketPath: string | null;
  isDemoData: boolean;
}

export interface AgendaCardData {
  kind: string;
  badgeLabel: string;
  title: string;
  subtitle: string;
  detailLine: string;
  ctaLabel: string;
  ctaHref: string;
  ticketId: number | null;
  canQuickQr: boolean;
  bibNumber: string | null;
  rpcToken: string | null;
  categoryCode: string;
  participantName: string;
}

export interface OrganizerChipData {
  id: number;
  slug: string;
  name: string;
  initials: string;
  city: string;
  eventCount: number;
}

export interface NotificationItemData {
  id: number;
  sourceLabel: string;
  title: string;
  body: string;
  targetUrl: string;
  timeLabel: string;
  isRead: boolean;
  isToday: boolean;
}

export interface ProfileStatsData {
  eventsJoined: number;
  finishes: number;
  officialDistanceLabel: string;
  hasVerifiedResults: boolean;
}

export interface MedalItemData {
  ticketId: number;
  eventName: string;
  yearLabel: string;
  categoryCode: string;
  medalLabel: string;
  officialTimeLabel: string | null;
}
