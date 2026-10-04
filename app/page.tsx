import { JsonLd } from '@escola-enginyeria-uab/ui';
import { organizationJsonLd, eventJsonLd } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../site.config';
import { HeroWebSummit } from './_components/HeroWebSummit';
import { HomeBody } from './_components/HomeBody';

/**
 * HOME — variant "estil Web Summit" (targetes partides sobre degradat de
 * marca), en comparació en viu amb `/preview-slush` (fons complet fosc +
 * xifres al hero) abans de triar direcció amb l'equip — Albert, 01/09/2026.
 *
 * Colors: morat/cian de l'ADR-008 (`brand.ts`), verificats contra el
 * watermark real de les 901 fotos de la 12a edició — NO els d'una proposta
 * de rebranding de 2024 ("TEC") que mai es va adoptar.
 *
 * Fets verificats a uab/enginyeria/memenginy/arxiu-historic/
 * CRONOLOGIA-MEMENGINY.md (workspace).
 */
export default function HomePage() {
  const jsonLdGraph = [organizationJsonLd(siteConfig), eventJsonLd(siteConfig)].filter(Boolean) as object[];

  return (
    <>
      <JsonLd data={jsonLdGraph} />
      <HeroWebSummit />
      <HomeBody />
    </>
  );
}
