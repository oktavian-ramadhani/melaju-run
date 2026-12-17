type ModalPopHandler = (ev: PopStateEvent) => void;

let installed = false;
let activeHandler: ModalPopHandler | null = null;
let swallowCount = 0;
let backResolvers: Array<() => void> = [];

function resolveBackWaiters() {
  const pending = backResolvers;
  backResolvers = [];
  pending.forEach((fn) => fn());
}

function onWindowPopstate(ev: PopStateEvent) {
  if (swallowCount > 0) {
    swallowCount -= 1;
    ev.stopImmediatePropagation();
    resolveBackWaiters();
    return;
  }
  if (activeHandler) {
    activeHandler(ev);
  }
}

// Install once at app bootstrap BEFORE Inertia registers its own window popstate listener
export function installModalPopstateGuard() {
  if (installed || typeof window === 'undefined') return;
  installed = true;
  window.addEventListener('popstate', onWindowPopstate, true);
}

export function setModalPopHandler(handler: ModalPopHandler | null) {
  activeHandler = handler;
}

export function performSwallowedBack(): Promise<void> {
  if (typeof window === 'undefined') return Promise.resolve();
  swallowCount += 1;
  return new Promise<void>((resolve) => {
    let done = false;
    const finish = () => {
      if (done) return;
      done = true;
      resolve();
    };
    backResolvers.push(finish);
    window.history.back();
    setTimeout(() => {
      if (!done && swallowCount > 0) {
        swallowCount -= 1;
      }
      finish();
    }, 80);
  });
}
