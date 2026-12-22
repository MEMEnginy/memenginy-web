// Touch / pointer gestures for the `Gallery` lightbox (<dialog class="gallery__lightbox">):
//   swipe left  -> next photo       (clicks the existing "next" button)
//   swipe right -> previous photo   (clicks the existing "prev" button)
//   swipe down  -> close the viewer (clicks the existing "close" button)
//
// The Rust component keeps owning the state (which photo is open); this script
// only moves the photo under the finger and, once the gesture is committed,
// clicks the matching button. Dragging therefore never triggers a Dioxus
// re-render. It uses Pointer Events, so it works for touch, pen and mouse.
(() => {
  if (window.__gallerySwipe) return; // the script tag can be added more than once
  window.__gallerySwipe = true;

  const LOCK = 10; // px before the gesture picks an axis
  const DISTANCE = 70; // px to commit a horizontal swipe
  const DISMISS = 110; // px to commit a swipe down
  const FLING = 0.5; // px/ms: a quick flick commits even if it is short
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)");

  let g = null; // the gesture in progress
  let suppressClick = false;

  const settle = (ms) => (reduce.matches ? 0 : ms);

  const reset = (g) => {
    g.stage.style.transition = "";
    g.stage.style.transform = "";
    g.stage.style.opacity = "";
    g.dialog.style.transition = "";
    g.dialog.style.opacity = "";
  };

  const animateBack = (g) => {
    const t = settle(200);
    g.stage.style.transition = `transform ${t}ms ease, opacity ${t}ms ease`;
    g.dialog.style.transition = `opacity ${t}ms ease`;
    g.stage.style.transform = "";
    g.stage.style.opacity = "";
    g.dialog.style.opacity = "";
    setTimeout(() => reset(g), t + 20);
  };

  const press = (g, name) => g.dialog.querySelector(`.gallery__control--${name}`)?.click();

  const commitHorizontal = (g, dx) => {
    const next = dx < 0;
    const t = settle(140);
    g.stage.style.transition = `transform ${t}ms ease-in, opacity ${t}ms ease-in`;
    g.stage.style.transform = `translateX(${(next ? -1 : 1) * window.innerWidth * 0.6}px)`;
    g.stage.style.opacity = "0";
    setTimeout(() => {
      // The new photo slides in from the side it will be reached from.
      g.dialog.dataset.swipe = next ? "next" : "prev";
      reset(g);
      press(g, next ? "next" : "prev");
      setTimeout(() => delete g.dialog.dataset.swipe, 400);
    }, t);
  };

  const commitDismiss = (g) => {
    const t = settle(160);
    g.stage.style.transition = `transform ${t}ms ease-in, opacity ${t}ms ease-in`;
    g.dialog.style.transition = `opacity ${t}ms ease-in`;
    g.stage.style.transform = `translateY(${window.innerHeight * 0.5}px)`;
    g.stage.style.opacity = "0";
    g.dialog.style.opacity = "0";
    setTimeout(() => {
      press(g, "close");
      // The dialog is closed by now; leave nothing behind for the next time.
      setTimeout(() => reset(g), 300);
    }, t);
  };

  document.addEventListener("pointerdown", (e) => {
    if (g || (e.pointerType === "mouse" && e.button !== 0)) return;
    const dialog = e.target.closest?.(".gallery__lightbox");
    if (!dialog || !dialog.open || e.target.closest("button")) return;
    const stage = dialog.querySelector(".gallery__stage");
    if (!stage) return;
    g = { id: e.pointerId, dialog, stage, x0: e.clientX, y0: e.clientY, t0: e.timeStamp, axis: null, dx: 0, dy: 0 };
    stage.style.transition = "none";
    dialog.style.transition = "none";
  });

  document.addEventListener("pointermove", (e) => {
    if (!g || e.pointerId !== g.id) return;
    const dx = e.clientX - g.x0;
    const dy = e.clientY - g.y0;

    if (!g.axis) {
      if (Math.hypot(dx, dy) < LOCK) return;
      // Swiping up does nothing, so it is not tracked at all.
      g.axis = Math.abs(dx) > Math.abs(dy) ? "x" : dy > 0 ? "y" : "none";
      // Capture only once it is a real drag, so a plain tap on the backdrop
      // still reaches the backdrop (and closes the viewer).
      if (g.axis !== "none") g.dialog.setPointerCapture?.(e.pointerId);
    }
    if (g.axis === "none") return;

    g.dx = dx;
    g.dy = Math.max(dy, 0);
    if (g.axis === "x") {
      g.stage.style.transform = `translateX(${dx}px)`;
      g.stage.style.opacity = String(Math.max(0.35, 1 - Math.abs(dx) / (window.innerWidth * 1.2)));
    } else {
      g.stage.style.transform = `translateY(${g.dy}px)`;
      g.dialog.style.opacity = String(Math.max(0.25, 1 - g.dy / (window.innerHeight * 0.7)));
    }
  });

  const finish = (e, cancelled) => {
    if (!g || e.pointerId !== g.id) return;
    const done = g;
    g = null;
    try {
      done.dialog.releasePointerCapture?.(e.pointerId);
    } catch (_) {}

    if (done.axis !== "x" && done.axis !== "y") {
      reset(done);
      return;
    }

    // The drag must not end as a click on whatever is under the finger.
    suppressClick = true;
    setTimeout(() => (suppressClick = false), 50);

    const v = Math.abs(done.axis === "x" ? done.dx : done.dy) / Math.max(1, e.timeStamp - done.t0);
    if (!cancelled && done.axis === "x" && (Math.abs(done.dx) > DISTANCE || (v > FLING && Math.abs(done.dx) > 30))) {
      commitHorizontal(done, done.dx);
    } else if (!cancelled && done.axis === "y" && (done.dy > DISMISS || (v > FLING && done.dy > 40))) {
      commitDismiss(done);
    } else {
      animateBack(done);
    }
  };

  document.addEventListener("pointerup", (e) => finish(e, false));
  document.addEventListener("pointercancel", (e) => finish(e, true));
  document.addEventListener(
    "click",
    (e) => {
      if (!suppressClick) return;
      e.stopPropagation();
      e.preventDefault();
    },
    true
  );
})();
