import { buildAgentDoc } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../../site.config';

// /llms.txt — descripció màquina-first per a agents que CONSUMEIXEN el site
// (patró Shopify, no-comerç), derivada del `site.config`. `/agents.md` n'és el mirall.
export const dynamic = 'force-static';

export function GET() {
  return new Response(buildAgentDoc(siteConfig), {
    headers: { 'content-type': 'text/plain; charset=utf-8' },
  });
}
