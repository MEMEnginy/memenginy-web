'use client';

import { useState } from 'react';
import { Box, Group, SegmentedControl, Text } from '@mantine/core';
import { HeroWebSummit } from '../_components/HeroWebSummit';
import { HeroSlush } from '../_components/HeroSlush';
import { HeroEditorial } from '../_components/HeroEditorial';
import { HeroHybrid } from '../_components/HeroHybrid';
import { HomeBody } from '../_components/HomeBody';
import type { Typography } from '../_components/HeroTitle';

type Background = 'photo' | 'video' | '3d' | 'flat';
type Layout = 'hybrid' | 'websummit' | 'slush' | 'editorial';

/**
 * `/lab` — comparador en viu de components de hero, aïllant variables
 * (estructura × fons × tipografia) en lloc de comparar paquets sencers.
 * Albert 01/09/2026: "trabajaría los componentes por separado y luego
 * combinaciones". Client component perquè el canvi de combinació és
 * instantani, sense recarregar.
 * NOMÉS d'exploració — no enllaçat al nav, esborrar quan es decideixi.
 *
 * El món 3D navegable ha SORTIT d'aquest comparador (Albert, 01/09/2026): *"el
 * mundo navegable lo dejaría para una sección específica de la web tipo 3D /
 * vinculada a la app, a evolucionar más adelante"*. No és un fons de hero, és
 * una peça pròpia — segueix viva i intacta a `/preview-world` (`WorldScrolly`),
 * i és d'allà d'on sortirà aquella secció. Aquí només embrutava l'eix.
 *
 * ── Eixos afegits l'01/09/2026 (tanda de referències) ────────────────────────
 * Venen de capturar i deconstruir 6 webs reals d'event al Chrome (websummit,
 * slush, t3chfest/UC3M, hackthenorth, hackupc). La conclusió que els va
 * provocar: les dues estructures que hi havia depenien TOTES DUES del fons, i
 * cap responia "què fem l'any que encara no tenim fotos de l'edició".
 *
 * - `editorial` (estructura) — la personalitat la fan la lletra i un mecanisme,
 *   no el mèdia. Referència: t3chfest.es.
 * - `flat` (fons) — cap mèdia, degradat de marca. Permet provar qualsevol
 *   estructura en la condició real de partida.
 * - TIPOGRAFIA (eix nou) — `sans` / `mono` / `mixed`. És el canvi més barat i
 *   el que més mou la percepció; abans estava cablejat dins de cada hero
 *   (Slush amb pesos mixtos, Web Summit amb un sol pes) i no es podia comparar.
 * - FIRMA (eix nou) — de moment `taulell` (split-flap) vs `cap`, només amb
 *   `editorial`. Serveix per contestar la pregunta de "gastar l'audàcia en UN
 *   sol lloc": es veu la mateixa estructura amb i sense el mecanisme.
 * - `hybrid` (estructura) + DEGRADAT — la direcció triada al final de la
 *   mateixa sessió: estructura de Slush + targetes de Web Summit + el duotò
 *   morat→cian que memenginy.cat ja fa servir avui. Les altres tres
 *   estructures es queden aquí per contrastar-la amb l'equip.
 */
export function LabControls() {
  // Els defaults SÓN la direcció triada per Albert l'01/09/2026 (híbrid Slush +
  // targetes Web Summit, foto amb el duotò de memenginy.cat, sans d'un pes):
  // qui obre `/lab` veu primer la decisió, i els altres eixos queden per
  // contrastar-la amb l'equip, no per tornar a obrir el debat.
  const [layout, setLayout] = useState<Layout>('hybrid');
  const [background, setBackground] = useState<Background>('photo');
  const [typography, setTypography] = useState<Typography>('sans');
  const [duotone, setDuotone] = useState<'duotò' | 'cap'>('duotò');
  const [signature, setSignature] = useState<'taulell' | 'cap'>('taulell');
  const heroBackground = background;

  return (
    <>
      {/* `overflowX: auto` a la barra, no a la pàgina: a 390px els controls no
          hi caben i, sense això, qui feia scroll horitzontal era el DOCUMENT
          sencer — el hero es veia desplaçat i semblava un bug del hero quan
          era d'aquesta barra (que a més ni existeix en producció). Detectat
          mesurant `scrollWidth > innerWidth` al mòbil. */}
      <Box bg="gray.1" py="sm" style={{ position: 'sticky', top: 0, zIndex: 100, overflowX: 'auto' }}>
        {/* `nowrap`: si els controls s'apilen, a 390px la barra ocupa 250px i
            et menja el hero que estàs intentant jutjar (mesurat: el hero
            arrencava a y=316 en comptes de y=56). En una sola fila que
            s'arrossega, la barra fa ~50px i el que es veu sota és el que veurà
            l'usuari real. */}
        <Group justify="center" gap="lg" wrap="nowrap" style={{ minWidth: 'min-content', paddingInline: 12 }}>
          <Group gap="xs">
            <Text fz="sm" fw={700}>
              Estructura:
            </Text>
            <SegmentedControl
              value={layout}
              onChange={(v) => setLayout(v as Layout)}
              data={[
                { label: 'Híbrid (TRIAT)', value: 'hybrid' },
                { label: 'Web Summit (targetes)', value: 'websummit' },
                { label: 'Slush (fons complet)', value: 'slush' },
                { label: 'Editorial (t3chfest)', value: 'editorial' },
              ]}
            />
          </Group>
          <Group gap="xs">
            <Text fz="sm" fw={700}>
              Fons:
            </Text>
            <SegmentedControl
              value={background}
              onChange={(v) => setBackground(v as Background)}
              data={[
                { label: 'Pla (sense mèdia)', value: 'flat' },
                { label: 'Foto', value: 'photo' },
                { label: 'Vídeo (teaser 2026)', value: 'video' },
                { label: '3D (capes de fotos)', value: '3d' },
              ]}
            />
          </Group>
          <Group gap="xs">
            <Text fz="sm" fw={700}>
              Tipografia:
            </Text>
            <SegmentedControl
              value={typography}
              onChange={(v) => setTypography(v as Typography)}
              data={[
                { label: 'Sans (un pes)', value: 'sans' },
                { label: 'Mono (tècnica)', value: 'mono' },
                { label: 'Pesos mixtos', value: 'mixed' },
              ]}
            />
          </Group>
          {/* El duotò només aplica on hi ha mèdia a tenyir. */}
          {layout === 'hybrid' && background !== 'flat' && (
            <Group gap="xs">
              <Text fz="sm" fw={700}>
                Degradat:
              </Text>
              <SegmentedControl
                value={duotone}
                onChange={(v) => setDuotone(v as typeof duotone)}
                data={[
                  { label: 'Duotò memenginy.cat', value: 'duotò' },
                  { label: 'Només scrim', value: 'cap' },
                ]}
              />
            </Group>
          )}
          {/* La firma només és un eix real dins de l'estructura editorial. */}
          {layout === 'editorial' && (
            <Group gap="xs">
              <Text fz="sm" fw={700}>
                Firma:
              </Text>
              <SegmentedControl
                value={signature}
                onChange={(v) => setSignature(v as typeof signature)}
                data={[
                  { label: 'Taulell', value: 'taulell' },
                  { label: 'Cap', value: 'cap' },
                ]}
              />
            </Group>
          )}
        </Group>
      </Box>

      {layout === 'hybrid' ? (
        <HeroHybrid background={heroBackground} typography={typography} duotone={duotone === 'duotò'} />
      ) : layout === 'websummit' ? (
        <HeroWebSummit background={heroBackground} typography={typography} />
      ) : layout === 'slush' ? (
        <HeroSlush background={heroBackground} typography={typography} />
      ) : (
        <HeroEditorial background={heroBackground} typography={typography} signature={signature === 'taulell'} />
      )}
      <HomeBody showStats={layout === 'websummit'} />
    </>
  );
}
