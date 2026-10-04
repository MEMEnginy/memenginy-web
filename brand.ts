import { createTheme, type MantineColorsTuple } from '@mantine/core';

/**
 * Marca MEMEnginy — override sobre `uabBaseTheme`, mateix patró que
 * `apps/uab-the-hack/brand.ts` (rols de color amb nom, no un sol `primaryColor`).
 *
 * ⚠️ 01/09/2026 (Albert): revertit d'una pista falsa. Vam trobar
 * `REBRANDING.gdoc__1FjmFliflB.pdf` (2024, pàg. 4 "PROPUESTA INICIAL") amb un
 * bloc de colors negre/blau marí/vermell/verd/groc — però aquell document
 * proposava canviar el NOM de l'esdeveniment a "TEC", i el propi doc conté un
 * comentari (nota [a], p.2) rebutjant explícitament el nom: *"las siglas TEC
 * son muy comunes, ¿podríamos encontrar otro nombre más original/único?"*.
 * L'esdeveniment va seguir dient-se MEMEnginy — el rebrand "TEC" (i els seus
 * colors) **mai es va adoptar**.
 *
 * Font real dels colors oficials: el watermark del logo MEME apareix a
 * les 901 fotos de la 12a edició (2026, àlbum Flickr #MEMEnginy26) SEMPRE amb
 * el mateix degradat magenta→cian — evidència fotogràfica directa i massiva,
 * no una proposta arxivada. Coincideix amb `ADR-008-memenginy-brand-colors.md`
 * (morat/lila/blau/aigua, decidit 2025-11-02 per al Hub). Es torna a aquesta
 * paleta.
 */

// Cian/blau — acent (xifres, links) — Aigua marina/Blau "dodger" de l'ADR-008.
const cyan: MantineColorsTuple = [
  '#e5fdff',
  '#b8f7ff',
  '#80eeff',
  '#4de3ff',
  '#26dfff',
  '#00ddff', // [5]: brand bright — ADR-008 "Aigua marina"
  '#4499ff', // ADR-008 "Blau dodger"
  '#2c74e6',
  '#1d4f99',
  '#0f2a52',
];

// Spark — morat/magenta d'alt contrast, exclusiu dels CTA ("SHOW US WHAT
// YOU'VE GOT"). Morat/Lila de l'ADR-008 (color primari real de marca).
const spark: MantineColorsTuple = [
  '#ffe5ff',
  '#ffb8ff',
  '#ff85ff',
  '#f052ff',
  '#e426ff',
  '#dd00ff', // [5]: brand — ADR-008 "Morat" (primari)
  '#bb22ff', // ADR-008 "Lila elèctric"
  '#9944ff', // ADR-008 "Lila pissarra clar"
  '#7a2ecc',
  '#4a1a80',
];

// Ink — negre de marca. ADR-008 usa #222222 (no negre pur) com a fons.
const ink: MantineColorsTuple = [
  '#f2f2f2',
  '#d9d9d9',
  '#b3b3b3',
  '#808080',
  '#666666', // ADR-008 "Negre Letra"
  '#3d3d3d',
  '#222222', // [6]: brand — ADR-008 "Negre Fons"
  '#181818',
  '#0d0d0d',
  '#000000',
];

export const memenginyBrand = createTheme({
  primaryColor: 'cyan',
  primaryShade: { light: 5, dark: 5 },
  colors: { cyan, spark, ink },
});
