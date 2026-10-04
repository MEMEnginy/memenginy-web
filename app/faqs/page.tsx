import { Hero, Section, FaqSection } from '@escola-enginyeria-uab/ui';

/**
 * FAQS — contingut real extret del WordPress viu via API REST (27/08/2026):
 * uab/enginyeria/memenginy/web/extraccio-memenginy-cat-2026/text/soporte.md (workspace).
 */

export const metadata = { title: 'Preguntes freqüents' };

const general = [
  {
    question: 'Quan i on se celebra la MEMEnginy?',
    answer: 'La 13a edició tindrà lloc el 18 de març de 2027, de 10.00 a 18.00 h, a l’Escola d’Enginyeria de la Universitat Autònoma de Barcelona.',
  },
  {
    question: 'Com puc arribar a l’Escola d’Enginyeria?',
    answer: 'El campus de la UAB està connectat amb Barcelona i el Vallès per diversos mitjans de transport — consulta la secció “Transports i com arribar” del web oficial de la UAB.',
  },
  {
    question: 'Quines empreses hi seran presents?',
    answer: 'Pots veure totes les empreses col·laboradores i participants a la secció Empreses.',
  },
  {
    question: 'Quines activitats es fan durant la MEMEnginy?',
    answer: 'Xerrades i conferències d’empreses del sector, entrevistes de feina i oportunitats de networking amb professionals.',
  },
];

const estudiants = [
  {
    question: 'Com puc obtenir entrada per a l’event?',
    answer: 'Cal registrar-se a través del formulari d’inscripció de la pàgina Estudiants.',
  },
  {
    question: 'A partir de quin curs puc participar?',
    answer: 'Tothom hi pot assistir i conèixer les empreses. Algunes activitats, com les Entrevistes 1 a 1, estan més pensades per a estudiants de 3r, 4t curs o graduats, i requereixen inscripció prèvia.',
  },
  {
    question: 'Hi ha oportunitats de pràctiques o feina?',
    answer: 'Sí, moltes empreses participants ofereixen pràctiques o llocs de treball a temps parcial o complet.',
  },
  {
    question: 'Hi ha codi de vestimenta per a les entrevistes?',
    answer: 'No hi ha cap restricció. Com que és una primera presa de contacte de feina, es recomana venir vestit de manera “business casual”.',
  },
  {
    question: 'Com puc ajudar a organitzar la MEMEnginy?',
    answer: 'L’organitza el Consell d’Estudiants de l’Escola d’Enginyeria (CEEE). Contacta’ns per xarxes o a la sala del Consell, al costat dels UAB Open Labs.',
  },
];

const empreses = [
  {
    question: 'Com puc patrocinar l’event?',
    answer: 'Visita la secció Empreses del web o escriu a premsa.enginyeria@uab.cat.',
  },
  {
    question: 'Teniu recomanacions d’hotels per als assistents?',
    answer: 'No tenim conveni amb hotels, però al mateix campus de la UAB hi ha l’Hotel EXE Campus, a prop de l’Escola d’Enginyeria.',
  },
];

export default function FaqsPage() {
  return (
    <>
      <Hero eyebrow="FAQ" title="Preguntes freqüents" subtitle="Generals, per a estudiants i per a empreses." />

      <Section id="generals" title="Generals" size="sm">
        <FaqSection items={general} />
      </Section>

      <Section id="estudiants" title="Estudiants" size="sm">
        <FaqSection items={estudiants} />
      </Section>

      <Section id="empreses" title="Empreses" size="sm">
        <FaqSection items={empreses} />
      </Section>

      <Section title="Cap altre dubte?" size="sm">
        Escriu a <strong>soporte@memenginy.cat</strong> o per WhatsApp — et responem des de
        l’equip organitzador.
      </Section>
    </>
  );
}
