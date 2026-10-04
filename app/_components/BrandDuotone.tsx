import { Box } from '@mantine/core';

/**
 * Vel duotò de marca sobre una foto — el degradat que fa servir memenginy.cat
 * ARA MATEIX a la portada (mesurat i capturat l'01/09/2026 del site en viu:
 * la foto de la multitud vista en gris i tenyida de morat/magenta a l'esquerra
 * cap a cian a la dreta, amb el logo MEME a sobre).
 *
 * Albert 01/09/2026: *"la foto igual usar un degradado en la foto como el que
 * hay actualmente en la web de memenginy.cat"*. És l'element de continuïtat
 * visual amb el web que la gent ja coneix — per això es replica en comptes
 * d'inventar-ne un de nou.
 *
 * Com està construït (3 capes, l'ordre importa):
 *  1. la foto, desaturada (el duotò necessita una base neutra o els colors de
 *     la roba de la gent lluiten contra el tint);
 *  2. el degradat de marca en `multiply` — el que tenyeix de veritat;
 *  3. un scrim fosc a baix que NO és decoratiu: és el que fa que el text
 *     blanc passi AA sobre el magenta, que és la zona més clara del vel.
 *     memenginy.cat és institucional UAB → WCAG 2.1 AA és obligació legal
 *     (EN 301 549), i el magenta pelat no hi arriba.
 *
 * `strength` permet abaixar el tint quan la foto de sota ha de reconèixer-se
 * (cares, stands) en lloc de llegir-se com a textura.
 */
export function BrandDuotone({ strength = 0.82 }: { strength?: number }) {
  return (
    <>
      {/* 2 — tint de marca: morat/magenta → cian, la diagonal del logo MEME. */}
      <Box
        style={{
          position: 'absolute',
          inset: 0,
          background:
            'linear-gradient(105deg, #4a1a80 0%, #dd00ff 38%, #bb22ff 58%, #00ddff 100%)',
          mixBlendMode: 'multiply',
          opacity: strength,
        }}
      />
      {/* 3 — scrim de llegibilitat, no decoració.
          ⚠️ Calibrat mirant la captura, no a ull: la primera versió pujava a
          0,88 a baix i s'empassava el terç inferior de la foto — el tint només
          es veia a la meitat de dalt i deixava de semblar memenginy.cat, on el
          duotò cobreix el frame sencer. Ara el gradient és més curt i més
          suau, i la llegibilitat del text de sota la garanteixen les targetes
          (que tenen fons propi), no un vel negre sobre tota la imatge. */}
      <Box
        style={{
          position: 'absolute',
          inset: 0,
          background:
            'linear-gradient(to top, rgba(10,10,14,0.62) 0%, rgba(10,10,14,0.34) 30%, rgba(10,10,14,0.06) 65%, rgba(10,10,14,0) 100%)',
        }}
      />
    </>
  );
}
