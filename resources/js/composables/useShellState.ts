import { computed, ref } from 'vue';

const activeModalCount = ref(0);
const scrollContainerEl = ref<HTMLElement | null>(null);
const overlayRootEl = ref<HTMLElement | null>(null);
const shellRootEl = ref<HTMLElement | null>(null);

export function useShellState() {
  function registerContainers(opts: {
    shell: HTMLElement | null;
    scroll: HTMLElement | null;
    overlay: HTMLElement | null;
  }) {
    shellRootEl.value = opts.shell;
    scrollContainerEl.value = opts.scroll;
    overlayRootEl.value = opts.overlay;
  }

  function pushModal(): () => void {
    activeModalCount.value += 1;
    let released = false;
    return () => {
      if (!released) {
        released = true;
        activeModalCount.value = Math.max(0, activeModalCount.value - 1);
      }
    };
  }

  const hasOpenModal = computed(() => activeModalCount.value > 0);

  return {
    activeModalCount,
    hasOpenModal,
    scrollContainerEl,
    overlayRootEl,
    shellRootEl,
    registerContainers,
    pushModal,
  };
}
