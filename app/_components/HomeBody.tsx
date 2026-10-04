import Image from 'next/image';
import { Box, SimpleGrid } from '@mantine/core';
import { Section, LogoGrid, Testimonials, HorizontalTimeline } from '@escola-enginyeria-uab/ui';
import type { CalendariItem } from '@escola-enginyeria-uab/ui';
import { DarkStats } from './DarkStats';
import { SparkCta } from './SparkCta';
import { TiltCard } from './TiltCard';

/**
 * Cos compartit de la home (tot excepte el hero) — extret 01/09/2026 perquè
 * `/` i `/preview-slush` (dues variants de hero en comparació en viu amb
 * Albert) no duplicquin aquest bloc. Veure `app/page.tsx` i
 * `app/preview-slush/page.tsx`.
 */

const logos = [
  'Deloitte', 'HP', 'Roche', 'Boehringer Ingelheim', 'Caixa Enginyers',
  'SEAT & CUPRA', 'Applus+', 'PwC', 'Grifols', 'Semidynamics', 'ALBA',
].map((name) => ({ name, src: '/placeholder-logo.svg' }));

const testimonials = [
  {
    quote:
      'Si no fóssim a la MEMEnginy, la gent seguiria pensant que fem cremes cosmètiques o bombons. Ens permet donar-nos a conèixer com a hub tecnològic.',
    name: 'Representant d’empresa',
    role: 'Participant recurrent',
  },
  {
    quote: 'La MEME eren quatre taules al hall. Va començar com comencen moltes de les grans idees.',
    name: 'Membre fundador',
    role: 'Consell d’Estudiants d’Enginyeria',
  },
];

const calendari: CalendariItem[] = [
  { quan: '2014', activitat: 'Naixement de la fira', estat: 'confirmat' },
  { quan: '2018', activitat: '5a edició — Speaker Corner', estat: 'confirmat' },
  { quan: '2020', activitat: 'NEXConf substitueix la MEMEnginy', estat: 'confirmat' },
  { quan: '2021', activitat: '7a edició — format online', estat: 'confirmat' },
  { quan: '2024', activitat: '10è aniversari', estat: 'confirmat' },
  { quan: '2026', activitat: '12a edició — 80 empreses, 1.500+ participants', estat: 'confirmat' },
  { quan: '18/03/2027', activitat: '13a edició', estat: 'proposat' },
];

const gallery = [
  { src: '/img/fira-2026/gallery-party-lights.jpg', alt: 'Festa de clausura de la MEMEnginy 2026, ambient de llums de colors' },
  { src: '/img/fira-2026/estudiants-classe-taller.jpg', alt: 'Taller a classe amb estudiants seguint una demostració a la MEMEnginy 2026' },
  { src: '/img/fira-2026/about-keynote-auditori.jpg', alt: 'Conferència a l’auditori ple durant la MEMEnginy 2026' },
];

const statsDefault = [
  { value: '80', label: 'empreses participants (2026)' },
  { value: '1.500+', label: 'participants (2026)' },
  { value: '1.000+', label: 'entrevistes 1 a 1 (2026)' },
];

/** `showStats=false` quan el hero ja porta les xifres a dins (variant Slush). */
export function HomeBody({ showStats = true }: { showStats?: boolean }) {
  return (
    <>
      {showStats && (
        <Section id="stats" title="La MEMEnginy en xifres">
          <DarkStats items={statsDefault} />
        </Section>
      )}

      <Section id="empreses-preview" title="Empreses que hi han confiat" subtitle="TODO — logos reals pendents de copiar a public/">
        <LogoGrid items={logos} />
      </Section>

      <Section id="estudiants-cta" size="md">
        <SparkCta
          eyebrow="Estudiants"
          title="Show us what you’ve got"
          text="Entrevistes 1 a 1, conferències i tallers amb les empreses del sector tecnològic i d’enginyeria. Reserva la teva plaça."
          buttonLabel="Vull participar-hi"
          href="/estudiants"
        />
      </Section>

      <Section title="El que en diuen">
        <Testimonials items={testimonials} />
      </Section>

      <Section id="energia" title="Un dia sencer d’energia">
        <SimpleGrid cols={{ base: 1, sm: 3 }} spacing="md">
          {gallery.map((g) => (
            <TiltCard key={g.src}>
              <Box className="meme-gallery-item" style={{ position: 'relative', aspectRatio: '3 / 4', borderRadius: 12 }}>
                <Image src={g.src} alt={g.alt} fill sizes="(max-width: 768px) 100vw, 33vw" style={{ objectFit: 'cover' }} />
              </Box>
            </TiltCard>
          ))}
        </SimpleGrid>
      </Section>

      <Section id="calendari">
        <HorizontalTimeline
          items={calendari}
          title="12 anys de MEMEnginy"
          subtitle="Fites verificades amb font primària — detall complet a l’arxiu històric"
        />
      </Section>
    </>
  );
}
