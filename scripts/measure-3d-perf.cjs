/**
 * Arnès de mesura del món 3D (`/preview-world`).
 *
 * Per què existeix: "va més ràpid" no és una mesura. Aquest script dona
 * els tres números que decideixen si val la pena optimitzar res —draw calls
 * per frame, frametime i FPS— i permet comparar ABANS/DESPRÉS d'un canvi
 * en lloc d'afirmar-ho.
 *
 * Ús:
 *   1) `pnpm dev` (o `next start`) i apunta BASE al port correcte.
 *   2) Chrome amb depuració remota al 9222 (mateix que fa servir /dev-browser).
 *      Cal un navegador REAL: en headless amb SwiftShader els FPS no volen dir
 *      res, perquè el renderitzat va per software.
 *   3) node scripts/measure-3d-perf.cjs [baseUrl]
 *
 * ⚠️ El comptador de TRIANGLES és orientatiu i infravalora l'escena
 * instanciada: `drawElementsInstanced` dibuixa N instàncies però aquí se li
 * sumen els índexs UNA sola vegada. El número que serveix per comparar és el
 * de DRAW CALLS, que sí és exacte.
 *
 * Baseline mesurat 01/09/2026 (RTX 4070, Chrome 151, DPR 1):
 *   - abans d'instanciar la multitud: 420 draw calls/frame
 *   - després:                        108 draw calls/frame  (−74%)
 *   - FPS sense canvis (56-57): l'escena ja anava clavada al sostre de vsync,
 *     o sigui que el guany NO es veu en aquesta màquina — es veu en GPU
 *     integrada i mòbil, que és on són els estudiants.
 */
// `playwright-core` i no `playwright`: només ens cal enganxar-nos per CDP a un
// Chrome que ja corre, no llançar-ne cap — així no s'arrossega la descàrrega
// de navegadors al `pnpm install` de tothom.
const { chromium } = require('playwright-core');

const BASE = process.argv[2] || 'http://localhost:3001';
const CDP = 'http://localhost:9222';

const PROBE = `
(() => {
  window.__perf = { calls: 0, tris: 0, frames: 0, times: [] };
  const patch = (proto) => {
    if (!proto) return;
    for (const fn of ['drawElements','drawArrays','drawElementsInstanced','drawArraysInstanced']) {
      const orig = proto[fn];
      if (!orig) continue;
      proto[fn] = function (...args) {
        window.__perf.calls++;
        if (fn.startsWith('drawElements')) window.__perf.tris += (args[1]|0) / 3;
        return orig.apply(this, args);
      };
    }
  };
  patch(window.WebGLRenderingContext && WebGLRenderingContext.prototype);
  patch(window.WebGL2RenderingContext && WebGL2RenderingContext.prototype);
  let last = performance.now();
  const tick = () => {
    const now = performance.now();
    window.__perf.times.push(now - last);
    last = now; window.__perf.frames++;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
})();
`;

async function sample(page, label, seconds = 4) {
  await page.evaluate(() => {
    window.__perf.calls = 0; window.__perf.tris = 0;
    window.__perf.frames = 0; window.__perf.times = [];
  });
  await page.waitForTimeout(seconds * 1000);
  const r = await page.evaluate(() => {
    // Es descarten els primers frames: inclouen compilació de shaders.
    const t = window.__perf.times.slice(5).sort((a, b) => a - b);
    return {
      frames: window.__perf.frames,
      calls: window.__perf.calls,
      med: t[Math.floor(t.length / 2)] || 0,
      p95: t[Math.floor(t.length * 0.95)] || 0,
    };
  });
  const perFrame = r.frames ? r.calls / r.frames : 0;
  console.log(
    `${label.padEnd(26)} fps~${(1000 / r.med).toFixed(1).padStart(5)}` +
      `  med ${r.med.toFixed(1).padStart(5)}ms  p95 ${r.p95.toFixed(1).padStart(6)}ms` +
      `  |  draw calls/frame ${perFrame.toFixed(0).padStart(5)}`,
  );
  return perFrame;
}

(async () => {
  let browser;
  try {
    browser = await chromium.connectOverCDP(CDP);
  } catch {
    console.error(
      `No hi ha cap Chrome escoltant a ${CDP}.\n` +
        'Arrenca\'l amb --remote-debugging-port=9222 (veure el skill /dev-browser).',
    );
    process.exit(2);
  }

  const ctx = browser.contexts()[0];
  await ctx.addInitScript(PROBE);
  const page = await ctx.newPage();
  await page.bringToFront();

  const env = await page.evaluate(() => {
    const c = document.createElement('canvas');
    const gl = c.getContext('webgl2');
    const dbg = gl && gl.getExtension('WEBGL_debug_renderer_info');
    return {
      gpu: dbg ? gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL) : 'n/a',
      dpr: window.devicePixelRatio,
    };
  });
  console.log(`GPU: ${env.gpu} | devicePixelRatio: ${env.dpr}\n`);

  await page.goto(`${BASE}/preview-world`, { waitUntil: 'networkidle' });
  await page.waitForTimeout(2500);
  await page.bringToFront();
  await sample(page, 'aeri (escena sencera)');

  // ScrollControls escolta la roda sobre el SEU element, no la pàgina:
  // un `window.scrollTo()` aquí no mou la càmera i donaria un fals negatiu.
  await page.mouse.move(800, 500);
  await page.mouse.wheel(0, 2650);
  await page.waitForTimeout(1500);
  await sample(page, 'stands (primer pla)');

  await page.close();
  await browser.close();
})();
