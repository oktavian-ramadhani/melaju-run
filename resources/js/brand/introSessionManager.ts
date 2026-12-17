import { prefersReducedMotion } from '../composables/useGsapMotion';

export type IntroPlaybackMode = 'full' | 'short' | 'reduced' | 'none';

const SEEN_STORAGE_KEY = 'melaju_brand_intro_seen_v1';
const SESSION_STORAGE_KEY = 'melaju_brand_session_played_v1';

const CRITICAL_ROUTE_PATTERNS: RegExp[] = [
  /^\/event\/[^/]+\/daftar(?:\/|$)/,
  /^\/pesanan\//,
  /^\/tickets\//,
  /^\/tiket(?:\/|$)/,
  /^\/me\//,
  /^\/masuk(?:\/|$)/,
  /^\/daftar(?:\/|$)/,
  /^\/pulihkan(?:\/|$)/,
  /^\/onboarding(?:\/|$)/,
  /^\/klien(?:\/|$)/,
  /^\/cms(?:\/|$)/,
  /^\/superadmin(?:\/|$)/,
  /^\/tv(?:\/|$)/,
  /^\/petugas(?:\/|$)/,
  /^\/dev\/brand-motion(?:\/|$)/,
  /^\/dev\/mailbox(?:\/|$)/,
  /^\/photos(?:\/|$)/,
  /^\/profile(?:\/|$)/,
];

let initialResolutionConsumed = false;

export function isCriticalBrandIntroBypassPath(pathname: string): boolean {
  return CRITICAL_ROUTE_PATTERNS.some((pattern) => pattern.test(pathname));
}

function isBackForwardNavigation(): boolean {
  if (typeof performance === 'undefined' || typeof performance.getEntriesByType !== 'function') {
    return false;
  }
  const entries = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];
  return entries[0]?.type === 'back_forward';
}

function readQueryOverride(): IntroPlaybackMode | null {
  if (typeof window === 'undefined') return null;
  try {
    const param = new URLSearchParams(window.location.search).get('brand_intro');
    if (param === 'full' || param === 'short' || param === 'reduced') {
      return param;
    }
    if (param === 'off' || param === 'none' || param === '0') {
      return 'none';
    }
  } catch {
    return null;
  }
  return null;
}

export function hasSeenBrandIntroBefore(): boolean {
  if (typeof window === 'undefined') return false;
  try {
    return window.localStorage.getItem(SEEN_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

export function hasPlayedBrandIntroThisSession(): boolean {
  if (typeof window === 'undefined') return false;
  try {
    return window.sessionStorage.getItem(SESSION_STORAGE_KEY) === '1';
  } catch {
    return false;
  }
}

export function markBrandIntroPlayed(): void {
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.setItem(SEEN_STORAGE_KEY, '1');
    window.sessionStorage.setItem(SESSION_STORAGE_KEY, '1');
  } catch {
    // Ignore storage quota or private mode restrictions.
  }
}

export function resetIntroStorageForDev(): void {
  initialResolutionConsumed = false;
  if (typeof window === 'undefined') return;
  try {
    window.localStorage.removeItem(SEEN_STORAGE_KEY);
    window.sessionStorage.removeItem(SESSION_STORAGE_KEY);
  } catch {
    // Ignore storage restrictions.
  }
}

export function consumeInitialBrandIntroDecision(
  pathname: string,
  options: { uiReducedMotion?: boolean } = {},
): IntroPlaybackMode {
  if (typeof window === 'undefined') {
    return 'none';
  }

  const queryOverride = readQueryOverride();
  if (queryOverride !== null) {
    initialResolutionConsumed = true;
    return queryOverride;
  }

  if (initialResolutionConsumed) {
    return 'none';
  }
  initialResolutionConsumed = true;

  if (isCriticalBrandIntroBypassPath(pathname) || isBackForwardNavigation()) {
    return 'none';
  }

  if (hasPlayedBrandIntroThisSession()) {
    return 'none';
  }

  const reduced = Boolean(options.uiReducedMotion) || prefersReducedMotion();
  if (reduced) {
    markBrandIntroPlayed();
    return 'reduced';
  }

  const seenBefore = hasSeenBrandIntroBefore();
  markBrandIntroPlayed();
  return seenBefore ? 'short' : 'full';
}
