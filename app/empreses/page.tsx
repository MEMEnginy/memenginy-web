import Image from 'next/image';
import { Box, SimpleGrid, Text, Title } from '@mantine/core';
import { Hero, Section, LogoGrid, PriorityListForm } from '@escola-enginyeria-uab/ui';
import { submitLead } from '../actions';

/**
 * EMPRESES — mockup Excalidraw ("THIS IS WHY" + nivells de patrocini).
 * Patrocinadors reals: extraccio-memenginy-cat-2026/text/edicions__v2026__empreses.md
 * i el mapa d’stands 2026 (Mapa Detallat.pdf, citat a INVENTARI-MATERIAL-MEMENGINY.md).
 */

export const metadata = { title: 'Empreses' };

const logos2026 = [
  'Deloitte', 'HP', 'Roche', 'Boehringer Ingelheim', 'Caixa Enginyers',
  'SEAT & CUPRA', 'Applus+', 'PwC', 'Grifols', 'Semidynamics', 'ALBA',
].map((name) => ({ name, src: '/placeholder-logo.svg' }));

const sectorOptions = ['Tecnologia / Software', 'Indústria', 'Consultoria', 'Finances', 'Salut', 'Energia', 'Altres'];

export default function EmpresesPage() {
  return (
    <>
      <Hero
        eyebrow="Per a empreses"
        title="This is why companies come to MEMEnginy"
        subtitle="80 empreses, 1.500+ participants, més de 1.000 entrevistes ràpides a l’edició de 2026. El punt de contacte directe amb el talent d’Enginyeria de la UAB."
      />

      <Box style={{ background: 'var(--mantine-color-ink-6)', borderRadius: 12 }} p={{ base: 'lg', md: 'xl' }} mx="md">
        <Title order={2} c="white" fz={{ base: 22, md: 28 }} mb="md">
          This is why
        </Title>
        <Text c="gray.4" maw={620} mb="sm">
          Accés directe a estudiants dels últims cursos d’Informàtica, Telecomunicacions, Química
          i Electrònica, en un format d’entrevistes 1 a 1 que converteix una fira en contactes
          reals — no només logos a un cartell.
        </Text>
        <Text c="gray.4" maw={620}>
          TODO — segona columna del mockup (mètriques de retorn per a l’empresa, pendent del copy
          exacte del tauler).
        </Text>
      </Box>

      {/* Fotos reals de la 12a edició (2026, àlbum Flickr #MEMEnginy26) — curades 01/09/2026. */}
      <SimpleGrid cols={{ base: 1, sm: 2 }} spacing="md" px="md">
        <Box style={{ position: 'relative', aspectRatio: '4 / 3', borderRadius: 12, overflow: 'hidden' }}>
          <Image
            src="/img/fira-2026/empreses-sipearl-stand.jpg"
            alt="Estand de SiPearl a la MEMEnginy 2026, dos representants amb el visitor rebent estudiants"
            fill
            sizes="(max-width: 768px) 100vw, 50vw"
            style={{ objectFit: 'cover' }}
          />
        </Box>
        <Box style={{ position: 'relative', aspectRatio: '4 / 3', borderRadius: 12, overflow: 'hidden' }}>
          <Image
            src="/img/fira-2026/empreses-jetbrains-cdmon-stand.jpg"
            alt="Estudiants conversant a l'estand de JetBrains a la MEMEnginy 2026"
            fill
            sizes="(max-width: 768px) 100vw, 50vw"
            style={{ objectFit: 'cover' }}
          />
        </Box>
      </SimpleGrid>

      <Section id="empreses" title="Empreses que hi han confiat (2026)" subtitle="TODO — logos reals pendents de copiar a public/">
        <LogoGrid items={logos2026} />
      </Section>

      <Section title="Nivells de patrocini" subtitle="TODO — dades exactes 2027 pendents; referència: nivells de l’edició 2021">
        <Text maw={720}>
          Patrocini ORO, PLATA i BRONCE (referència: edició 2021 — EY i Capgemini ORO · Everis,
          Babel, Sogeti i Deloitte PLATA · HP, Idneo, Indra i Management Solutions BRONCE). Escriu
          a <strong>premsa.enginyeria@uab.cat</strong> per als packs de la 13a edició.
        </Text>
      </Section>

      <div id="patrocini">
        <PriorityListForm
          variant="card"
          eyebrow="Empreses"
          title="Vull ser patrocinador"
          sectorOptions={sectorOptions}
          onSubmit={submitLead}
          submitLabel="Vull més informació"
          socialProof="Resposta per part de l’equip de comunicació de l’Escola."
          successMessage={
            <>
              <Title order={4} c="green.9">
                Rebut.
              </Title>
              <Text mt={4} fz="sm">
                Us contactarem amb els detalls de patrocini de la 13a edició.
              </Text>
            </>
          }
        />
      </div>
    </>
  );
}
