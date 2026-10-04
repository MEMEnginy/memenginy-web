import type { MetadataRoute } from 'next';
import { buildSitemap } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../site.config';

// Sitemap derivat del `site.config` (arrel + `keyPages`). Res a tocar en copiar
// el template: en surt de les pàgines clau que declaris al site.config.
export default function sitemap(): MetadataRoute.Sitemap {
  return buildSitemap(siteConfig);
}
