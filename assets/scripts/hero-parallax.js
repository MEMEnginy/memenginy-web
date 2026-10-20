// Publishes the scroll offset to the hero as CSS custom properties:
//   --hero-scroll  px scrolled while the hero is still (partly) on screen
//   --hero-height  the hero's height in px
// assets/styles/hero.scss turns them into the parallax, fade and blur, so
// scrolling never triggers a Dioxus re-render. Work is batched with
// requestAnimationFrame and stops once the hero is fully scrolled past.
(() => {
  if (window.__heroParallax) return; // the script tag can be added more than once
  window.__heroParallax = true;

  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)");
  let hero = null;
  let height = 0;
  let ticking = false;
  let lastValue = -1;

  const apply = () => {
    ticking = false;
    if (!hero || !hero.isConnected) {
      hero = document.querySelector(".hero");
      lastValue = -1;
      if (!hero) return;
    }
    height = hero.offsetHeight;
    const y = reduce.matches ? 0 : Math.min(Math.max(window.scrollY, 0), height);
    if (y === lastValue) return;
    lastValue = y;
    hero.style.setProperty("--hero-scroll", y.toFixed(1));
    hero.style.setProperty("--hero-height", String(height));
  };

  const request = () => {
    if (!ticking) {
      ticking = true;
      requestAnimationFrame(apply);
    }
  };

  window.addEventListener("scroll", request, { passive: true });
  window.addEventListener("resize", request, { passive: true });
  // The hero appears/disappears with client-side navigation.
  new MutationObserver(() => {
    if (!hero || !hero.isConnected) request();
  }).observe(document.body, { childList: true, subtree: true });
  request();
})();
