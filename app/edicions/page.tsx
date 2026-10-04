import { Text } from '@mantine/core';
import { Hero, Section, HorizontalTimeline } from '@escola-enginyeria-uab/ui';
import type { CalendariItem } from '@escola-enginyeria-uab/ui';

/**
 * EDICIONS — mirall directe de la cronologia verificada. Font de cada dada:
 * uab/enginyeria/memenginy/arxiu-historic/CRONOLOGIA-MEMENGINY.md (workspace).
 * ⚠️ Cap ordinal amb font per a 2019 — veure §"La sèrie d'ordinals" del document
 * font abans de publicar-hi cap "Xa edició" que no hi consti.
 */

export const metadata = { title: 'Edicions' };

const edicions: CalendariItem[] = [
  { quan: '2014', activitat: '1a edició — naixement de la fira, ~400 persones (ISC 2014-15)', estat: 'confirmat' },
  { quan: '2015', activitat: '2a edició — ~700 persones', estat: 'confirmat' },
  { quan: '2016', activitat: '3a edició — 28/04/2016, programa amb 3 tracks temàtics', estat: 'confirmat' },
  { quan: '2017', activitat: 'Edició celebrada (abril), ordinal derivat', estat: 'proposat' },
  { quan: '2018', activitat: '5a edició — 26/04/2018, Speaker Corner', estat: 'confirmat' },
  { quan: '2019', activitat: 'Edició celebrada (25/04), ordinal desconegut', estat: 'per-decidir' },
  { quan: '2020', activitat: 'NEXConf substitueix la MEMEnginy (format online)', estat: 'confirmat' },
  { quan: '2021', activitat: '7a edició — 29/04, format online (Hopin), 488 registrats', estat: 'confirmat' },
  { quan: '2022', activitat: '8a edició — 21/04, tornada al presencial, 44 empreses', estat: 'confirmat' },
  { quan: '2023', activitat: '9a edició — 27/04', estat: 'confirmat' },
  { quan: '2024', activitat: '10a edició — 25/04, 10è aniversari, 70 estands', estat: 'confirmat' },
  { quan: '2025', activitat: '11a edició — 24/04, 80 empreses, 1.046 assistents únics', estat: 'confirmat' },
  { quan: '2026', activitat: '12a edició — 26/03, 80 empreses, 1.094 assistents únics', estat: 'confirmat' },
  { quan: '2027', activitat: '13a edició — 18/03', estat: 'proposat' },
];

export default function EdicionsPage() {
  return (
    <>
      <Hero
        eyebrow="Des de 2014"
        title="Totes les edicions"
        subtitle="Dotze edicions celebrades. Cada data i xifra d’aquesta pàgina porta font verificada a l’arxiu històric."
      />

      <Section id="timeline">
        <HorizontalTimeline
          items={edicions}
          title="Cronologia MEMEnginy"
          subtitle="2019 queda sense ordinal confirmat — és l’única incògnita oberta de la sèrie"
        />
      </Section>

      <Section title="Nota de mètode" size="sm">
        <Text c="dimmed" maw={720}>
          Aquesta pàgina reflecteix únicament dades amb font primària (documents oficials, EXIF de
          fotografia, arxiu web). Les xifres públiques de premsa i les del backend intern no
          sempre coincideixen — quan divergeixen, es fa servir la font més verificable. Detall
          complet i contradiccions obertes: arxiu històric del projecte (intern).
        </Text>
      </Section>
    </>
  );
}
