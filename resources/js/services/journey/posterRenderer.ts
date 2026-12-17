import { POSTER_THEMES } from './demoFixture';
import type { PosterExportOptions } from './types';

function loadImage(url: string): Promise<HTMLImageElement | null> {
  return new Promise((resolve) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => resolve(img);
    img.onerror = () => resolve(null);
    img.src = url;
  });
}

function wrapLines(
  ctx: CanvasRenderingContext2D,
  text: string,
  maxWidth: number,
  maxLines = 4,
): string[] {
  const words = text.trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return [];
  const lines: string[] = [];
  let current = words[0];

  for (let i = 1; i < words.length; i += 1) {
    const candidate = `${current} ${words[i]}`;
    if (ctx.measureText(candidate).width <= maxWidth) {
      current = candidate;
    } else {
      lines.push(current);
      current = words[i];
      if (lines.length >= maxLines - 1) {
        break;
      }
    }
  }
  if (lines.length < maxLines) {
    lines.push(current);
  }
  return lines;
}

export async function renderPosterPng(
  options: PosterExportOptions,
): Promise<{
  dataUrl: string;
  blob: Blob | null;
  width: number;
  height: number;
  usedPhoto: boolean;
}> {
  if (typeof document !== 'undefined' && document.fonts?.ready) {
    await document.fonts.ready.catch(() => undefined);
  }

  const width = 1080;
  const height = 1920;
  const safeX = 96;
  const safeTop = 240;
  const safeBottom = 240;
  const maxTextW = width - safeX * 2;

  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext('2d');
  if (!ctx) {
    throw new Error('Kanvas ekspor PNG tidak tersedia.');
  }

  const theme = POSTER_THEMES[options.theme] ?? POSTER_THEMES.sky;

  // Latar belakang gradasi tema
  const bgGrad = ctx.createLinearGradient(0, 0, 0, height);
  bgGrad.addColorStop(0, theme.topColor);
  bgGrad.addColorStop(0.65, theme.bottomColor);
  bgGrad.addColorStop(1, '#09090C');
  ctx.fillStyle = bgGrad;
  ctx.fillRect(0, 0, width, height);

  let usedPhoto = false;
  if (options.photoUrl && options.photoExportAllowed) {
    const img = await loadImage(options.photoUrl);
    if (img && img.naturalWidth > 0) {
      usedPhoto = true;
      const imgRatio = img.naturalWidth / img.naturalHeight;
      const boxRatio = width / (height * 0.62);
      const drawW = imgRatio > boxRatio ? (height * 0.62) * imgRatio : width;
      const drawH = imgRatio > boxRatio ? height * 0.62 : width / imgRatio;
      const drawX = (width - drawW) / 2;
      const drawY = 120;

      ctx.save();
      ctx.globalAlpha = 0.88;
      ctx.drawImage(img, drawX, drawY, drawW, drawH);
      ctx.restore();

      const scrim = ctx.createLinearGradient(0, 120, 0, height * 0.78);
      scrim.addColorStop(0, 'rgba(9, 9, 12, 0.35)');
      scrim.addColorStop(0.55, 'rgba(9, 9, 12, 0.42)');
      scrim.addColorStop(1, '#09090C');
      ctx.fillStyle = scrim;
      ctx.fillRect(0, 0, width, height);
    }
  } else {
    // Scrim gelap bawah agar teks tetap kontras tinggi tanpa foto
    const scrim = ctx.createLinearGradient(0, height * 0.35, 0, height);
    scrim.addColorStop(0, 'rgba(9, 9, 12, 0.15)');
    scrim.addColorStop(0.55, 'rgba(9, 9, 12, 0.78)');
    scrim.addColorStop(1, '#09090C');
    ctx.fillStyle = scrim;
    ctx.fillRect(0, 0, width, height);
  }

  // Header brand & badge Data contoh
  ctx.fillStyle = '#FAFAFC';
  ctx.font = '800 42px Manrope, system-ui, sans-serif';
  ctx.textBaseline = 'top';
  ctx.fillText('melaju.run', safeX, safeTop);

  if (options.isDemoData) {
    const label = 'DATA CONTOH';
    ctx.font = '700 24px Inter, system-ui, sans-serif';
    const badgeW = ctx.measureText(label).width + 44;
    const badgeX = width - safeX - badgeW;
    ctx.fillStyle = 'rgba(255, 209, 124, 0.22)';
    ctx.beginPath();
    ctx.roundRect(badgeX, safeTop, badgeW, 48, 24);
    ctx.fill();
    ctx.fillStyle = '#FFD17C';
    ctx.fillText(label, badgeX + 22, safeTop + 12);
  }

  // Konten utama berada di area aman bawah
  let cursorY = height - safeBottom - 540;

  ctx.fillStyle = '#B7B7C2';
  ctx.font = '600 32px Inter, system-ui, sans-serif';
  ctx.fillText(options.subtitle.toUpperCase(), safeX, cursorY);
  cursorY += 56;

  // Judul / Nama pelari
  const headingText = options.showName ? options.runnerName : options.title;
  ctx.fillStyle = '#FAFAFC';
  ctx.font = '800 84px Manrope, system-ui, sans-serif';
  const titleLines = wrapLines(ctx, headingText, maxTextW, 2);
  for (const line of titleLines) {
    ctx.fillText(line, safeX, cursorY);
    cursorY += 96;
  }

  cursorY += 20;

  // Angka statistik utama
  ctx.fillStyle = '#FAFAFC';
  ctx.font = '800 132px Manrope, system-ui, sans-serif';
  ctx.fillText(options.statPrimary, safeX, cursorY);
  cursorY += 150;

  ctx.fillStyle = '#B7B7C2';
  ctx.font = '600 38px Inter, system-ui, sans-serif';
  const subStats = wrapLines(ctx, options.statSecondary, maxTextW, 2);
  for (const line of subStats) {
    ctx.fillText(line, safeX, cursorY);
    cursorY += 48;
  }

  const metaParts: string[] = [];
  if (options.showTime && options.timeLine) metaParts.push(options.timeLine);
  if (options.showLocation && options.cityLine) metaParts.push(options.cityLine);

  if (metaParts.length > 0) {
    cursorY += 18;
    ctx.fillStyle = '#FAFAFC';
    ctx.font = '600 34px Inter, system-ui, sans-serif';
    ctx.fillText(metaParts.join(' · '), safeX, cursorY);
  }

  ctx.fillStyle = 'rgba(250, 250, 252, 0.6)';
  ctx.font = '500 28px Inter, system-ui, sans-serif';
  ctx.fillText(options.footerLine, safeX, height - safeBottom);

  const dataUrl = canvas.toDataURL('image/png');
  const blob = await new Promise<Blob | null>((resolve) =>
    canvas.toBlob((b) => resolve(b), 'image/png'),
  );

  return { dataUrl, blob, width, height, usedPhoto };
}
