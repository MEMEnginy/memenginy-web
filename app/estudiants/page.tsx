import Image from 'next/image';
import { Box, Text, Title } from '@mantine/core';
import { Hero, Section, PriorityListForm } from '@escola-enginyeria-uab/ui';
import { SparkCta } from '../_components/SparkCta';
import { submitLead } from '../actions';

/**
 * ESTUDIANTS — mockup Excalidraw (2× CTA groc "Show us what you've got").
 * FAQ real extreta del WordPress viu: extraccio-memenginy-cat-2026/text/soporte.md
 * (workspace), secció "ESTUDIANTES".
 */

export const metadata = { title: 'Estudiants' };

const cursOptions = ['1r curs', '2n curs', '3r curs', '4t curs', 'Graduat/da'];

export default function EstudiantsPage() {
  return (
    <>
      <Hero
        eyebrow="Per a estudiants"
        title="Show us what you’ve got"
        subtitle="Entrevistes 1 a 1, conferències i tallers amb empreses del sector. Una jornada per conèixer oportunitats reals de pràctiques i feina."
        aside={
          <Box style={{ position: 'relative', aspectRatio: '4 / 3', borderRadius: 12, overflow: 'hidden' }}>
            <Image
              src="/img/fira-2026/estudiants-1to1-interview.jpg"
              alt="Estudiant en una entrevista 1 a 1 amb representants d'una empresa a la MEMEnginy 2026"
              fill
              sizes="(max-width: 768px) 100vw, 50vw"
              style={{ objectFit: 'cover' }}
            />
          </Box>
        }
      />

      <Section title="Com funciona">
        <Text maw={720}>
          Tothom hi pot assistir i conèixer les empreses. Les <strong>Entrevistes 1 a 1</strong> —
          el format d’speed-networking que va néixer el 2019 — estan pensades sobretot per a
          estudiants de 3r, 4t curs o graduats, i requereixen inscripció prèvia. No hi ha cap codi
          de vestimenta, però és una entrevista de feina: es recomana “business casual”.
        </Text>
      </Section>

      <Section size="md">
        <SparkCta
          eyebrow="Entrevistes 1 a 1"
          title="Show us what you’ve got"
          text="Reserva la teva plaça i parla directament amb les empreses que busquen talent d’Enginyeria."
          buttonLabel="Inscriu-te"
          href="#inscripcio"
        />
      </Section>

      <Section title="Preguntes freqüents d’estudiants" size="sm">
        <Text fw={700}>Hi ha oportunitats de pràctiques o feina?</Text>
        <Text c="dimmed" mb="md">
          Sí. Moltes de les empreses participants ofereixen pràctiques o llocs de treball a temps
          parcial o complet per a estudiants i graduats interessats.
        </Text>
        <Text fw={700}>A partir de quin curs puc participar?</Text>
        <Text c="dimmed" mb="md">
          Tothom hi pot assistir. Algunes activitats (com les Entrevistes 1 a 1) estan més
          pensades per a 3r/4t curs o graduats i requereixen inscripció prèvia.
        </Text>
        <Text fw={700}>Com puc ajudar a organitzar-la?</Text>
        <Text c="dimmed">
          La MEMEnginy l’organitza el Consell d’Estudiants de l’Escola d’Enginyeria (CEEE). Si
          vols participar-hi, contacta’ns per xarxes o a la sala del Consell, al costat dels UAB
          Open Labs.
        </Text>
      </Section>

      <div id="inscripcio">
        <PriorityListForm
          eyebrow="Estudiants"
          title="Reserva la teva plaça a la 13a edició"
          subtitle="18 de març de 2027 — Escola d’Enginyeria UAB."
          showCompany={false}
          showPosition={false}
          sectorOptions={cursOptions}
          sectorLabel="Curs"
          emailPlaceholder="nom@exemple.com"
          onSubmit={submitLead}
          submitLabel="Vull apuntar-m’hi"
          socialProof="T’escriurem amb els detalls d’inscripció abans de l’edició."
          successMessage={
            <>
              <Title order={4} c="green.9">
                Fet.
              </Title>
              <Text mt={4}>Et contactarem amb els detalls de la 13a edició.</Text>
            </>
          }
        />
      </div>
    </>
  );
}
