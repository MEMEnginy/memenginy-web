'use server';

import type { PriorityListFormData } from '@escola-enginyeria-uab/ui';

/**
 * Server Action PLACEHOLDER de captura de lead per al template (golden path).
 *
 * És el punt on una landing real persisteix el lead. Aquí NO envia res (un
 * template no té destinatari ni credencials); fa el mínim correcte:
 *  1. Descarta bots via honeypot (èxit silenciós, sense revelar la trampa).
 *  2. Valida la forma bàsica server-side (mai confiar en el client).
 *  3. TODO-persist: on va l'enviament real (Resend/CRM).
 *
 * ⚠️ NO copiïs `apps/do-enginyeria/lib/leads.ts` aquí: seria duplicació per-app
 * (AGENTS.md: "mai copiada per app"). El camí net és extreure el handler
 * compartit a un package `@escola-enginyeria-uab/leads` i consumir-lo des d'aquí i des de
 * do-enginyeria. Mentrestant, la referència completa (Zod + honeypot + Resend +
 * mode degradat/prod) viu a `apps/do-enginyeria/lib/leads.ts`.
 *
 * Es passa com a prop `onSubmit` des de `page.tsx` (Server Component): passar la
 * REFERÈNCIA d'una Server Action NO força `'use client'` a la pàgina.
 */
export async function submitLead(data: PriorityListFormData): Promise<void> {
  // 1) Honeypot: si ve ple, és un bot → fem veure que ha anat bé i no persistim.
  if (data.honeypot?.trim()) return;

  // 2) Validació de forma mínima server-side. En producció, valida amb un esquema
  //    (Zod) al handler compartit — vegeu `apps/do-enginyeria/lib/leads.ts`.
  const ok =
    data.companyName?.trim() &&
    data.firstName?.trim() &&
    data.lastName?.trim() &&
    data.email?.includes('@') &&
    data.privacyAccepted === true;
  if (!ok) throw new Error('Dades del formulari no vàlides.');

  // 3) TODO-persist: aquí envies el lead de debò (Resend/CRM) via el handler
  //    compartit. NO facis `console.log(data)` en prod (fuita de PII). Un
  //    template no envia res → simplement retorna (el form mostra el successMessage).
}
