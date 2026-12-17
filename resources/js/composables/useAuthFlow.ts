import { nextTick, ref } from 'vue';

export type AuthTransitionIntent = 'none' | 'welcome-to-auth' | 'auth-switch';

export interface LockupRectSnapshot {
  left: number;
  top: number;
  width: number;
  height: number;
}

const AUTH_ARTWORK_SESSION_KEY = 'melaju_auth_artwork_v1';
const AUTH_ARTWORK_POOL = [
  '/images/artwork/solo-01.webp',
  '/images/artwork/solo-03.webp',
  '/images/artwork/komunitas-01.webp',
] as const;

const AUTH_PATHS = new Set(['/masuk', '/daftar', '/pulihkan']);

// Ephemeral in-memory drafts only (never persisted to browser storage or URL).
const draftEmail = ref('');
const authOriginUrl = ref<string | null>(null);
const transitionIntent = ref<AuthTransitionIntent>('none');
const sourceLockupRect = ref<LockupRectSnapshot | null>(null);

export function isAuthRoutePath(pathname: string): boolean {
  const clean = pathname.split('?')[0] || '/';
  return AUTH_PATHS.has(clean);
}

export function captureAuthOrigin(urlOrPath: string | null | undefined): void {
  if (!urlOrPath) return;
  const trimmed = urlOrPath.trim();
  if (!trimmed.startsWith('/') || trimmed.startsWith('//')) return;
  if (isAuthRoutePath(trimmed)) return;
  authOriginUrl.value = trimmed;
}

export function getAuthOriginUrl(): string | null {
  return authOriginUrl.value;
}

export function prepareWelcomeToAuth(lockupEl: HTMLElement | null): void {
  if (lockupEl && typeof window !== 'undefined') {
    const r = lockupEl.getBoundingClientRect();
    if (r.width > 0 && r.height > 0) {
      sourceLockupRect.value = {
        left: r.left,
        top: r.top,
        width: r.width,
        height: r.height,
      };
    }
  }
  transitionIntent.value = 'welcome-to-auth';
}

export function prepareAuthSwitch(): void {
  sourceLockupRect.value = null;
  transitionIntent.value = 'auth-switch';
}

export function consumeAuthTransition(): {
  intent: AuthTransitionIntent;
  rect: LockupRectSnapshot | null;
} {
  const result = {
    intent: transitionIntent.value,
    rect: sourceLockupRect.value,
  };
  transitionIntent.value = 'none';
  sourceLockupRect.value = null;
  return result;
}

export function getSessionAuthArtwork(): string {
  if (typeof window === 'undefined') {
    return AUTH_ARTWORK_POOL[0];
  }
  try {
    const existing = window.sessionStorage.getItem(AUTH_ARTWORK_SESSION_KEY);
    if (existing && (AUTH_ARTWORK_POOL as readonly string[]).includes(existing)) {
      return existing;
    }
    const chosen = AUTH_ARTWORK_POOL[0];
    window.sessionStorage.setItem(AUTH_ARTWORK_SESSION_KEY, chosen);
    return chosen;
  } catch {
    return AUTH_ARTWORK_POOL[0];
  }
}

const SIMPLE_EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]{2,}$/;

export function validateEmailClient(value: string): string {
  const trimmed = value.trim();
  if (!trimmed) {
    return 'Masukkan email kamu.';
  }
  if (!SIMPLE_EMAIL_RE.test(trimmed)) {
    return 'Cek lagi alamat emailmu.';
  }
  return '';
}

export function normalizeAuthServerError(
  raw: string | undefined,
  context: 'login' | 'register' | 'recover',
): string {
  if (!raw) return '';
  const clean = raw.trim();
  if (!clean) return '';
  const lower = clean.toLowerCase();

  if (
    lower.includes('too many') ||
    lower.includes('throttle') ||
    lower.includes('terlalu banyak')
  ) {
    const secMatch = clean.match(/(\d+)\s*(?:second|sec|detik|s\b)/i);
    if (secMatch?.[1]) {
      return `Terlalu banyak percobaan. Coba lagi dalam ${secMatch[1]} detik.`;
    }
    return 'Terlalu banyak percobaan. Coba lagi beberapa saat lagi.';
  }

  if (context === 'login') {
    if (
      lower.includes('credential') ||
      lower.includes('invalid') ||
      lower.includes('do not match') ||
      lower.includes('incorrect') ||
      lower.includes('password') ||
      lower.includes('not match')
    ) {
      return 'Email atau kata sandi belum cocok.';
    }
  }

  if (context === 'register') {
    if (lower.includes('unique') || lower.includes('already') || lower.includes('taken')) {
      return 'Email ini sudah terdaftar. Coba masuk dengan akunmu.';
    }
    if (lower.includes('at least 8') || lower.includes('min_length') || lower.includes('minimal 8')) {
      return 'Kata sandi minimal 8 karakter.';
    }
  }

  if (lower.includes('required') && lower.includes('email')) {
    return 'Masukkan email kamu.';
  }
  if (lower.includes('valid email') || lower.includes('format email')) {
    return 'Cek lagi alamat emailmu.';
  }

  return clean;
}

export function maskEmail(email: string): string {
  const trimmed = email.trim();
  const atIdx = trimmed.indexOf('@');
  if (atIdx <= 0) return trimmed;
  const local = trimmed.slice(0, atIdx);
  const domain = trimmed.slice(atIdx);
  if (local.length <= 2) {
    return `${local[0] || '*'}*${domain}`;
  }
  return `${local.slice(0, 2)}${'*'.repeat(Math.min(5, local.length - 2))}${domain}`;
}

export function togglePasswordWithCaret(
  inputEl: HTMLInputElement | null,
  currentlyVisible: boolean,
  setVisible: (next: boolean) => void,
): void {
  const start = inputEl?.selectionStart ?? null;
  const end = inputEl?.selectionEnd ?? null;
  setVisible(!currentlyVisible);
  void nextTick(() => {
    if (!inputEl) return;
    inputEl.focus({ preventScroll: true });
    if (start !== null && end !== null) {
      try {
        inputEl.setSelectionRange(start, end);
      } catch {
        // Ignore if input type transition resets selection in legacy browsers.
      }
    }
  });
}

export function useAuthDraftEmail() {
  return { draftEmail };
}
