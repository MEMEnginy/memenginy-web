import type { SiteConfig } from '@escola-enginyeria-uab/seo';

/**
 * Landing de la MEMEnginy (domini propi `memenginy.cat`, migrat des de WordPress).
 * Lloc MULTI-PÀGINA — IA derivada dels mockups Excalidraw "MEMENGINY WEB"
 * (veure `uab/enginyeria/memenginy/web/PLA-CONTINGUT-I-COMPONENTS.md`, workspace).
 * Fets: uab/enginyeria/memenginy/arxiu-historic/CRONOLOGIA-MEMENGINY.md.
 */
export const siteConfig: SiteConfig = {
  name: 'MEMEnginy · Fira de Tecnologia i Enginyeria UAB',
  shortName: 'MEMEnginy',
  url: process.env.NEXT_PUBLIC_SITE_URL ?? 'https://memenginy.cat',
  locale: 'ca-ES',
  description:
    'La fira de tecnologia i enginyeria de referència de la UAB. Des de 2014, pont entre estudiants i empreses: entrevistes 1 a 1, conferències i tallers a l’Escola d’Enginyeria.',

  summary:
    'MEMEnginy és la fira anual de tecnologia i enginyeria de l’Escola d’Enginyeria de la Universitat Autònoma de Barcelona (UAB), organitzada pel Consell d’Estudiants des de 2014. Hi participen desenes d’empreses del sector tecnològic i d’enginyeria que ofereixen entrevistes 1 a 1, conferències, tallers i activitats de networking als estudiants de l’Escola. La 12a edició es va celebrar el 26 de març de 2026 amb 80 empreses i més de 1.500 participants; la propera, la 13a, tindrà lloc el 18 de març de 2027.',

  image: '/opengraph-image',
  privacyUrl:
    'https://www.uab.cat/web/la-uab/itinerarios/proteccion-de-datos-1345672265351.html',

  organization: {
    name: 'Escola d’Enginyeria UAB',
    url: 'https://www.uab.cat/ca/enginyeria',
  },

  keyPages: [
    { title: 'Inici', path: '/' },
    { title: 'Sobre la MEMEnginy', path: '/about' },
    { title: 'Estudiants', path: '/estudiants' },
    { title: 'Empreses', path: '/empreses' },
    { title: 'Edicions', path: '/edicions' },
    { title: 'Premsa', path: '/premsa' },
    { title: 'Preguntes freqüents', path: '/faqs' },
  ],

  event: {
    name: 'MEMEnginy 2027 (13a edició)',
    startDate: '2027-03-18',
    endDate: '2027-03-18',
    location: 'Escola d’Enginyeria UAB, Campus de Bellaterra',
    address: {
      addressLocality: 'Cerdanyola del Vallès',
      postalCode: '08193',
      addressRegion: 'Barcelona',
      addressCountry: 'ES',
    },
  },
};
