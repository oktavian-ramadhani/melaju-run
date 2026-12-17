const DEMO_COVER_PHOTO_MAP: Record<string, string> = {
  '/images/covers/solo-pagi.svg': '/images/covers/solo-pagi.png',
  '/images/covers/testrun-bandung.svg': '/images/covers/testrun2027.jpg',
  '/images/covers/testrun-bandung.png': '/images/covers/testrun2027.jpg',
  '/images/covers/merbabu-trail.svg': '/images/covers/merbabu-trail.png',
};

const SLUG_FOCAL_POINTS: Record<string, string> = {
  'solo-pagi-fun-run-2027': '50% 26%',
  testrun2027: '50% 28%',
  'surakarta-melaju-2026': '50% 28%',
  'merbabu-sky-trail-2027': '50% 28%',
};

const EVENT_LOGO_MAP: Record<string, string> = {
  testrun2027: '/images/logos/testrun2027-logo.png',
  'surakarta-melaju-2026': '/images/logos/surakarta-melaju-logo.png',
};

const ORGANIZER_LOGO_MAP: Record<string, string> = {
  'testrun-bandung': '/images/logos/testrun2027-logo.png',
  'surakarta-melaju': '/images/logos/surakarta-melaju-logo.png',
};

export function resolveEventCover(coverImageUrl: string | null | undefined): string | null {
  if (!coverImageUrl) return null;
  const trimmed = coverImageUrl.trim();
  if (!trimmed) return null;
  return DEMO_COVER_PHOTO_MAP[trimmed] || trimmed;
}

export function resolveHeroFocalPoint(slug: string): string {
  return SLUG_FOCAL_POINTS[slug] || '50% 30%';
}

export function resolveEventLogo(slug: string | null | undefined): string | null {
  if (!slug) return null;
  return EVENT_LOGO_MAP[slug] || null;
}

export function resolveOrganizerLogo(organizerSlug: string | null | undefined): string | null {
  if (!organizerSlug) return null;
  return ORGANIZER_LOGO_MAP[organizerSlug] || null;
}
