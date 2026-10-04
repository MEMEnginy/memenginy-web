import Image from 'next/image';
import { Box } from '@mantine/core';
import { Hero, Section, PressList } from '@escola-enginyeria-uab/ui';
import type { PressItem } from '@escola-enginyeria-uab/ui';

/**
 * PRESS ZONE — mockup Excalidraw. Cobertura real de la 12a edició (dossier
 * oficial, monitoratge Acceso360, 27/03/2026) — citada a INVENTARI-MATERIAL-MEMENGINY.md.
 */

export const metadata = { title: 'Premsa' };

const press: PressItem[] = [
  { title: 'La MEMEnginy reuneix 80 empreses i 1.500 participants', source: 'UAB Sala de Premsa', date: '26/03/2026', url: '#' },
  { title: 'El "matx" que molts joves fan més enllà de Tinder', source: 'Diari de Sabadell', date: '26/03/2026', url: '#' },
  { title: 'Cobertura de la 12a edició de la MEMEnginy', source: 'La Vanguardia', date: '26/03/2026', url: '#' },
  { title: 'Peça televisiva sobre la MEMEnginy 2026', source: 'TVE-2', date: '26/03/2026', url: '#' },
];

export default function PremsaPage() {
  return (
    <>
      <Hero
        eyebrow="Press Zone"
        title="Sala de premsa"
        subtitle="Contacte de comunicació, dossier de premsa i cobertura de les últimes edicions."
        aside={
          <Box style={{ position: 'relative', aspectRatio: '4 / 3', borderRadius: 12, overflow: 'hidden' }}>
            <Image
              src="/img/fira-2026/premsa-grup-oficial.jpg"
              alt="Foto de grup oficial de la MEMEnginy 2026 amb representants de l'Escola d'Enginyeria i entitats col·laboradores"
              fill
              sizes="(max-width: 768px) 100vw, 50vw"
              style={{ objectFit: 'cover' }}
            />
          </Box>
        }
      />

      <Section title="Se n’ha parlat">
        <PressList items={press} />
      </Section>

      <Section title="Contacte de premsa" size="sm">
        Escriu a <strong>premsa.enginyeria@uab.cat</strong> per a material gràfic, entrevistes o
        acreditació.
      </Section>
    </>
  );
}
