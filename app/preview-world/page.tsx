import { WorldClient } from './WorldClient';

export const metadata = { title: 'Preview — món 3D', robots: { index: false, follow: false } };

/**
 * PREVIEW — món 3D estilitzat de la MEMEnginy, quart intent de la Capa 3D
 * (01/09/2026). Albert: "quiero explorar el 3D de verdad simulando la
 * escuela... crear aunque sea un mundo ficticio". NO enllaçada al nav —
 * esborrar quan es decideixi.
 */
export default function PreviewWorldPage() {
  return <WorldClient />;
}
