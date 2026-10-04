'use client';

import { useRef, type ReactNode } from 'react';
import { Box } from '@mantine/core';

/**
 * Inclinació 3D (`perspective` + `rotateX/rotateY`) que segueix el punter —
 * CSS pur, sense cap llibreria. Embolcalla qualsevol targeta amb imatge
 * (`.meme-gallery-item` ja porta el zoom d'`:hover`; aquest component hi
 * afegeix l'eix de rotació). Explorat 01/09/2026 (Capa A del pla 3D).
 *
 * `prefers-reduced-motion` es respecta ignorant el moviment del punter —
 * la targeta es queda plana, mai "penjada" a mig gir com passava amb el
 * fade-in que es va treure abans.
 */
export function TiltCard({ children }: { children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const reduceMotion = useRef(false);

  if (typeof window !== 'undefined' && reduceMotion.current === false) {
    reduceMotion.current = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  }

  function handleMove(e: React.MouseEvent<HTMLDivElement>) {
    if (reduceMotion.current) return;
    const node = ref.current;
    if (!node) return;
    const rect = node.getBoundingClientRect();
    const px = (e.clientX - rect.left) / rect.width - 0.5; // -0.5..0.5
    const py = (e.clientY - rect.top) / rect.height - 0.5;
    const maxDeg = 8;
    node.style.transform = `perspective(800px) rotateX(${(-py * maxDeg).toFixed(2)}deg) rotateY(${(px * maxDeg).toFixed(2)}deg) scale3d(1.02, 1.02, 1.02)`;
  }

  function handleLeave() {
    const node = ref.current;
    if (!node) return;
    node.style.transform = 'perspective(800px) rotateX(0deg) rotateY(0deg) scale3d(1, 1, 1)';
  }

  return (
    <Box
      ref={ref}
      onMouseMove={handleMove}
      onMouseLeave={handleLeave}
      style={{ transition: 'transform 0.15s ease-out', willChange: 'transform' }}
    >
      {children}
    </Box>
  );
}
