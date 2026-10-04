'use client';

import { Text } from '@mantine/core';
import { Navbar, Section, SiteFooter, PrivacyNotice } from '@escola-enginyeria-uab/ui';

/**
 * Pàgina de referència — copiar aquesta app com a punt de partida ja inclou
 * `/privacitat`. NOMÉS cal actualitzar `purpose` (mai deixar el placeholder).
 */
export default function PrivacitatPage() {
  return (
    <>
      <Navbar
        logo={<Text fw={800}>Escola d&apos;Enginyeria</Text>}
        links={[{ label: 'Torna a l’inici', href: '/' }]}
      />

      <main>
        <Section size="sm">
          <PrivacyNotice
            // TODO: substitueix per la finalitat real d'aquesta landing en copiar-la.
            purpose="TODO — descriu aquí la finalitat concreta d’aquest formulari."
            contactEmail="info.eenginyeria@uab.cat"
          />
        </Section>
      </main>

      <SiteFooter
        brandName="Escola d'Enginyeria UAB"
        contactEmail="info.eenginyeria@uab.cat"
        links={[{ label: 'Torna a l’inici', href: '/' }]}
      />
    </>
  );
}
