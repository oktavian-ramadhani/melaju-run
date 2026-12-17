import { MOCK_DEFAULT_CAPABILITIES, MOCK_PHOTOS_RECORDS, type MockPhotoRecord } from './mockDataset';
import {
  PhotosServiceError,
  type BibSearchRequest,
  type FaceSearchRequest,
  type MockSelfieScenario,
  type PhotoDetailResponse,
  type PhotoDownloadResponse,
  type PhotoReportPayload,
  type PhotoReportResponse,
  type PhotoSearchItem,
  type PhotosCapabilities,
  type PhotosSearchResponse,
  type PhotosService,
} from './types';

const ALLOWED_MIME = new Set(['image/jpeg', 'image/png', 'image/webp']);
const DEFAULT_MAX_BYTES = 5 * 1024 * 1024;
const BIB_FORMAT_RE = /^(\d{4}|[A-Z]-\d{4})$/;

const mockSearchMemory = new Map<string, PhotoSearchItem[]>();

function waitAbortable(ms: number, signal?: AbortSignal): Promise<void> {
  if (signal?.aborted) {
    return Promise.reject(new PhotosServiceError('ABORTED', 'Pencarian dibatalkan.'));
  }
  if (ms <= 0) {
    return Promise.resolve();
  }
  return new Promise((resolve, reject) => {
    const timer = window.setTimeout(() => {
      cleanup();
      resolve();
    }, ms);

    const onAbort = () => {
      window.clearTimeout(timer);
      cleanup();
      reject(new PhotosServiceError('ABORTED', 'Pencarian dibatalkan.'));
    };

    const cleanup = () => {
      signal?.removeEventListener('abort', onAbort);
    };

    signal?.addEventListener('abort', onAbort, { once: true });
  });
}

export function normalizeAndValidateBib(raw: string): string {
  const normalized = raw.trim().toUpperCase();
  if (!normalized || !BIB_FORMAT_RE.test(normalized)) {
    throw new PhotosServiceError(
      'INVALID_BIB',
      'Gunakan format 4 digit atau huruf-angka seperti 0042 atau A-0042. Angka nol di depan harus ditulis lengkap.',
    );
  }
  return normalized;
}

function toSearchItem(record: MockPhotoRecord, allowDownload: boolean): PhotoSearchItem {
  return {
    photoId: record.photoId,
    eventId: record.eventId,
    thumbUrl: record.imageUrl,
    fullUrl: record.imageUrl,
    width: record.width,
    height: record.height,
    capturedAtLabel: record.capturedAtLabel,
    locationLabel: record.locationLabel,
    photographer: record.photographer,
    canDownload: allowDownload,
    matchedBibs: [...record.bibs],
    isGroupPhoto: record.isGroupPhoto,
  };
}

function deduplicateItems(records: MockPhotoRecord[], allowDownload: boolean): PhotoSearchItem[] {
  const seen = new Set<string>();
  const result: PhotoSearchItem[] = [];
  for (const record of records) {
    if (!record.published || seen.has(record.photoId)) continue;
    seen.add(record.photoId);
    result.push(toSearchItem(record, allowDownload));
  }
  return result;
}

function resolveMockParticipant(scenario: MockSelfieScenario): 'A' | 'B' | null {
  switch (scenario) {
    case 'participant-a':
      return 'A';
    case 'participant-b':
      return 'B';
    case 'participant-c-empty':
      return null;
    default:
      return null;
  }
}

export function createMockPhotosService(
  capabilitiesOverride?: Partial<PhotosCapabilities>,
): PhotosService {
  const allowDownload = capabilitiesOverride?.allowDownload ?? true;
  const maxFileBytes = capabilitiesOverride?.faceSearch?.maxFileBytes ?? DEFAULT_MAX_BYTES;
  const allowBrowse = capabilitiesOverride?.allowBrowse ?? false;

  return {
    async getCapabilities(eventId: string, signal?: AbortSignal): Promise<PhotosCapabilities> {
      await waitAbortable(80, signal);
      const base = MOCK_DEFAULT_CAPABILITIES[eventId];
      if (!base) {
        throw new PhotosServiceError('NOT_FOUND', 'Event tidak ditemukan dalam katalog simulasi.');
      }
      return {
        ...base,
        allowBrowse,
        allowDownload,
      };
    },

    async searchByFace(
      eventId: string,
      request: FaceSearchRequest,
    ): Promise<PhotosSearchResponse> {
      if (!request.consent) {
        throw new PhotosServiceError(
          'FORBIDDEN',
          'Centang persetujuan pratinjau lokal terlebih dahulu sebelum mencari foto.',
        );
      }
      if (!request.file) {
        throw new PhotosServiceError('UNSUPPORTED_MEDIA', 'Pilih atau ambil foto selfie dulu.');
      }
      if (!ALLOWED_MIME.has(request.file.type)) {
        throw new PhotosServiceError(
          'UNSUPPORTED_MEDIA',
          'Format gambar harus JPG, PNG, atau WebP.',
        );
      }
      if (request.file.size > maxFileBytes) {
        throw new PhotosServiceError(
          'FILE_TOO_LARGE',
          'Ukuran foto maksimal 5 MB untuk pencarian cepat.',
        );
      }

      if (!MOCK_DEFAULT_CAPABILITIES[eventId]) {
        throw new PhotosServiceError('NOT_FOUND', 'Event tidak ditemukan.');
      }

      // Simulasi lokal: berkas selfie tidak pernah diunggah ke server.
      await waitAbortable(request.delayMs ?? 480, request.signal);

      const scenario: MockSelfieScenario = request.scenario ?? 'participant-a';
      if (scenario === 'no-face') {
        throw new PhotosServiceError(
          'NO_FACE_DETECTED',
          'Wajah belum terbaca jelas. Coba pencahayaan lebih terang atau hadap lurus ke kamera.',
        );
      }
      if (scenario === 'multiple-faces') {
        throw new PhotosServiceError(
          'MULTIPLE_FACES',
          'Terlihat lebih dari satu wajah di foto ini. Gunakan foto dengan satu wajah saja.',
        );
      }
      if (scenario === 'unavailable') {
        throw new PhotosServiceError(
          'SEARCH_UNAVAILABLE',
          'Simulasi layanan pencarian sedang tidak tersedia. Kamu tetap bisa mencari lewat nomor BIB.',
        );
      }

      const targetParticipant = resolveMockParticipant(scenario);
      const matched = targetParticipant
        ? MOCK_PHOTOS_RECORDS.filter(
            (row) =>
              row.eventId === eventId &&
              row.published &&
              row.participants.includes(targetParticipant),
          )
        : [];

      const items = deduplicateItems(matched, allowDownload);
      const searchId = `sim-face-${eventId}-${Date.now()}`;
      mockSearchMemory.set(searchId, items);

      return {
        searchId,
        eventId,
        method: 'face',
        isSimulation: true,
        items,
        total: items.length,
        nextCursor: null,
        indexingStatus: 'ready',
      };
    },

    async searchByBib(
      eventId: string,
      request: BibSearchRequest,
    ): Promise<PhotosSearchResponse> {
      if (!MOCK_DEFAULT_CAPABILITIES[eventId]) {
        throw new PhotosServiceError('NOT_FOUND', 'Event tidak ditemukan.');
      }

      const normalizedBib = normalizeAndValidateBib(request.bib);
      await waitAbortable(request.delayMs ?? 240, request.signal);

      const matched = MOCK_PHOTOS_RECORDS.filter(
        (row) =>
          row.eventId === eventId &&
          row.published &&
          row.bibs.includes(normalizedBib),
      );

      const items = deduplicateItems(matched, allowDownload);
      const searchId = `sim-bib-${eventId}-${Date.now()}`;
      mockSearchMemory.set(searchId, items);

      return {
        searchId,
        eventId,
        method: 'bib',
        normalizedBib,
        isSimulation: true,
        items,
        total: items.length,
        nextCursor: null,
        indexingStatus: 'ready',
      };
    },

    async getSearchPage(
      eventId: string,
      searchId: string,
      _cursor?: string,
      signal?: AbortSignal,
    ): Promise<PhotosSearchResponse> {
      await waitAbortable(120, signal);
      const cached = mockSearchMemory.get(searchId);
      if (!cached) {
        throw new PhotosServiceError('NOT_FOUND', 'Hasil pencarian sudah kedaluwarsa.');
      }
      return {
        searchId,
        eventId,
        method: searchId.startsWith('sim-bib-') ? 'bib' : 'face',
        isSimulation: true,
        items: cached,
        total: cached.length,
        nextCursor: null,
        indexingStatus: 'ready',
      };
    },

    async browseGallery(
      eventId: string,
      _cursor?: string,
      signal?: AbortSignal,
    ): Promise<PhotosSearchResponse> {
      if (!allowBrowse) {
        throw new PhotosServiceError(
          'FORBIDDEN',
          'Galeri publik tidak dibuka untuk event ini. Gunakan selfie atau nomor BIB.',
        );
      }
      await waitAbortable(180, signal);
      const matched = MOCK_PHOTOS_RECORDS.filter(
        (row) => row.eventId === eventId && row.published,
      );
      const items = deduplicateItems(matched, allowDownload);
      return {
        searchId: `sim-browse-${eventId}-${Date.now()}`,
        eventId,
        method: 'browse',
        isSimulation: true,
        items,
        total: items.length,
        nextCursor: null,
        indexingStatus: 'ready',
      };
    },

    async getPhotoDetail(
      eventId: string,
      photoId: string,
      signal?: AbortSignal,
    ): Promise<PhotoDetailResponse> {
      await waitAbortable(100, signal);
      const found = MOCK_PHOTOS_RECORDS.find(
        (row) => row.eventId === eventId && row.photoId === photoId && row.published,
      );
      if (!found) {
        throw new PhotosServiceError(
          'NOT_FOUND',
          'Foto tidak ditemukan atau tidak tersedia untuk event ini.',
        );
      }
      return {
        photoId: found.photoId,
        eventId: found.eventId,
        eventName: found.eventName,
        fullUrl: found.imageUrl,
        width: found.width,
        height: found.height,
        capturedAtLabel: found.capturedAtLabel,
        locationLabel: found.locationLabel,
        photographer: found.photographer,
        licenseNote: 'Dokumentasi contoh resmi melaju.run untuk simulasi Phase 6A.',
        canDownload: allowDownload,
        matchedBibs: [...found.bibs],
        isGroupPhoto: found.isGroupPhoto,
        isSimulation: true,
      };
    },

    async getDownload(
      eventId: string,
      photoId: string,
      signal?: AbortSignal,
    ): Promise<PhotoDownloadResponse> {
      await waitAbortable(90, signal);
      if (!allowDownload) {
        throw new PhotosServiceError('FORBIDDEN', 'Unduhan sedang dinonaktifkan.');
      }
      const found = MOCK_PHOTOS_RECORDS.find(
        (row) => row.eventId === eventId && row.photoId === photoId && row.published,
      );
      if (!found) {
        throw new PhotosServiceError(
          'NOT_FOUND',
          'Berkas unduhan tidak ditemukan untuk event ini.',
        );
      }
      return {
        downloadUrl: found.imageUrl,
        filename: found.filename,
        expiresAt: new Date(Date.now() + 5 * 60 * 1000).toISOString(),
      };
    },

    async reportPhoto(
      eventId: string,
      photoId: string,
      _payload: PhotoReportPayload,
      signal?: AbortSignal,
    ): Promise<PhotoReportResponse> {
      await waitAbortable(180, signal);
      const found = MOCK_PHOTOS_RECORDS.find(
        (row) => row.eventId === eventId && row.photoId === photoId && row.published,
      );
      if (!found) {
        throw new PhotosServiceError(
          'NOT_FOUND',
          'Foto tidak ditemukan untuk event ini.',
        );
      }
      return {
        reportId: `sim-report-${eventId}-${photoId}`,
        status: 'received',
        message: 'Laporan simulasi tercatat. Pada rilis produksi laporan ini diteruskan ke panitia.',
      };
    },
  };
}
