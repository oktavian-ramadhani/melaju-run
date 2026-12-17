import { reactive } from 'vue';
import type { PhotosSearchResponse } from './types';

interface PhotosSessionState {
  eventId: string | null;
  searchResponse: PhotosSearchResponse | null;
  savedScrollY: number;
  redirectNotice: string | null;
}

// Menyimpan hasil pencarian hanya di memori sesi SPA; jangan pernah tulis selfie/BIB ke storage/URL.
const state = reactive<PhotosSessionState>({
  eventId: null,
  searchResponse: null,
  savedScrollY: 0,
  redirectNotice: null,
});

export function usePhotosSession() {
  function setSearchResult(eventId: string, response: PhotosSearchResponse) {
    state.eventId = eventId;
    state.searchResponse = response;
    state.savedScrollY = 0;
    state.redirectNotice = null;
  }

  function getSessionForEvent(eventId: string): PhotosSearchResponse | null {
    if (state.eventId !== eventId || !state.searchResponse) {
      return null;
    }
    return state.searchResponse;
  }

  function ensureEventContext(eventId: string) {
    if (state.eventId && state.eventId !== eventId) {
      state.eventId = eventId;
      state.searchResponse = null;
      state.savedScrollY = 0;
    }
  }

  function saveScrollPosition(y: number) {
    state.savedScrollY = Math.max(0, Math.round(y));
  }

  function consumeScrollPosition(): number {
    const y = state.savedScrollY;
    state.savedScrollY = 0;
    return y;
  }

  function setRedirectNotice(message: string) {
    state.redirectNotice = message;
  }

  function consumeRedirectNotice(): string | null {
    const msg = state.redirectNotice;
    state.redirectNotice = null;
    return msg;
  }

  function clearSession() {
    state.eventId = null;
    state.searchResponse = null;
    state.savedScrollY = 0;
  }

  return {
    setSearchResult,
    getSessionForEvent,
    ensureEventContext,
    saveScrollPosition,
    consumeScrollPosition,
    setRedirectNotice,
    consumeRedirectNotice,
    clearSession,
  };
}
