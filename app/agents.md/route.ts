import { buildAgentDoc } from '@escola-enginyeria-uab/seo';
import { siteConfig } from '../../site.config';

// Mirall de `/llms.txt` (mateix contingut). Alguns agents busquen `/agents.md`,
// d'altres `/llms.txt` → servim tots dos amb la mateixa font (patró Shopify).
export const dynamic = 'force-static';

export function GET() {
  return new Response(buildAgentDoc(siteConfig), {
    headers: { 'content-type': 'text/markdown; charset=utf-8' },
  });
}
