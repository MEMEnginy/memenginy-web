import { renderOgImage } from '@escola-enginyeria-uab/seo/og';
import { siteConfig } from '../site.config';

// Targeta de compartició (og:image + twitter:image), derivada del site.config.
// En copiar el template, pots passar opcions segons la marca de la nova landing:
//   renderOgImage(siteConfig, { logo, eyebrow, bg, fg, brand, brandBright })
// Veure do-enginyeria (logo + eyebrow) i uab-the-hack (tema fosc) com a exemples.
export const alt = siteConfig.name;
export const size = { width: 1200, height: 630 };
export const contentType = 'image/png';

export default function Image() {
  return renderOgImage(siteConfig);
}
