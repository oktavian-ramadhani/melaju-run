import type { DynamicColorPalette } from './types';

const FALLBACK_PALETTE: DynamicColorPalette = {
  topColor: '#143A7B',
  bottomColor: '#0D1528',
  accentColor: '#38BDF8',
  solidColor: '#102447',
  isLight: false,
};

const paletteCache = new Map<string, DynamicColorPalette>();

function clampChannel(val: number): number {
  return Math.max(0, Math.min(255, Math.round(val)));
}

function rgbToHex(r: number, g: number, b: number): string {
  return `#${[r, g, b].map((c) => clampChannel(c).toString(16).padStart(2, '0')).join('')}`;
}

function mixRgb(
  a: [number, number, number],
  b: [number, number, number],
  weightB: number,
): [number, number, number] {
  const w = Math.max(0, Math.min(1, weightB));
  return [
    a[0] * (1 - w) + b[0] * w,
    a[1] * (1 - w) + b[1] * w,
    a[2] * (1 - w) + b[2] * w,
  ];
}

function relativeLuminance(r: number, g: number, b: number): number {
  const toLinear = (c: number) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
}

export async function extractDynamicPalette(imageUrl: string | null | undefined): Promise<DynamicColorPalette> {
  if (!imageUrl || typeof document === 'undefined') {
    return FALLBACK_PALETTE;
  }

  const cached = paletteCache.get(imageUrl);
  if (cached) return cached;

  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      try {
        const size = 48;
        const canvas = document.createElement('canvas');
        canvas.width = size;
        canvas.height = size;
        const ctx = canvas.getContext('2d');
        if (!ctx) {
          resolve(FALLBACK_PALETTE);
          return;
        }
        ctx.drawImage(img, 0, 0, size, size);
        const { data } = ctx.getImageData(0, 0, size, size);

        let sumR = 0;
        let sumG = 0;
        let sumB = 0;
        let count = 0;

        let vibrant: [number, number, number] | null = null;
        let maxScore = -1;

        for (let i = 0; i < data.length; i += 4) {
          const r = data[i];
          const g = data[i + 1];
          const b = data[i + 2];
          const a = data[i + 3];
          if (a < 120) continue;

          sumR += r;
          sumG += g;
          sumB += b;
          count += 1;

          const max = Math.max(r, g, b);
          const min = Math.min(r, g, b);
          const sat = max === 0 ? 0 : (max - min) / max;
          const lum = (r + g + b) / (3 * 255);
          // Favor rich mid-tones for energetic accents while ignoring clipped whites/blacks
          const balance = 1 - Math.abs(lum - 0.52);
          const score = sat * 2.1 + balance * 0.6;
          if (score > maxScore && sat > 0.16) {
            maxScore = score;
            vibrant = [r, g, b];
          }
        }

        if (count === 0) {
          resolve(FALLBACK_PALETTE);
          return;
        }

        const avg: [number, number, number] = [sumR / count, sumG / count, sumB / count];
        const topRgb = mixRgb(avg, vibrant ?? avg, vibrant ? 0.52 : 0);
        const tonedTop = mixRgb(topRgb, [18, 22, 34], 0.18);
        const bottomRgb = mixRgb(avg, [9, 9, 14], 0.68);
        const solidRgb = mixRgb(tonedTop, [12, 14, 22], 0.34);
        const accentRgb = vibrant
          ? mixRgb(vibrant, [255, 255, 255], 0.22)
          : ([255, 83, 101] as [number, number, number]);

        const lum = relativeLuminance(tonedTop[0], tonedTop[1], tonedTop[2]);
        const palette: DynamicColorPalette = {
          topColor: rgbToHex(tonedTop[0], tonedTop[1], tonedTop[2]),
          bottomColor: rgbToHex(bottomRgb[0], bottomRgb[1], bottomRgb[2]),
          accentColor: rgbToHex(accentRgb[0], accentRgb[1], accentRgb[2]),
          solidColor: rgbToHex(solidRgb[0], solidRgb[1], solidRgb[2]),
          isLight: lum > 0.42,
        };
        paletteCache.set(imageUrl, palette);
        resolve(palette);
      } catch {
        resolve(FALLBACK_PALETTE);
      }
    };
    img.onerror = () => resolve(FALLBACK_PALETTE);
    img.src = imageUrl;
  });
}
