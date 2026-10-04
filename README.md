# memenginy-web

Web pública del congrés **MEMEnginy** (Escola d'Enginyeria UAB, org GitHub `MEMEnginy`) — 7 rutes:
home, about, estudiants, empreses, edicions, premsa, faqs.

Repo standalone (no viu al monorepo `enginyeria-web`) perquè es desplega des de la infra pròpia de
MEMEnginy, separada de la resta d'apps de l'Escola (`memenginy-hub-*`). Consumeix la base
compartida (ADN visual UAB + components) com a **dependència npm publicada**, no via
`workspace:*`:

```json
"@escola-enginyeria-uab/theme": "^0.1.0",
"@escola-enginyeria-uab/ui": "^0.1.0",
"@escola-enginyeria-uab/config": "^0.1.0",
"@escola-enginyeria-uab/seo": "^0.1.0"
```

Publicades des de `escola-enginyeria-uab/enginyeria-web` a **GitHub Packages**
(`npm.pkg.github.com`). `.npmrc` d'aquest repo ja apunta al registre correcte; cal un
`NODE_AUTH_TOKEN` (PAT amb `read:packages` + `repo`, ja que `enginyeria-web` és privat) per
instal·lar en local o en CI d'aquest repo.

## Stack
- Next.js 16 (App Router) + React 19 + Mantine 8 — mateix patró que `uab-the-hack`/
  `escola-enginyeria` a `enginyeria-web`
- `brand.ts`/`theme.ts` fan `mergeThemeOverrides(uabBaseTheme, memenginyBrand)`
- `next.config.mjs` usa `createNextConfig()` de `@escola-enginyeria-uab/config/next`

## Desenvolupament
```bash
pnpm install   # requereix NODE_AUTH_TOKEN al .npmrc
pnpm dev
pnpm build
```

