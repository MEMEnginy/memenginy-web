// Fades the sponsor logos (every `SponsorGrid`: home page and the companies
// page) and the gallery thumbnails (every `Gallery`) in one after the other the
// first time they scroll into view.
//
// The CSS (assets/styles/components/sponsor-grid.scss and gallery.scss) hides
// the items only while <html class="sponsor-reveal"> is set, which this script
// does itself, so without JS (or without IntersectionObserver, or with reduced
// motion) they are simply visible. Each item gets `data-revealed` once, and its
// opacity/transform transition does the rest; an item that has been revealed is
// never observed again. Several items entering the viewport together are
// staggered with `--reveal-delay`. Scrolling never triggers a Dioxus render.
//
// The images are `loading="lazy"`, so an item that scrolls into view may still
// be waiting for its picture. It then stays hidden until the image has loaded
// (or failed, or LOAD_TIMEOUT has passed), which is what masks the loading:
// nothing shows up as an empty box that fills in later.
(() => {
  if (window.__sponsorReveal) return; // the script tag can be added more than once
  window.__sponsorReveal = true;

  if (!("IntersectionObserver" in window)) return;
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;

  const STEP = 90; // ms between consecutive items
  const LOAD_TIMEOUT = 4000; // ms to wait for an image before showing the item anyway
  const ITEM = ".sponsor-grid__item, .gallery__item";

  document.documentElement.classList.add("sponsor-reveal");

  const reveal = (el, delay) => {
    observer.unobserve(el);
    if (delay) {
      el.style.setProperty("--reveal-delay", `${delay}ms`);
      el.addEventListener("transitionend", () => el.style.removeProperty("--reveal-delay"), { once: true });
    }
    el.dataset.revealed = "true";
  };

  // Reveals `el` now if its image (if any) is ready; otherwise as soon as it
  // is. The stagger delay is for items that show up together, so an item that
  // had to wait for its image just appears.
  const show = (el, delay) => {
    if (el.dataset.revealed || el.dataset.revealPending) return;
    const img = el.querySelector("img");
    if (!img || img.complete) return reveal(el, delay);

    el.dataset.revealPending = "true";
    let done = false;
    const go = () => {
      if (done) return;
      done = true;
      delete el.dataset.revealPending;
      reveal(el, 0);
    };
    img.addEventListener("load", go, { once: true });
    img.addEventListener("error", go, { once: true });
    setTimeout(go, LOAD_TIMEOUT);
  };

  const observer = new IntersectionObserver(
    (entries) => {
      // Reading order, not the order the browser happened to report them in.
      entries.sort((a, b) =>
        a.target.compareDocumentPosition(b.target) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1
      );
      let n = 0;
      for (const entry of entries) {
        if (entry.isIntersecting) {
          show(entry.target, n++ * STEP);
        } else if (entry.boundingClientRect.top < 0) {
          // Already scrolled past (e.g. a jump to an anchor further down).
          show(entry.target, 0);
        }
      }
    },
    // An item counts once it is a little inside the viewport, not just its edge.
    { rootMargin: "0px 0px -8% 0px" }
  );

  let queued = false;
  const scan = () => {
    queued = false;
    for (const el of document.querySelectorAll(`${ITEM}:not([data-reveal-watched])`)) {
      el.dataset.revealWatched = "true";
      observer.observe(el);
    }
  };

  // The grids come and go with client-side navigation.
  new MutationObserver(() => {
    if (!queued) {
      queued = true;
      requestAnimationFrame(scan);
    }
  }).observe(document.body, { childList: true, subtree: true });
  scan();
})();
