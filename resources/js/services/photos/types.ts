export type PhotosMode = 'mock' | 'live' | 'off';

export type MockSelfieScenario =
  | 'participant-a'
  | 'participant-b'
  | 'participant-c-empty'
  | 'no-face'
  | 'multiple-faces'
  | 'unavailable';

export type PhotosErrorCode =
  | 'UNAUTHORIZED'
  | 'FORBIDDEN'
  | 'NOT_FOUND'
  | 'EVENT_UNPUBLISHED'
  | 'FILE_TOO_LARGE'
  | 'UNSUPPORTED_MEDIA'
  | 'NO_FACE_DETECTED'
  | 'MULTIPLE_FACES'
  | 'INVALID_BIB'
  | 'RATE_LIMITED'
  | 'SEARCH_UNAVAILABLE'
  | 'ABORTED'
  | 'NETWORK_ERROR';

export class PhotosServiceError extends Error {
  readonly code: PhotosErrorCode;
  readonly retryAfterSeconds?: number;

  constructor(code: PhotosErrorCode, message: string, retryAfterSeconds?: number) {
    super(message);
    this.name = 'PhotosServiceError';
    this.code = code;
    this.retryAfterSeconds = retryAfterSeconds;
  }
}

export interface PhotoEventDto {
  id: string;
  slug: string;
  realEventSlug: string;
  name: string;
  dateLabel: string;
  city: string;
  coverImageUrl: string;
  atmosphereColor: string;
  published: boolean;
  indexingStatus: string;
  bibFormatExample: string;
  statusLabel: string;
}

export interface PhotosCapabilities {
  eventId: string;
  enabled: boolean;
  faceSearch: {
    enabled: boolean;
    mode: PhotosMode;
    maxFileBytes: number;
    allowedMime: string[];
  };
  bibSearch: {
    enabled: boolean;
    mode: PhotosMode;
    formatHint: string;
  };
  allowBrowse: boolean;
  allowDownload: boolean;
  publishedPhotoCount: number;
  indexingStatus: string;
  retentionDays: number;
  modelVersion: string;
  isSimulation: boolean;
}

export interface FaceSearchRequest {
  file: File;
  consent: boolean;
  scenario?: MockSelfieScenario;
  delayMs?: number;
  signal?: AbortSignal;
}

export interface BibSearchRequest {
  bib: string;
  delayMs?: number;
  signal?: AbortSignal;
}

export interface PhotoSearchItem {
  photoId: string;
  eventId: string;
  thumbUrl: string;
  fullUrl: string;
  width: number;
  height: number;
  capturedAtLabel: string;
  locationLabel: string;
  photographer: string;
  canDownload: boolean;
  matchedBibs: string[];
  isGroupPhoto: boolean;
}

export interface PhotosSearchResponse {
  searchId: string;
  eventId: string;
  method: 'face' | 'bib' | 'browse';
  normalizedBib?: string;
  isSimulation: boolean;
  items: PhotoSearchItem[];
  total: number;
  nextCursor: string | null;
  indexingStatus: string;
}

export interface PhotoDetailResponse {
  photoId: string;
  eventId: string;
  eventName: string;
  fullUrl: string;
  width: number;
  height: number;
  capturedAtLabel: string;
  locationLabel: string;
  photographer: string;
  licenseNote: string;
  canDownload: boolean;
  matchedBibs: string[];
  isGroupPhoto: boolean;
  isSimulation: boolean;
}

export interface PhotoDownloadResponse {
  downloadUrl: string;
  filename: string;
  expiresAt: string;
}

export interface PhotoReportPayload {
  reason: 'not_me' | 'wrong_bib' | 'blurry_or_damaged' | 'privacy_removal';
  note?: string;
}

export interface PhotoReportResponse {
  reportId: string;
  status: 'received';
  message: string;
}

export interface PhotosService {
  getCapabilities(eventId: string, signal?: AbortSignal): Promise<PhotosCapabilities>;
  searchByFace(eventId: string, request: FaceSearchRequest): Promise<PhotosSearchResponse>;
  searchByBib(eventId: string, request: BibSearchRequest): Promise<PhotosSearchResponse>;
  getSearchPage(
    eventId: string,
    searchId: string,
    cursor?: string,
    signal?: AbortSignal,
  ): Promise<PhotosSearchResponse>;
  browseGallery(
    eventId: string,
    cursor?: string,
    signal?: AbortSignal,
  ): Promise<PhotosSearchResponse>;
  getPhotoDetail(
    eventId: string,
    photoId: string,
    signal?: AbortSignal,
  ): Promise<PhotoDetailResponse>;
  getDownload(
    eventId: string,
    photoId: string,
    signal?: AbortSignal,
  ): Promise<PhotoDownloadResponse>;
  reportPhoto(
    eventId: string,
    photoId: string,
    payload: PhotoReportPayload,
    signal?: AbortSignal,
  ): Promise<PhotoReportResponse>;
}
