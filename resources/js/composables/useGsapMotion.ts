import { onBeforeUnmount, watch, type Ref } from 'vue';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

gsap.registerPlugin(ScrollTrigger);

export function prefersReducedMotion(): boolean {
  if (typeof document !== 'undefined' && document.documentElement.dataset.motion === 'reduced') {
    return true;
  }
  if (typeof window === 'undefined' || !window.matchMedia) {
    return true;
  }
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

export function animateWelcomeLockup(el: HTMLElement | null) {
  if (!el || prefersReducedMotion()) return;
  gsap.killTweensOf(el);
  gsap.fromTo(
    el,
    { opacity: 0 },
    { opacity: 1, duration: 0.46, ease: 'power2.out', clearProps: 'opacity' },
  );
}

export function animateBookmarkPop(el: HTMLElement | null) {
  if (!el || prefersReducedMotion()) return;
  gsap.killTweensOf(el);
  gsap.fromTo(
    el,
    { scale: 0.86 },
    {
      scale: 1,
      duration: 0.18,
      ease: 'back.out(2.2)',
      force3D: true,
      clearProps: 'transform',
    },
  );
}

export function animateSheetEnter(
  backdropEl: HTMLElement | null,
  sheetEl: HTMLElement | null,
) {
  if (backdropEl) gsap.killTweensOf(backdropEl);
  if (sheetEl) gsap.killTweensOf(sheetEl);

  if (prefersReducedMotion()) {
    if (backdropEl) gsap.set(backdropEl, { opacity: 1 });
    if (sheetEl) gsap.set(sheetEl, { opacity: 1, y: 0 });
    return;
  }

  if (backdropEl) {
    gsap.fromTo(
      backdropEl,
      { opacity: 0 },
      { opacity: 1, duration: 0.24, ease: 'power2.out', overwrite: 'auto' },
    );
  }
  if (sheetEl) {
    gsap.fromTo(
      sheetEl,
      { y: 44, opacity: 0 },
      {
        y: 0,
        opacity: 1,
        duration: 0.34,
        ease: 'expo.out',
        force3D: true,
        overwrite: 'auto',
        clearProps: 'transform',
      },
    );
  }
}

export function animateSheetExit(
  backdropEl: HTMLElement | null,
  sheetEl: HTMLElement | null,
  onComplete: () => void,
) {
  if (backdropEl) gsap.killTweensOf(backdropEl);
  if (sheetEl) gsap.killTweensOf(sheetEl);

  if (prefersReducedMotion() || (!backdropEl && !sheetEl)) {
    onComplete();
    return;
  }

  const tl = gsap.timeline({ onComplete });
  if (sheetEl) {
    tl.to(
      sheetEl,
      {
        y: 48,
        opacity: 0,
        duration: 0.2,
        ease: 'power3.in',
        force3D: true,
      },
      0,
    );
  }
  if (backdropEl) {
    tl.to(
      backdropEl,
      {
        opacity: 0,
        duration: 0.2,
        ease: 'power2.in',
      },
      0,
    );
  }
}

export function animateDockPill(
  pillEl: HTMLElement | null,
  index: number,
  immediate = false,
) {
  if (!pillEl) return;
  const targetX = index * 100;
  gsap.killTweensOf(pillEl);
  if (immediate || prefersReducedMotion()) {
    gsap.set(pillEl, { xPercent: targetX, force3D: true });
    return;
  }
  gsap.to(pillEl, {
    xPercent: targetX,
    duration: 0.34,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });
}

export function animateSidebarPill(
  pillEl: HTMLElement | null,
  index: number,
  immediate = false,
) {
  if (!pillEl) return;
  const targetY = index * 52;
  gsap.killTweensOf(pillEl);
  if (immediate || prefersReducedMotion()) {
    gsap.set(pillEl, { y: targetY, force3D: true });
    return;
  }
  gsap.to(pillEl, {
    y: targetY,
    duration: 0.32,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });
}

export function animateTabPill(
  pillEl: HTMLElement | null,
  index: number,
  immediate = false,
) {
  if (!pillEl) return;
  const targetX = index * 100;
  gsap.killTweensOf(pillEl);
  if (immediate || prefersReducedMotion()) {
    gsap.set(pillEl, { xPercent: targetX, force3D: true });
    return;
  }
  gsap.to(pillEl, {
    xPercent: targetX,
    duration: 0.28,
    ease: 'expo.out',
    force3D: true,
    overwrite: 'auto',
  });
}

export function animatePageEnter(el: HTMLElement | null) {
  if (!el || prefersReducedMotion()) return;
  gsap.killTweensOf(el);
  gsap.fromTo(
    el,
    { opacity: 0.9, y: 6 },
    {
      opacity: 1,
      y: 0,
      duration: 0.24,
      ease: 'power3.out',
      force3D: true,
      overwrite: 'auto',
      clearProps: 'transform,opacity',
    },
  );
}

export function useHeroScrollEffects(
  heroEl: Ref<HTMLElement | null>,
  headerEl: Ref<HTMLElement | null>,
  trackEl: Ref<HTMLElement | null>,
) {
  let ctx: gsap.Context | null = null;

  function setup() {
    ctx?.revert();
    ctx = null;
    if (typeof window === 'undefined' || !headerEl.value) return;

    ctx = gsap.context(() => {
      const hdr = headerEl.value!;
      const applyAlpha = () => {
        const alpha = Math.min(0.94, Math.max(0, window.scrollY / 96) * 0.94);
        hdr.style.setProperty('--hdr-alpha', alpha.toFixed(3));
        hdr.style.setProperty('--hdr-border-alpha', (alpha * 0.1).toFixed(3));
      };
      applyAlpha();

      ScrollTrigger.create({
        trigger: document.documentElement,
        start: 0,
        end: 96,
        scrub: true,
        onUpdate: (self) => {
          const alpha = Math.min(0.94, Math.max(0, self.progress * 0.94));
          hdr.style.setProperty('--hdr-alpha', alpha.toFixed(3));
          hdr.style.setProperty('--hdr-border-alpha', (alpha * 0.1).toFixed(3));
        },
        onRefresh: applyAlpha,
      });

      if (!prefersReducedMotion() && heroEl.value && trackEl.value) {
        gsap.fromTo(
          trackEl.value,
          { yPercent: 0 },
          {
            yPercent: 8,
            ease: 'none',
            force3D: true,
            scrollTrigger: {
              trigger: heroEl.value,
              start: 'top top',
              end: 'bottom top',
              scrub: 0.25,
            },
          },
        );
      }
    });
  }

  watch(
    [heroEl, headerEl, trackEl],
    () => {
      requestAnimationFrame(() => setup());
    },
    { immediate: true },
  );

  onBeforeUnmount(() => {
    ctx?.revert();
    ctx = null;
  });

  return { refreshHeroScroll: setup };
}

export function useCoverParallax(
  heroEl: Ref<HTMLElement | null>,
  imgEl: Ref<HTMLElement | null>,
) {
  let ctx: gsap.Context | null = null;

  function setup() {
    ctx?.revert();
    ctx = null;
    if (typeof window === 'undefined' || prefersReducedMotion()) return;
    if (!heroEl.value || !imgEl.value) return;

    ctx = gsap.context(() => {
      gsap.fromTo(
        imgEl.value!,
        { yPercent: 0 },
        {
          yPercent: 10,
          ease: 'none',
          force3D: true,
          scrollTrigger: {
            trigger: heroEl.value!,
            start: 'top top',
            end: 'bottom top',
            scrub: 0.25,
          },
        },
      );
    });
  }

  watch(
    [heroEl, imgEl],
    () => {
      requestAnimationFrame(() => setup());
    },
    { immediate: true },
  );

  onBeforeUnmount(() => {
    ctx?.revert();
    ctx = null;
  });
}

export function useSectionReveal(rootEl: Ref<HTMLElement | null>) {
  let ctx: gsap.Context | null = null;

  function setup() {
    ctx?.revert();
    ctx = null;
    if (typeof window === 'undefined' || !rootEl.value || prefersReducedMotion()) return;

    ctx = gsap.context(() => {
      const sections = rootEl.value?.querySelectorAll<HTMLElement>('[data-reveal]');
      sections?.forEach((section) => {
        const rect = section.getBoundingClientRect();
        if (rect.top < window.innerHeight * 0.92) {
          gsap.set(section, { opacity: 1, y: 0, clearProps: 'transform,opacity' });
          return;
        }
        gsap.fromTo(
          section,
          { y: 18, opacity: 0 },
          {
            y: 0,
            opacity: 1,
            duration: 0.42,
            ease: 'power3.out',
            force3D: true,
            clearProps: 'transform,opacity',
            scrollTrigger: {
              trigger: section,
              start: 'top 92%',
              once: true,
            },
          },
        );
      });
    }, rootEl.value);
  }

  watch(
    rootEl,
    () => {
      requestAnimationFrame(() => setup());
    },
    { immediate: true },
  );

  onBeforeUnmount(() => {
    ctx?.revert();
    ctx = null;
  });

  return { refreshReveals: setup };
}
