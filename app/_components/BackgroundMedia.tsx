'use client';

import Image from 'next/image';
import dynamic from 'next/dynamic';

// `three.js` toca APIs de navegador en importar-se — SEMPRE dinàmic amb
// `ssr:false`. Per això aquest fitxer sencer és `'use client'` (Next.js no
// permet `ssr:false` dins d'un Server Component).
const SpatialPhoto = dynamic(() => import('./SpatialPhoto').then((m) => m.SpatialPhoto), { ssr: false });

/**
 * Fons intercanviable del hero — foto estàtica, vídeo en bucle, o "spatial
 * photo" 3D (Capa B del pla 3D, 01/09/2026). Extret 01/09/2026 perquè `/lab`
 * pugui comparar les opcions sense duplicar el `<Image>`/`<video>`/`<Canvas>`
 * a cada variant de Hero.
 *
 * El vídeo és un tall de 8-10s del teaser oficial de la 12a edició (2026,
 * `TEASER MEMe 2026.mp4`, recuperat i verificat a
 * `uab/enginyeria/memenginy/arxiu-historic/raw/r16-aftermovie-2026.md`) —
 * retallat i comprimit amb ffmpeg (596 MB → 2,7 MB, sense àudio, 1600px).
 *
 * El "3d" col·loca 3 fotos reals com a plans a profunditats diferents dins
 * d'una escena three.js (2n intent — el 1r, deformar una foto amb un mapa
 * de profunditat, es va descartar per artefactes a les vores) — veure
 * `SpatialPhoto.tsx`.
 */
export function BackgroundMedia({ type = 'photo' }: { type?: 'photo' | 'video' | '3d' | 'flat' }) {
  // `flat` (01/09/2026): sense cap mèdia. Existeix per poder provar QUALSEVOL
  // estructura de hero sense fotografia ni vídeo — és la condició real de
  // l'equip cada any abans de tenir les fotos de l'edició. Degradat de marca
  // (morat → negre → cian, els colors de l'ADR-008) en comptes d'un pla sòlid
  // perquè el text de sobre tingui sempre el mateix contrast.
  if (type === 'flat') {
    return (
      <div
        style={{
          position: 'absolute',
          inset: 0,
          background:
            'radial-gradient(120% 90% at 15% 0%, var(--mantine-color-spark-8) 0%, transparent 55%), radial-gradient(110% 80% at 100% 100%, var(--mantine-color-cyan-8) 0%, transparent 50%), var(--mantine-color-ink-6)',
        }}
      />
    );
  }

  if (type === '3d') {
    return (
      <div style={{ position: 'absolute', inset: 0, background: '#000' }}>
        <SpatialPhoto />
      </div>
    );
  }

  if (type === 'video') {
    return (
      // eslint-disable-next-line jsx-a11y/media-has-caption -- decoratiu, sense àudio
      <video
        autoPlay
        muted
        loop
        playsInline
        style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'cover' }}
      >
        <source src="/img/fira-2026/hero-loop.mp4" type="video/mp4" />
      </video>
    );
  }

  return (
    <Image
      src="/img/fira-2026/hero-tent-networking.jpg"
      alt="Zona d'entrevistes 1 a 1 de la MEMEnginy 2026, sota la carpa amb el backdrop de la fira"
      fill
      sizes="100vw"
      style={{ objectFit: 'cover' }}
      priority
    />
  );
}
