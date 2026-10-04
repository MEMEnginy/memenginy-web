# Imatge de staging/test per a Cloud Run. Repo standalone (no monorepo): el
# context és l'arrel del propi repo, sense els passos multi-paquet que calen
# a `enginyeria-web` (uab-the-hack). Desplegament final: cdmon, coherent amb
# `memenginy-hub-infra` (veure CLAUDE.md § Key Commands). Aquesta imatge és
# NOMÉS per a `europe-west1`/`memenginy-442315` com a entorn de prova.

# ---- 1. Dependències -----------------------------------------------------
FROM node:22-alpine AS deps
WORKDIR /app
RUN corepack enable
# @escola-enginyeria-uab/{ui,theme,config,seo} es publiquen a GitHub Packages
# (org escola-enginyeria-uab), cross-org respecte aquest repo (MEMEnginy) —
# calen credencials pròpies, no el GITHUB_TOKEN per defecte d'un Actions run.
ARG NODE_AUTH_TOKEN
ENV NODE_AUTH_TOKEN=${NODE_AUTH_TOKEN}
COPY package.json pnpm-lock.yaml* pnpm-workspace.yaml* .npmrc ./
RUN pnpm install --frozen-lockfile

# ---- 2. Build --------------------------------------------------------------
FROM node:22-alpine AS builder
WORKDIR /app
RUN corepack enable
COPY --from=deps /app/node_modules ./node_modules
COPY . .
ENV NEXT_TELEMETRY_DISABLED=1
# Next 16 + Turbopack (bundler per defecte) NO genera `.next/standalone` de
# forma fiable — bug conegut a l'upstream (vercel/next.js#88844, discussion
# #95130). Workaround oficial: forçar Webpack només per a aquest build
# (el `pnpm dev` de l'app segueix amb Turbopack, més ràpid en local).
RUN pnpm exec next build --webpack

# ---- 3. Runtime --------------------------------------------------------------
FROM node:22-alpine AS runner
WORKDIR /app
ENV NODE_ENV=production
ENV NEXT_TELEMETRY_DISABLED=1
RUN addgroup -g 1001 -S nodejs && adduser -S nextjs -u 1001

COPY --from=builder --chown=nextjs:nodejs /app/.next/standalone ./
COPY --from=builder --chown=nextjs:nodejs /app/.next/static ./.next/static
COPY --from=builder --chown=nextjs:nodejs /app/public ./public

USER nextjs
ENV PORT=8080
EXPOSE 8080
ENV HOSTNAME=0.0.0.0
CMD ["node", "server.js"]
