// Mirrors "is the full-size countdown on screen?" onto
// <html data-countdown-in-view="true|false">. The attribute is removed when the
// current page has no full-size countdown.
//
// The navbar's compact countdown fades in and out purely in CSS
// (assets/styles/navbar.scss) based on that attribute, so scrolling never
// triggers a Dioxus re-render. An IntersectionObserver reports changes only
// when they happen (no scroll listener, no layout reads) and is supported by
// every browser from the last several years.
//
// The "full-size" countdown is any `.countdown` that isn't `.countdown--compact`.
// It comes and goes with client-side navigation, so a MutationObserver
// (childList only, so the per-second text ticks don't wake it) notices when it
// is added or removed.
(() => {
  if (!("IntersectionObserver" in window)) return; // CSS then falls back to its defaults

  const SELECTOR = ".countdown:not(.countdown--compact)";
  const root = document.documentElement;

  let watched = null;
  let observer = null;

  const publish = (inView) => {
    const value = String(inView);
    if (root.dataset.countdownInView !== value) {
      root.dataset.countdownInView = value;
    }
  };

  const watch = (el) => {
    if (el === watched) return;

    observer?.disconnect();
    observer = null;
    watched = el;

    if (!el) {
      delete root.dataset.countdownInView;
      return;
    }

    // The fixed navbar covers the top of the viewport, so a countdown scrolled
    // under it counts as out of view (which is when the navbar's copy shows).
    const header = document.querySelector(".site-header");
    const covered = header ? header.offsetHeight : 0;

    observer = new IntersectionObserver(
      (entries) => {
        // The element can be removed while observed; resync instead of trusting it.
        if (!el.isConnected) {
          sync();
          return;
        }
        publish(entries[entries.length - 1].isIntersecting);
      },
      { rootMargin: `-${covered}px 0px 0px 0px` }
    );
    observer.observe(el);
  };

  const sync = () => watch(document.querySelector(SELECTOR));

  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true });
  sync();
})();
