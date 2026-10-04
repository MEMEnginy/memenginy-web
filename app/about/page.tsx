import Image from 'next/image';
import { Box, Text, Title } from '@mantine/core';
import { Hero, Section, DocDownloadCard } from '@escola-enginyeria-uab/ui';
import { DarkStats } from '../_components/DarkStats';

/**
 * ABOUT MEMEnginy — mockup Excalidraw. Fets d'origen i xifres verificats a
 * uab/enginyeria/memenginy/arxiu-historic/CRONOLOGIA-MEMENGINY.md i
 * raw/video-documental-10anys.md (testimonis F-01 a F-17), workspace.
 */

const stats = [
  { value: '2014', label: 'any de naixement' },
  { value: '12', label: 'edicions celebrades' },
  { value: '80', label: 'empreses (2026)' },
  { value: '5.000+', label: 'estudiants acumulats (estimació organitzativa)' },
];

export const metadata = { title: 'Sobre la MEMEnginy' };

export default function AboutPage() {
  return (
    <>
      <Hero
        eyebrow="Des de 2014"
        title="Sobre la MEMEnginy"
        subtitle="Va començar amb quatre taules al hall de l’Escola d’Enginyeria. Avui és la fira de tecnologia i enginyeria de referència de la UAB."
        aside={
          <Box style={{ position: 'relative', aspectRatio: '4 / 3', borderRadius: 12, overflow: 'hidden' }}>
            <Image
              src="/img/fira-2026/about-tent-stage.jpg"
              alt="Vista general de la carpa d'entrevistes 1 a 1 de la MEMEnginy 2026, amb l'escenari i el backdrop de la fira"
              fill
              sizes="(max-width: 768px) 100vw, 50vw"
              style={{ objectFit: 'cover' }}
            />
          </Box>
        }
      />

      <Section id="xifres" title="12 anys en xifres">
        <DarkStats items={stats} />
      </Section>

      <Section title="L’origen">
        <Text maw={720}>
          La idea la va portar un estudiant a la direcció de l’Escola: fer una festa universitària
          aplicada, orientada al món professional, autofinançada — <em>“per i per a estudiants”</em>.
          La primera edició (2014) va començar amb quatre taules al hall. Curiosament, aquella
          primera edició <strong>no es deia encara “MEMEnginy”</strong>: el canvi de nom va ser
          entre el primer i el segon any (font: documental “Els 10 anys de la MEMEnginy”).
        </Text>
        <Text maw={720} mt="md">
          Des de llavors, l’organitza cada any el <strong>Consell d’Estudiants de l’Escola
          d’Enginyeria (CEEE)</strong>, amb el suport de la Direcció. L’any 2020 la pandèmia va
          tallar la sèrie presencial — aquell curs es va fer la NEXConf, un format TV Show
          diferent — i el 2021 la fira va tornar en format online (Hopin) abans de recuperar el
          presencial el 2022.
        </Text>
      </Section>

      <Section title="Format" size="sm">
        <Text component="ul" style={{ paddingLeft: 20, lineHeight: 1.9 }}>
          <li>Conferències i xerrades de referents del sector</li>
          <li>Fira d’estands amb entrevistes 1 a 1</li>
          <li>Tallers i activitats de networking</li>
          <li>Festa de tarda de cloenda</li>
        </Text>
      </Section>

      <Box style={{ background: 'var(--mantine-color-ink-6)', borderRadius: 12 }} p={{ base: 'lg', md: 'xl' }} mx="md">
        <Title order={2} c="white" fz={{ base: 22, md: 28 }} mb="md">
          Sponsorship brochure
        </Title>
        <Text c="gray.4" mb="lg" maw={620}>
          TODO — dossier de patrocini descarregable (mockup: bloc negre amb llista de línies,
          pendent del PDF real).
        </Text>
        <DocDownloadCard
          href="#"
          eyebrow="Document"
          title="Dossier de patrocini MEMEnginy 2027"
          description="Nivells de col·laboració, dades de l’edició 2026 i contacte."
          ctaLabel="Descarrega"
        />
      </Box>
    </>
  );
}
