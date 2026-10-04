import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { createNextConfig } from '@escola-enginyeria-uab/config/next';

// Config compartida de l'ecosistema (transpilació monorepo, tree-shaking Mantine,
// imatges AVIF/WebP, compressió, headers de seguretat). Overrides per app entre parèntesis.
//
// ⚠️ La versió PUBLICADA de `@escola-enginyeria-uab/config@0.1.0` (GitHub Packages)
// és STALE respecte al codi local d'`enginyeria-web`: no porta `output: 'standalone'`
// ni `outputFileTracingRoot` — es van afegir al monorepo després de l'últim publish.
// Sense `output: 'standalone'`, `next build` no genera `.next/standalone` i el
// Dockerfile de Cloud Run falla a `COPY .next/standalone` (verificat 01/09/2026).
// Override explícit fins que es republiqui el paquet (workflow "Publish shared
// packages" a `enginyeria-web`) amb la versió que ja inclou standalone.
const PROJECT_ROOT = path.dirname(fileURLToPath(import.meta.url));

export default createNextConfig({
  output: 'standalone',
  outputFileTracingRoot: PROJECT_ROOT,
});
