'use client';

import dynamic from 'next/dynamic';

// three.js toca APIs de navegador en importar-se — sempre dinàmic amb
// ssr:false. Next.js exigeix que això visqui en un Client Component
// (`page.tsx` es queda Server per poder exportar `metadata`).
const WorldScrolly = dynamic(() => import('../_components/WorldScrolly').then((m) => m.WorldScrolly), { ssr: false });

export function WorldClient() {
  return <WorldScrolly />;
}
