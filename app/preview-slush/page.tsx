import { JsonLd } from '@escola-enginyeria-uab/ui';
import { organizationJsonLd, eventJsonLd } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../../site.config';
import { HeroSlush } from '../_components/HeroSlush';
import { HomeBody } from '../_components/HomeBody';

/**
 * PREVIEW — variant "estil Slush" (fons complet fosc, xifres integrades al
 * hero), en comparació en viu amb `/` (variant Web Summit) abans de triar
 * direcció amb l'equip — Albert, 01/09/2026. NO enllaçada al nav — accedir-hi
 * directament per URL mentre es compara. Esborrar quan es decideixi.
 */
export const metadata = { title: 'Preview — estil Slush', robots: { index: false, follow: false } };

export default function PreviewSlushPage() {
  const jsonLdGraph = [organizationJsonLd(siteConfig), eventJsonLd(siteConfig)].filter(Boolean) as object[];

  return (
    <>
      <JsonLd data={jsonLdGraph} />
      <HeroSlush />
      <HomeBody showStats={false} />
    </>
  );
}
