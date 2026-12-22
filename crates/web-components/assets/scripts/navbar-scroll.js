// Mirrors "is the page scrolled to the top?" onto <html data-nav-top="true|false">.
// All visual behaviour lives in assets/styles/navbar.scss and reacts to that
// attribute, so scrolling never triggers a Dioxus re-render.
//
// This can't be pure CSS yet: the only CSS way to react to scroll position is
// scroll-driven animations (`animation-timeline: scroll()`), which Firefox
// still ships behind a flag.
(() => {
  const TOP_THRESHOLD = 8; // px from the top that still counts as "at the top"

  const root = document.documentElement;

  const update = () => {
    // Math.max clamps iOS rubber-banding (negative scrollY).
    const atTop = Math.max(window.scrollY, 0) < TOP_THRESHOLD;
    const value = String(atTop);
    // Only touch the DOM when the state actually flips.
    if (root.dataset.navTop !== value) {
      root.dataset.navTop = value;
    }
  };

  window.addEventListener("scroll", update, { passive: true });
  update();
})();
