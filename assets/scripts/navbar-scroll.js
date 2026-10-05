// Auto-hide navbar: tracks scroll position/direction and mirrors it onto
// <html data-nav-top="true|false" data-nav-hidden="true|false">.
// All visual behaviour lives in assets/styles/navbar.scss and reacts to those
// attributes, so scrolling never triggers a Dioxus re-render.
(() => {
  const TOP_THRESHOLD = 8; // px from the top that still counts as "at the top"
  const MIN_DELTA = 6; // ignore scroll jitter smaller than this
  const HIDE_AFTER = 80; // don't hide until scrolled past this

  const root = document.documentElement;
  let last = Math.max(window.scrollY, 0);

  const update = () => {
    const y = Math.max(window.scrollY, 0); // clamp iOS rubber-banding
    const atTop = y < TOP_THRESHOLD;
    root.dataset.navTop = String(atTop);

    if (atTop) {
      root.dataset.navHidden = "false";
      last = y;
    } else if (Math.abs(y - last) > MIN_DELTA) {
      // Hide when scrolling down (past the first bit), show when scrolling up.
      root.dataset.navHidden = String(y > last && y > HIDE_AFTER);
      last = y;
    }
  };

  window.addEventListener("scroll", update, { passive: true });
  update();
})();
