'use client';

import { useEffect, useState } from 'react';
import { Box } from '@mantine/core';

/**
 * Panell tipus taulell d'aeroport (split-flap): files de cel·les
 * monoespaiades que van canviant de paraula, una fila cada cop.
 *
 * És l'element FIRMA de la variant `editorial` de `/lab` — la via que no depèn
 * de tenir banc de fotos ni vídeo (referència: t3chfest.es de la UC3M,
 * capturada l'01/09/2026: mateixa mida d'event, mateix pressupost, i el seu
 * taulell aguanta els 390px reflowint a files curtes).
 *
 * Cadència deliberadament LENTA i una sola fila alhora: Albert 01/09/2026,
 * *"no quiero forzar animaciones, fade-ins/fade-outs"* — això no és un fade
 * decoratiu escampat pels components, és un únic mecanisme que aguanta el
 * significat (què hi passa, a la fira). Amb `prefers-reduced-motion` el gir
 * desapareix i el taulell es queda quiet a la primera paraula de cada fila.
 */

/** Cada fila cicla per les seves paraules; la mida de la fila la fixa la més llarga. */
const ROWS: string[][] = [
  ['ENTREVISTES 1 A 1', 'CV I PORTFOLI', 'PRIMERA FEINA'],
  ['CONFERENCIES', 'TALLERS', 'DEMOS'],
  ['ENGINYERIA', 'INFORMATICA', 'DADES I IA'],
  ['80 EMPRESES', '1.500 ASSISTENTS', '12 EDICIONS'],
  ['NETWORKING', 'BEQUES', 'PRACTIQUES'],
];

const CYCLE_MS = 2600;

export function SplitFlapBoard({ animate = true }: { animate?: boolean }) {
  // Índex de paraula actual per fila. Arrenca tot a 0 → el primer paint és
  // determinista i igual al que veu qui té reduced-motion.
  const [idx, setIdx] = useState<number[]>(() => ROWS.map(() => 0));

  useEffect(() => {
    if (!animate) return;
    const reduced = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;

    let tick = 0;
    const id = window.setInterval(() => {
      // Una sola fila per tick, en ordre — mai totes alhora.
      const row = tick % ROWS.length;
      tick += 1;
      setIdx((prev) => prev.map((v, i) => (i === row ? (v + 1) % ROWS[i].length : v)));
    }, CYCLE_MS);

    return () => window.clearInterval(id);
  }, [animate]);

  const cols = Math.max(...ROWS.flat().map((w) => w.length));

  return (
    <Box
      // El taulell sencer és decoratiu-redundant per a un lector de pantalla:
      // les mateixes dades ja són al titular i a les xifres de sota.
      aria-hidden
      style={{ display: 'flex', flexDirection: 'column', gap: 'clamp(3px, 0.5vw, 6px)', width: '100%' }}
    >
      {ROWS.map((words, r) => {
        const word = words[idx[r]];
        const cells = word.padEnd(cols, ' ').slice(0, cols).split('');
        return (
          <Box
            key={r}
            style={{
              display: 'grid',
              gridTemplateColumns: `repeat(${cols}, minmax(0, 1fr))`,
              gap: 'clamp(2px, 0.35vw, 5px)',
            }}
          >
            {cells.map((ch, c) => (
              <Box
                // La `key` inclou la paraula: en canviar, React remunta la
                // cel·la i el keyframe CSS torna a disparar-se (amb el retard
                // escalonat per columna) sense cap estat d'animació a mà.
                key={`${r}-${c}-${word}`}
                className="meme-flap"
                style={{ animationDelay: `${c * 35}ms` }}
              >
                {ch === ' ' ? ' ' : ch}
              </Box>
            ))}
          </Box>
        );
      })}
    </Box>
  );
}
