import '@mantine/core/styles.css';
import '@escola-enginyeria-uab/ui/ui.css';
import './globals.css';

import { ColorSchemeScript, mantineHtmlProps } from '@mantine/core';
import { Mona_Sans, Hubot_Sans, JetBrains_Mono } from 'next/font/google';
import { createSiteMetadata } from '@escola-enginyeria-uab/seo';
import { Providers } from './providers';
import { SiteChrome } from './_components/SiteChrome';
import { siteConfig } from '../site.config';

// Fonts base UAB (CSS vars que el theme consumeix: var(--font-mona)/var(--font-hubot)).
const mona = Mona_Sans({ subsets: ['latin'], variable: '--font-mona', display: 'swap' });
const hubot = Hubot_Sans({ subsets: ['latin'], variable: '--font-hubot', display: 'swap' });

// Monoespaiada — NO és font de marca UAB: la fa servir només l'eix TIPOGRAFIA
// de `/lab` (titular `mono`) i el taulell split-flap. Si la direcció `editorial`
// no es tria, aquesta font i el seu `--font-mono` es poden treure senceres.
const mono = JetBrains_Mono({ subsets: ['latin'], variable: '--font-mono', display: 'swap' });

export const metadata = createSiteMetadata(siteConfig);

export default function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <html lang="ca" {...mantineHtmlProps} className={`${mona.variable} ${hubot.variable} ${mono.variable}`}>
      <head>
        <ColorSchemeScript />
      </head>
      <body>
        <Providers>
          <SiteChrome>{children}</SiteChrome>
        </Providers>
      </body>
    </html>
  );
}
