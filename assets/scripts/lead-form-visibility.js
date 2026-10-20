// Companies page helpers for the form (#formulari).
//
// Mirrors "is the companies form (#formulari) on screen?" onto
// <html data-lead-form-in-view="true|false">, so the CSS can hide the floating
// "Contacta'ns!" button (assets/styles/empreses.scss) while the form it points
// to is already visible. Same approach as countdown-visibility.js: an
// IntersectionObserver for the form, and a MutationObserver because the form
// comes and goes with client-side navigation.
(() => {
  if (!("IntersectionObserver" in window)) return; // the button just stays visible

  const root = document.documentElement;
  let watched = null;
  let observer = null;

  const watch = (el) => {
    if (el === watched) return;

    observer?.disconnect();
    observer = null;
    watched = el;

    if (!el) {
      delete root.dataset.leadFormInView;
      return;
    }

    observer = new IntersectionObserver(
      (entries) => {
        if (!el.isConnected) {
          sync();
          return;
        }
        root.dataset.leadFormInView = String(entries[entries.length - 1].isIntersecting);
      },
      // Counts as visible once a bit of the form itself shows, not just its edge.
      { rootMargin: "0px 0px -20% 0px" }
    );
    observer.observe(el);
  };

  const sync = () => watch(document.getElementById("formulari"));

  new MutationObserver(sync).observe(document.body, { childList: true, subtree: true });
  sync();

  // Arriving from another page at /empreses#formulari (the home page's
  // "Ets empresa?" button): the browser jumps to the form by itself, but the
  // images above it can finish loading later and push it down. Re-align once
  // everything has loaded.
  if (location.hash === "#formulari") {
    window.addEventListener(
      "load",
      () => document.getElementById("formulari")?.scrollIntoView(),
      { once: true }
    );
  }
})();
