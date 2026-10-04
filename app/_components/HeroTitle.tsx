import { Text, Title } from '@mantine/core';

export type Typography = 'sans' | 'mono' | 'mixed';

/** Un tros del titular. `strong` marca el que s'emfatitza a la variant `mixed`. */
export type TitleSegment = { text: string; strong?: boolean };

/**
 * Titular del hero, compartit per les tres estructures (`websummit`, `slush`,
 * `editorial`) perquè l'eix TIPOGRAFIA de `/lab` es pugui aïllar de l'eix
 * estructura: la mateixa frase, tres tractaments.
 *
 * - `sans`   — Mona Sans, un sol pes (800). El default d'abans.
 * - `mono`   — monoespaiada, pes mitjà i tracking negatiu. Registre "tècnic"
 *              (referència: t3chfest.es, UC3M, 01/09/2026) — la personalitat
 *              la fa la lletra, no el fons.
 * - `mixed`  — pesos mixtos dins la mateixa frase (referència: slush.org):
 *              el que NO s'emfatitza baixa a pes 400 + color atenuat.
 *
 * ⚠️ El color atenuat de `mixed` és el punt de risc d'accessibilitat de tot el
 * hero: memenginy.cat és un site institucional UAB → WCAG 2.1 AA és obligació
 * legal (EN 301 549), no preferència. Per això `dimColor` és un PARÀMETRE i no
 * un gris fix: cada estructura hi passa un to ja mesurat contra el SEU fons
 * (sobre foto amb scrim no és el mateix que sobre un pla sòlid).
 */
export function HeroTitle({
  segments,
  typography = 'sans',
  color = 'white',
  dimColor = 'gray.4',
  fz,
  maw,
  mt,
}: {
  segments: TitleSegment[];
  typography?: Typography;
  color?: string;
  dimColor?: string;
  fz?: Record<string, number> | number;
  maw?: number;
  mt?: string | number;
}) {
  const isMono = typography === 'mono';

  return (
    <Title
      order={1}
      c={color}
      fz={fz}
      lh={isMono ? 1.15 : 1.08}
      mt={mt}
      maw={maw}
      style={
        isMono
          ? { fontFamily: 'var(--font-mono), ui-monospace, monospace', letterSpacing: '-0.03em', fontWeight: 500 }
          : undefined
      }
    >
      {segments.map((s, i) =>
        typography === 'mixed' ? (
          <Text
            key={i}
            component="span"
            fz="inherit"
            c={s.strong ? color : dimColor}
            fw={s.strong ? 800 : 400}
            style={{ fontFamily: 'inherit' }}
          >
            {s.text}
          </Text>
        ) : (
          <Text key={i} component="span" fz="inherit" c={color} fw={isMono ? 500 : 800} style={{ fontFamily: 'inherit' }}>
            {s.text}
          </Text>
        ),
      )}
    </Title>
  );
}
