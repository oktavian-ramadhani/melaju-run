<script setup lang="ts">
import { nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';
import { useShellState } from '../composables/useShellState';
import { animateSheetEnter, animateSheetExit, prefersReducedMotion } from '../composables/useGsapMotion';
import { performSwallowedBack, setModalPopHandler } from '../utils/modalHistory';
import AppIcon from './AppIcon.vue';
import gsap from 'gsap';

const props = withDefaults(
  defineProps<{
    open: boolean;
    title: string;
    variant?: 'sheet' | 'fullscreen';
  }>(),
  { variant: 'sheet' },
);

const emit = defineEmits<{
  (e: 'close'): void;
}>();

const { overlayRootEl, pushModal } = useShellState();
const targetEl = ref<HTMLElement | null>(null);
const isRendered = ref(props.open);
const backdropEl = ref<HTMLElement | null>(null);
const sheetEl = ref<HTMLElement | null>(null);
const closeBtnEl = ref<HTMLButtonElement | null>(null);

let releaseModal: (() => void) | null = null;
let previousFocus: HTMLElement | null = null;
let pushedHistory = false;
let backInFlightPromise: Promise<void> | null = null;
let closeSeq = 0;
let activeModalToken = '';

// Sheet swipe-to-dismiss state
let dragPointerId = -1;
let dragStartY = 0;
let dragLastY = 0;
let dragLastTime = 0;
let dragVelocityY = 0;
let dragOffsetY = 0;
let isDraggingSheet = false;

function handleKeydown(ev: KeyboardEvent) {
  if (ev.key === 'Escape' && props.open) {
    ev.preventDefault();
    ev.stopPropagation();
    requestClose();
  }
}

function handleUserPopstate(ev: PopStateEvent) {
  if (!props.open || !pushedHistory) return;
  const currentState = ev.state as { melajuModal?: string } | null;
  if (currentState?.melajuModal !== activeModalToken) {
    pushedHistory = false;
    ev.stopImmediatePropagation?.();
    emit('close');
  }
}

function popModalHistoryEntry(): void {
  if (!pushedHistory || typeof window === 'undefined') return;
  pushedHistory = false;
  setModalPopHandler(null);

  if ((window.history.state as { melajuModal?: string } | null)?.melajuModal !== activeModalToken) {
    return;
  }

  backInFlightPromise = performSwallowedBack().finally(() => {
    backInFlightPromise = null;
  });
}

async function pushModalHistoryEntry(seq: number) {
  if (typeof window === 'undefined') return;
  if (backInFlightPromise) {
    await backInFlightPromise;
  }
  if (seq !== closeSeq || !props.open || pushedHistory) return;

  activeModalToken = `melaju-sheet-${Math.random().toString(36).slice(2, 9)}`;
  const nextState = { ...(window.history.state || {}), melajuModal: activeModalToken };
  window.history.pushState(nextState, '');
  pushedHistory = true;
  setModalPopHandler(handleUserPopstate);
}

function requestClose() {
  popModalHistoryEntry();
  emit('close');
}

function detachListenersAndScroll() {
  releaseModal?.();
  releaseModal = null;
  setModalPopHandler(null);
  if (typeof window !== 'undefined') {
    window.removeEventListener('keydown', handleKeydown, true);
  }
  if (typeof document !== 'undefined') {
    document.body.style.overflow = '';
  }
}

function finishCloseCleanup() {
  detachListenersAndScroll();
  requestAnimationFrame(() => {
    previousFocus?.focus({ preventScroll: true });
    previousFocus = null;
  });
}

function onSheetPointerDown(ev: PointerEvent) {
  if (props.variant !== 'sheet' || !sheetEl.value) return;
  if ((ev.target as HTMLElement | null)?.closest('.sheet-close-btn')) return;
  dragPointerId = ev.pointerId;
  dragStartY = ev.clientY;
  dragLastY = ev.clientY;
  dragLastTime = performance.now();
  dragVelocityY = 0;
  dragOffsetY = 0;
  isDraggingSheet = false;
  gsap.killTweensOf(sheetEl.value);
}

function onSheetPointerMove(ev: PointerEvent) {
  if (dragPointerId !== ev.pointerId || !sheetEl.value) return;
  const dy = ev.clientY - dragStartY;
  if (!isDraggingSheet) {
    if (Math.abs(dy) < 6) return;
    isDraggingSheet = true;
    try {
      (ev.currentTarget as HTMLElement | null)?.setPointerCapture?.(ev.pointerId);
    } catch {
      // Ignore synthetic capture failures
    }
  }

  const now = performance.now();
  const dt = now - dragLastTime;
  if (dt > 4) {
    dragVelocityY = (ev.clientY - dragLastY) / dt;
    dragLastY = ev.clientY;
    dragLastTime = now;
  }

  dragOffsetY = dy < 0 ? dy * 0.15 : dy;
  gsap.set(sheetEl.value, { y: dragOffsetY, force3D: true });
  if (backdropEl.value && dy > 0) {
    const nextOpacity = Math.max(0.25, 1 - dy / 340);
    gsap.set(backdropEl.value, { opacity: nextOpacity });
  }
}

function onSheetPointerUp(ev: PointerEvent) {
  if (dragPointerId !== ev.pointerId) return;
  dragPointerId = -1;
  try {
    const target = ev.currentTarget as HTMLElement | null;
    if (target?.hasPointerCapture?.(ev.pointerId)) {
      target.releasePointerCapture(ev.pointerId);
    }
  } catch {
    // Ignore release error
  }

  if (!isDraggingSheet) return;
  isDraggingSheet = false;

  const shouldDismiss = dragOffsetY > 84 || (dragOffsetY > 24 && dragVelocityY > 0.45);
  if (shouldDismiss) {
    requestClose();
    return;
  }

  if (prefersReducedMotion()) {
    if (sheetEl.value) gsap.set(sheetEl.value, { y: 0, clearProps: 'transform' });
    if (backdropEl.value) gsap.set(backdropEl.value, { opacity: 1 });
    return;
  }

  if (sheetEl.value) {
    gsap.to(sheetEl.value, {
      y: 0,
      duration: 0.28,
      ease: 'expo.out',
      force3D: true,
      clearProps: 'transform',
    });
  }
  if (backdropEl.value) {
    gsap.to(backdropEl.value, { opacity: 1, duration: 0.22, ease: 'power2.out' });
  }
}

watch(
  () => props.open,
  async (isOpen) => {
    if (typeof document === 'undefined') return;
    targetEl.value = overlayRootEl.value ?? document.getElementById('participant-overlays');
    const seq = ++closeSeq;

    if (isOpen) {
      const wasAlreadyRendered = isRendered.value;
      isRendered.value = true;
      if (!wasAlreadyRendered) {
        previousFocus = document.activeElement as HTMLElement | null;
      }
      if (!releaseModal) releaseModal = pushModal();
      document.body.style.overflow = 'hidden';

      if (typeof window !== 'undefined') {
        window.addEventListener('keydown', handleKeydown, true);
        void pushModalHistoryEntry(seq);
      }

      await nextTick();
      if (seq !== closeSeq || !props.open) return;

      animateSheetEnter(backdropEl.value, sheetEl.value);
      closeBtnEl.value?.focus({ preventScroll: true });
    } else if (isRendered.value) {
      popModalHistoryEntry();
      detachListenersAndScroll();
      animateSheetExit(backdropEl.value, sheetEl.value, () => {
        if (seq !== closeSeq) return;
        isRendered.value = false;
        previousFocus?.focus({ preventScroll: true });
        previousFocus = null;
      });
    } else {
      popModalHistoryEntry();
      finishCloseCleanup();
    }
  },
  { immediate: true },
);

onMounted(() => {
  if (typeof document !== 'undefined') {
    targetEl.value = overlayRootEl.value ?? document.getElementById('participant-overlays');
  }
});

onBeforeUnmount(() => {
  closeSeq += 1;
  if (backdropEl.value) gsap.killTweensOf(backdropEl.value);
  if (sheetEl.value) gsap.killTweensOf(sheetEl.value);
  popModalHistoryEntry();
  finishCloseCleanup();
});
</script>

<template>
  <Teleport v-if="isRendered && targetEl" :to="targetEl">
    <div
      ref="backdropEl"
      class="sheet-backdrop"
      :class="{ 'is-fullscreen': variant === 'fullscreen' }"
      role="dialog"
      aria-modal="true"
      :aria-label="title"
      @click.self="requestClose"
    >
      <div
        ref="sheetEl"
        class="sheet-surface"
        :class="{ 'is-fullscreen': variant === 'fullscreen' }"
      >
        <div
          class="sheet-drag-zone"
          :class="{ 'is-sheet': variant === 'sheet' }"
          @pointerdown="onSheetPointerDown"
          @pointermove="onSheetPointerMove"
          @pointerup="onSheetPointerUp"
          @pointercancel="onSheetPointerUp"
        >
          <div v-if="variant === 'sheet'" class="sheet-handle-row" aria-hidden="true">
            <span class="sheet-handle"></span>
          </div>

          <div class="sheet-header">
            <h2 class="sheet-title">{{ title }}</h2>
            <button
              ref="closeBtnEl"
              type="button"
              class="sheet-close-btn"
              aria-label="Tutup panel"
              @click="requestClose"
            >
              <AppIcon name="close" :size="20" />
            </button>
          </div>
        </div>

        <div class="sheet-body">
          <slot />
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.sheet-backdrop {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  background: rgba(9, 9, 12, 0.72);
  opacity: 1;
}

.sheet-backdrop.is-fullscreen {
  padding-top: max(12px, var(--safe-top));
}

.sheet-surface {
  width: 100%;
  max-width: 580px;
  margin-inline: auto;
  background: var(--raised);
  color: var(--ink);
  border-top: 1px solid var(--border-strong);
  border-radius: var(--radius-sheet) var(--radius-sheet) 0 0;
  box-shadow: 0 -16px 48px rgb(0 0 0 / 55%);
  max-height: 90dvh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  padding-bottom: max(18px, var(--safe-bottom));
  opacity: 1;
  transform: none;
  will-change: transform, opacity;
}

.sheet-surface.is-fullscreen {
  height: 100%;
  max-height: 100%;
  max-width: 720px;
}

.sheet-drag-zone.is-sheet {
  touch-action: none;
  cursor: grab;
}

.sheet-drag-zone.is-sheet:active {
  cursor: grabbing;
}

.sheet-handle-row {
  display: flex;
  justify-content: center;
  padding: 12px 0 4px;
}

.sheet-handle {
  width: 42px;
  height: 4px;
  border-radius: 999px;
  background: rgba(250, 250, 252, 0.24);
}

.sheet-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 8px 20px 14px;
  border-bottom: 1px solid var(--border);
}

.sheet-title {
  margin: 0;
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 800;
  color: var(--ink);
}

.sheet-close-btn {
  display: grid;
  place-items: center;
  min-width: 48px;
  min-height: 48px;
  border-radius: 999px;
  border: 1px solid var(--border-strong);
  background: var(--surface);
  color: var(--ink);
  cursor: pointer;
}

.sheet-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 16px 20px;
}
</style>
