import type { MetadataRoute } from 'next';
import { buildRobots } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../site.config';

/**
 * robots.txt derivat del `site.config` (allow crawlers web + de citació IA,
 * + sitemap). Si la teva landing té una pàgina post-submit que NO vols indexar
 * (ex: /gracies), afegeix-la a `disallow`, prefixant el basePath si n'hi ha:
 *   const bp = process.env.NEXT_PUBLIC_BASE_PATH ?? '';
 *   return buildRobots(siteConfig, { disallow: [`${bp}/gracies`] });
 */
export default function robots(): MetadataRoute.Robots {
  return buildRobots(siteConfig);
}
