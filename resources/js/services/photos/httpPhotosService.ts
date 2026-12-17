import { normalizeAndValidateBib } from './mockPhotosService';
import {
  PhotosServiceError,
  type BibSearchRequest,
  type FaceSearchRequest,
  type PhotoDetailResponse,
  type PhotoDownloadResponse,
  type PhotoReportPayload,
  type PhotoReportResponse,
  type PhotosCapabilities,
  type PhotosSearchResponse,
  type PhotosService,
} from './types';

function readXsrfToken(): string | null {
  if (typeof document === 'undefined') return null;
  const match = document.cookie.match(/(?:^|;\s*)XSRF-TOKEN=([^;]+)/);
  if (match && match[1]) {
    try {
      return decodeURIComponent(match[1]);
    } catch {
      return match[1];
    }
  }
  const meta = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]');
  return meta?.content ?? null;
}

function mapHttpError(status: number, body: { error?: { code?: string; message?: string }; retryAfterSeconds?: number } | null): PhotosServiceError {
  const code = body?.error?.code;
  const msg = body?.error?.message;

  if (status === 401) {
    return new PhotosServiceError('UNAUTHORIZED', msg ?? 'Masuk terlebih dahulu untuk mengakses dokumentasi.');
  }
  if (status === 403) {
    return new PhotosServiceError('FORBIDDEN', msg ?? 'Akses dokumentasi belum diizinkan untuk akun ini.');
  }
  if (status === 404) {
    return new PhotosServiceError('NOT_FOUND', msg ?? 'Foto atau event tidak ditemukan.');
  }
  if (status === 409) {
    return new PhotosServiceError('EVENT_UNPUBLISHED', msg ?? 'Galeri event belum diterbitkan.');
  }
  if (status === 413) {
    return new PhotosServiceError('FILE_TOO_LARGE', msg ?? 'Ukuran foto melebihi batas server.');
  }
  if (status === 415) {
    return new PhotosServiceError('UNSUPPORTED_MEDIA', msg ?? 'Format berkas foto tidak didukung.');
  }
  if (status === 422) {
    if (code === 'MULTIPLE_FACES') {
      return new PhotosServiceError('MULTIPLE_FACES', msg ?? 'Lebih dari satu wajah terdeteksi.');
    }
    if (code === 'INVALID_BIB') {
      return new PhotosServiceError('INVALID_BIB', msg ?? 'Format nomor BIB tidak valid.');
    }
    return new PhotosServiceError('NO_FACE_DETECTED', msg ?? 'Wajah tidak terdeteksi jelas.');
  }
  if (status === 429) {
    return new PhotosServiceError(
      'RATE_LIMITED',
      msg ?? 'Terlalu banyak pencarian dalam waktu singkat. Tunggu sebentar lalu coba lagi.',
      body?.retryAfterSeconds,
    );
  }
  if (status >= 500) {
    return new PhotosServiceError('SEARCH_UNAVAILABLE', msg ?? 'Layanan pencarian sedang mengalami gangguan.');
  }
  return new PhotosServiceError('NETWORK_ERROR', msg ?? 'Permintaan gagal diproses.');
}

async function fetchJson<T>(url: string, init: RequestInit): Promise<T> {
  const headers = new Headers(init.headers ?? {});
  headers.set('Accept', 'application/json');
  const csrf = readXsrfToken();
  if (csrf && init.method && init.method !== 'GET') {
    headers.set('X-XSRF-TOKEN', csrf);
  }

  let response: Response;
  try {
    response = await fetch(url, {
      ...init,
      headers,
      credentials: 'same-origin',
    });
  } catch (err) {
    if (err instanceof DOMException && err.name === 'AbortError') {
      throw new PhotosServiceError('ABORTED', 'Pencarian dibatalkan.');
    }
    throw new PhotosServiceError('NETWORK_ERROR', 'Koneksi terputus saat menghubungi server.');
  }

  if (!response.ok) {
    let payload: { error?: { code?: string; message?: string }; retryAfterSeconds?: number } | null = null;
    try {
      payload = await response.json();
    } catch {
      payload = null;
    }
    throw mapHttpError(response.status, payload);
  }

  return (await response.json()) as T;
}

export function createHttpPhotosService(): PhotosService {
  return {
    getCapabilities(eventId: string, signal?: AbortSignal) {
      return fetchJson<PhotosCapabilities>(
        `/api/events/${encodeURIComponent(eventId)}/photos/capabilities`,
        { method: 'GET', signal },
      );
    },

    searchByFace(eventId: string, request: FaceSearchRequest) {
      if (!request.consent) {
        return Promise.reject(
          new PhotosServiceError('FORBIDDEN', 'Persetujuan pencarian wajah diperlukan.'),
        );
      }
      const form = new FormData();
      form.append('selfie', request.file);
      form.append('consent', '1');

      return fetchJson<PhotosSearchResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/search/face`,
        {
          method: 'POST',
          body: form,
          signal: request.signal,
        },
      );
    },

    searchByBib(eventId: string, request: BibSearchRequest) {
      const normalized = normalizeAndValidateBib(request.bib);
      return fetchJson<PhotosSearchResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/search/bib`,
        {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ bib: normalized }),
          signal: request.signal,
        },
      );
    },

    getSearchPage(eventId: string, searchId: string, cursor?: string, signal?: AbortSignal) {
      const qs = cursor ? `?cursor=${encodeURIComponent(cursor)}` : '';
      return fetchJson<PhotosSearchResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/search/${encodeURIComponent(searchId)}${qs}`,
        { method: 'GET', signal },
      );
    },

    browseGallery(eventId: string, cursor?: string, signal?: AbortSignal) {
      const qs = cursor ? `?cursor=${encodeURIComponent(cursor)}` : '';
      return fetchJson<PhotosSearchResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/browse${qs}`,
        { method: 'GET', signal },
      );
    },

    getPhotoDetail(eventId: string, photoId: string, signal?: AbortSignal) {
      return fetchJson<PhotoDetailResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/${encodeURIComponent(photoId)}`,
        { method: 'GET', signal },
      );
    },

    getDownload(eventId: string, photoId: string, signal?: AbortSignal) {
      return fetchJson<PhotoDownloadResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/${encodeURIComponent(photoId)}/download`,
        { method: 'GET', signal },
      );
    },

    reportPhoto(
      eventId: string,
      photoId: string,
      payload: PhotoReportPayload,
      signal?: AbortSignal,
    ) {
      return fetchJson<PhotoReportResponse>(
        `/api/events/${encodeURIComponent(eventId)}/photos/${encodeURIComponent(photoId)}/report`,
        {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify(payload),
          signal,
        },
      );
    },
  };
}
