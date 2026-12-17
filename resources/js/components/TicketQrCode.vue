<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import QRCode from 'qrcode';
import { Link } from '@inertiajs/vue3';

const DEFAULT_QR_LOGO = '/images/melaju-icon.png';

const props = withDefaults(
  defineProps<{
    payload: string | null;
    size?: number;
    logoUrl?: string | null;
    alt?: string;
    helpHref?: string;
  }>(),
  {
    size: 248,
    logoUrl: DEFAULT_QR_LOGO,
    alt: 'QR pengambilan race pack',
    helpHref: '/kabar',
  },
);

const canvasEl = ref<HTMLCanvasElement | null>(null);
const hasQr = ref(false);
const renderError = ref(false);
let renderSeq = 0;

function resolveActiveLogoUrl(): string | null {
  if (typeof window !== 'undefined') {
    const param = new URLSearchParams(window.location.search).get('qr_logo');
    if (param !== null) {
      const cleaned = param.trim();
      return cleaned.length > 0 ? cleaned : null;
    }
  }
  if (props.logoUrl === null || props.logoUrl === '') {
    return null;
  }
  return props.logoUrl || DEFAULT_QR_LOGO;
}

function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => resolve(img);
    img.onerror = () => reject(new Error(`Failed to load QR logo: ${src}`));
    img.src = src;
  });
}

async function paintQr() {
  const seq = ++renderSeq;
  const payload = typeof props.payload === 'string' ? props.payload.trim() : '';

  hasQr.value = false;
  renderError.value = false;

  const canvas = canvasEl.value;
  if (canvas) {
    const ctx = canvas.getContext('2d');
    ctx?.clearRect(0, 0, canvas.width, canvas.height);
  }

  if (!payload || !canvas) {
    renderError.value = !payload;
    return;
  }

  const targetLogo = resolveActiveLogoUrl();
  const pxSize = Math.max(180, props.size);
  const dpr = typeof window !== 'undefined' ? Math.min(window.devicePixelRatio || 1, 2) : 1;

  canvas.width = Math.round(pxSize * dpr);
  canvas.height = Math.round(pxSize * dpr);

  try {
    await QRCode.toCanvas(canvas, payload, {
      errorCorrectionLevel: targetLogo ? 'H' : 'M',
      margin: 4,
      width: Math.round(pxSize * dpr),
      color: {
        dark: '#09090C',
        light: '#FFFFFF',
      },
    });
    canvas.removeAttribute('style');
  } catch {
    if (seq !== renderSeq) return;
    renderError.value = true;
    hasQr.value = false;
    return;
  }

  if (seq !== renderSeq) return;

  if (targetLogo) {
    let loadedImg: HTMLImageElement | null = null;
    try {
      loadedImg = await loadImage(targetLogo);
    } catch {
      if (targetLogo !== DEFAULT_QR_LOGO) {
        try {
          loadedImg = await loadImage(DEFAULT_QR_LOGO);
        } catch {
          loadedImg = null;
        }
      }
    }

    if (seq !== renderSeq) return;

    if (loadedImg && loadedImg.naturalWidth > 0 && loadedImg.naturalHeight > 0) {
      const ctx = canvas.getContext('2d');
      if (ctx) {
        const w = canvas.width;
        const h = canvas.height;
        const plateSide = Math.round(w * 0.22);
        const plateX = Math.round((w - plateSide) / 2);
        const plateY = Math.round((h - plateSide) / 2);
        const corner = Math.max(6, Math.round(plateSide * 0.16));

        ctx.save();
        ctx.fillStyle = '#FFFFFF';
        ctx.beginPath();
        ctx.roundRect(plateX, plateY, plateSide, plateSide, corner);
        ctx.fill();

        const maxLogoW = Math.round(plateSide * 0.72);
        const maxLogoH = Math.round(plateSide * 0.72);
        const ratio = Math.min(
          maxLogoW / loadedImg.naturalWidth,
          maxLogoH / loadedImg.naturalHeight,
        );
        const drawW = Math.max(1, Math.round(loadedImg.naturalWidth * ratio));
        const drawH = Math.max(1, Math.round(loadedImg.naturalHeight * ratio));
        const drawX = Math.round((w - drawW) / 2);
        const drawY = Math.round((h - drawH) / 2);

        ctx.drawImage(loadedImg, drawX, drawY, drawW, drawH);
        ctx.restore();
      }
    }
  }

  if (seq === renderSeq) {
    hasQr.value = true;
  }
}

watch(
  () => [props.payload, props.size, props.logoUrl, canvasEl.value],
  () => {
    void paintQr();
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  renderSeq += 1;
});
</script>

<template>
  <div class="qr-quiet-plate" :style="{ '--qr-size': `${size}px` }">
    <canvas
      v-show="hasQr"
      ref="canvasEl"
      role="img"
      :aria-label="alt"
      class="qr-canvas"
    ></canvas>

    <div v-if="!hasQr" class="qr-empty-state">
      <span class="qr-empty-copy">
        {{ renderError ? 'Kode QR belum tersedia saat ini.' : 'Menyiapkan QR...' }}
      </span>
      <Link v-if="renderError" :href="helpHref" class="qr-help-link">Pusat bantuan</Link>
    </div>
  </div>
</template>

<style scoped>
.qr-quiet-plate {
  background: #ffffff;
  border-radius: 18px;
  padding: 14px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  max-width: 100%;
}

.qr-canvas {
  display: block;
  width: min(var(--qr-size, 248px), 100%);
  height: auto;
  aspect-ratio: 1 / 1;
}

.qr-empty-state {
  width: var(--qr-size, 248px);
  height: var(--qr-size, 248px);
  max-width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 8px;
  text-align: center;
  color: #09090c;
}

.qr-empty-copy {
  font-size: 14px;
  font-weight: 600;
}

.qr-help-link {
  font-size: 13px;
  font-weight: 700;
  color: #101a42;
  text-decoration: underline;
}
</style>
