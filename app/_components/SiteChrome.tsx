import { Text } from '@mantine/core';
import { Navbar, SiteFooter, BackToTop } from '@escola-enginyeria-uab/ui';

const NAV_LINKS = [
  { label: 'Sobre la MEMEnginy', href: '/about' },
  { label: 'Estudiants', href: '/estudiants' },
  { label: 'Empreses', href: '/empreses' },
  { label: 'Edicions', href: '/edicions' },
  { label: 'FAQ', href: '/faqs' },
];

/** Navbar + Footer compartits per totes les pàgines (muntats des del `layout.tsx`). */
export function SiteChrome({ children }: { children: React.ReactNode }) {
  return (
    <>
      <Navbar
        logo={<Text fw={800}>MEMEnginy</Text>}
        links={NAV_LINKS}
        cta={{ label: 'Vull ser patrocinador', href: '/empreses#patrocini' }}
      />
      <main>{children}</main>
      <SiteFooter
        brandName="MEMEnginy"
        contactEmail="soporte@memenginy.cat"
        links={[
          { label: 'Empreses', href: '/empreses' },
          { label: 'FAQ', href: '/faqs' },
          { label: 'Premsa', href: '/premsa' },
        ]}
      />
      <BackToTop />
    </>
  );
}
