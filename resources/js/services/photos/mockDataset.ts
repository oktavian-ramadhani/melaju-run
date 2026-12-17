import type { PhotosCapabilities } from './types';

export interface MockPhotoRecord {
  photoId: string;
  eventId: string;
  eventName: string;
  participants: Array<'A' | 'B'>;
  bibs: string[];
  published: boolean;
  imageUrl: string;
  filename: string;
  width: number;
  height: number;
  capturedAtLabel: string;
  locationLabel: string;
  photographer: string;
  isGroupPhoto: boolean;
}

export const MOCK_PHOTOS_RECORDS: MockPhotoRecord[] = [
  {
    photoId: 'p01',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: ['A'],
    bibs: ['0042'],
    published: true,
    imageUrl: '/images/covers/solo-pagi.png',
    filename: 'melaju-solo-5k-p01.png',
    width: 1200,
    height: 1500,
    capturedAtLabel: '21 Feb 2027 · 06.12 WIB',
    locationLabel: 'Jl. Slamet Riyadi · KM 2',
    photographer: 'Raka Pratama (Simulasi)',
    isGroupPhoto: false,
  },
  {
    photoId: 'p02',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: ['B'],
    bibs: ['0175'],
    published: true,
    imageUrl: '/images/covers/testrun-bandung.png',
    filename: 'melaju-solo-5k-p02.png',
    width: 1200,
    height: 1500,
    capturedAtLabel: '21 Feb 2027 · 06.19 WIB',
    locationLabel: 'Simpang Gladag · KM 3',
    photographer: 'Sinta Wibowo (Simulasi)',
    isGroupPhoto: false,
  },
  {
    photoId: 'p03',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: ['A', 'B'],
    bibs: ['0042', '0175'],
    published: true,
    imageUrl: '/images/artwork/komunitas-01.webp',
    filename: 'melaju-solo-5k-p03.webp',
    width: 1080,
    height: 1350,
    capturedAtLabel: '21 Feb 2027 · 06.28 WIB',
    locationLabel: 'Area Finis · Stadion Manahan',
    photographer: 'Raka Pratama (Simulasi)',
    isGroupPhoto: true,
  },
  {
    photoId: 'p04',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: ['A'],
    bibs: [],
    published: true,
    imageUrl: '/images/artwork/solo-01.webp',
    filename: 'melaju-solo-5k-p04.webp',
    width: 1080,
    height: 1350,
    capturedAtLabel: '21 Feb 2027 · 05.48 WIB',
    locationLabel: 'Gerbang Start · Stadion Manahan',
    photographer: 'Bima Nugroho (Simulasi)',
    isGroupPhoto: false,
  },
  {
    photoId: 'p05',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: [],
    bibs: [],
    published: true,
    imageUrl: '/images/artwork/solo-02.webp',
    filename: 'melaju-solo-5k-p05.webp',
    width: 1080,
    height: 1350,
    capturedAtLabel: '21 Feb 2027 · 05.35 WIB',
    locationLabel: 'Spanduk Lintasan 2027 (bukan BIB)',
    photographer: 'Bima Nugroho (Simulasi)',
    isGroupPhoto: false,
  },
  {
    photoId: 'p06',
    eventId: 'demo-solo-5k',
    eventName: 'Solo Pagi 5K',
    participants: ['A'],
    bibs: ['0042'],
    published: false,
    imageUrl: '/images/artwork/solo-03.webp',
    filename: 'melaju-solo-5k-p06.webp',
    width: 1080,
    height: 1350,
    capturedAtLabel: '21 Feb 2027 · Draft',
    locationLabel: 'Belum diterbitkan',
    photographer: 'Draft Panitia',
    isGroupPhoto: false,
  },
  {
    photoId: 'p07',
    eventId: 'demo-kota-10k',
    eventName: 'Kota 10K',
    participants: ['B'],
    bibs: ['0042'],
    published: true,
    imageUrl: '/images/covers/merbabu-trail.png',
    filename: 'melaju-kota-10k-p07.png',
    width: 1200,
    height: 1500,
    capturedAtLabel: '14 Mar 2027 · 06.40 WIB',
    locationLabel: 'Finish Line · KM 10',
    photographer: 'Dimas Arya (Simulasi)',
    isGroupPhoto: false,
  },
];

export const MOCK_DEFAULT_CAPABILITIES: Record<string, PhotosCapabilities> = {
  'demo-solo-5k': {
    eventId: 'demo-solo-5k',
    enabled: true,
    faceSearch: {
      enabled: true,
      mode: 'mock',
      maxFileBytes: 5242880,
      allowedMime: ['image/jpeg', 'image/png', 'image/webp'],
    },
    bibSearch: {
      enabled: true,
      mode: 'mock',
      formatHint: '0042 atau A-0042',
    },
    allowBrowse: false,
    allowDownload: true,
    publishedPhotoCount: 5,
    indexingStatus: 'ready',
    retentionDays: 30,
    modelVersion: 'sim-v1',
    isSimulation: true,
  },
  'demo-kota-10k': {
    eventId: 'demo-kota-10k',
    enabled: true,
    faceSearch: {
      enabled: true,
      mode: 'mock',
      maxFileBytes: 5242880,
      allowedMime: ['image/jpeg', 'image/png', 'image/webp'],
    },
    bibSearch: {
      enabled: true,
      mode: 'mock',
      formatHint: '0042 atau A-0042',
    },
    allowBrowse: false,
    allowDownload: true,
    publishedPhotoCount: 1,
    indexingStatus: 'ready',
    retentionDays: 30,
    modelVersion: 'sim-v1',
    isSimulation: true,
  },
};
