// Helper for the `Gallery` collage (assets/styles/components/gallery.scss).
//
// 1. Aspect ratio. The collage lays the thumbnails out in justified rows from
//    each photo's width / height, exposed as `--ar` on the <li>. Photos that
//    already carry it (`data-ratio`, e.g. Flickr's) are left alone; for the
//    rest, the ratio is read from the image once it has loaded. Until then the
//    CSS reserves a provisional ratio so `loading="lazy"` keeps working.
// 2. Entrance. Like the sponsor logos (`sponsor-reveal.js`), each thumbnail
//    fades in and rises a little, one after the other, the first time its
//    image has loaded; that masks the pop-in of the lazy-loaded images. The CSS
//    hides the thumbnails only while <html class="gallery-reveal"> is set,
//    which this script does itself, so without JS (or with reduced motion)
//    they are simply visible.
//
// Neither step triggers a Dioxus render. Galleries come and go with
// client-side navigation, so new ones are picked up with a MutationObserver.
(() => {
  if (window.__galleryCollage) return; // the script tag can be added more than once
  window.__galleryCollage = true;

  const STEP = 90; // ms between consecutive thumbnails
  const MAX_STAGGER = 6; // ...for at most this many in one batch
  const ITEM = ".gallery__item";
  const animate = !window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  if (animate) document.documentElement.classList.add("gallery-reveal");

  let pending = [];
  let flushQueued = false;

  const flush = () => {
    flushQueued = false;
    const batch = pending;
    pending = [];
    // Reading order, not the order the images happened to finish loading in.
    batch.sort((a, b) =>
      a.compareDocumentPosition(b) & Node.DOCUMENT_POSITION_FOLLOWING ? -1 : 1
    );
    batch.forEach((el, n) => {
      const delay = Math.min(n, MAX_STAGGER) * STEP;
      if (delay) {
        el.style.setProperty("--reveal-delay", `${delay}ms`);
        el.addEventListener("transitionend", () => el.style.removeProperty("--reveal-delay"), {
          once: true,
        });
      }
      el.dataset.revealed = "true";
    });
  };

  const settle = (li, img) => {
    if (li.dataset.revealed || li.dataset.queued) return;
    if (!li.dataset.ratio && img.naturalWidth && img.naturalHeight) {
      li.style.setProperty("--ar", (img.naturalWidth / img.naturalHeight).toFixed(4));
    }
    li.dataset.queued = "true";
    pending.push(li);
    if (!flushQueued) {
      flushQueued = true;
      requestAnimationFrame(flush);
    }
  };

  const watch = (li) => {
    const img = li.querySelector("img");
    if (!img) return;
    if (img.complete) {
      settle(li, img); // cached, or loaded before this script ran (SSR)
    } else {
      img.addEventListener("load", () => settle(li, img), { once: true });
      // A broken image still has to leave the hidden state.
      img.addEventListener("error", () => settle(li, img), { once: true });
    }
  };

  let queued = false;
  const scan = () => {
    queued = false;
    for (const li of document.querySelectorAll(`${ITEM}:not([data-collage-watched])`)) {
      li.dataset.collageWatched = "true";
      watch(li);
    }
  };

  new MutationObserver(() => {
    if (!queued) {
      queued = true;
      requestAnimationFrame(scan);
    }
  }).observe(document.body, { childList: true, subtree: true });
  scan();
})();
