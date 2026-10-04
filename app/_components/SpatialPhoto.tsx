'use client';

import { Suspense, useRef } from 'react';
import { Canvas, useFrame, useLoader } from '@react-three/fiber';
import * as THREE from 'three';

/**
 * "Capes de profunditat" real (Capa B del pla 3D, 01/09/2026 — 2n intent).
 *
 * ⚠️ 1r intent: una sola foto deformada per un mapa de profunditat
 * (Depth Anything V2 + shader amb edge-discard). Albert: "nada descarta
 * esto, vamos con otro approach" — el problema de fons no era el shader,
 * és que deformar píxels d'UNA foto SEMPRE deixa artefactes a les vores
 * (estirament de goma o buits negres irregulars), perquè el mapa de
 * profunditat és una aproximació d'IA, no geometria real.
 *
 * Aquest 2n intent evita deformar res: 3 fotos REALS, cadascuna sencera i
 * sense distorsionar, col·locades com a plans plans a profunditats (Z)
 * diferents dins d'una escena three.js. El paral·laix surt del moviment
 * REAL de la càmera entre les capes (com mirar per una finestra amb
 * diverses capes al darrere) — cap deformació de píxels, cap vora
 * artificial. És menys "espectacular" que una reconstrucció completa, però
 * no té cap dels artefactes que van fer semblar fals el 1r intent.
 *
 * Import sempre dinàmic (`next/dynamic`, `ssr:false`).
 */

interface Layer {
  src: string;
  z: number; // negatiu = més lluny
  scale: number; // capes llunyanes es dibuixen més grans perquè, en perspectiva, ocupin el mateix marc
  parallax: number; // factor de moviment respecte al punter — les capes properes es mouen més
}

const LAYERS: Layer[] = [
  { src: '/img/fira-2026/about-tent-stage.jpg', z: -1.4, scale: 1.85, parallax: 0.12 },
  { src: '/img/fira-2026/hero-tent-networking.jpg', z: -0.4, scale: 1.35, parallax: 0.28 },
  { src: '/img/fira-2026/estudiants-1to1-interview.jpg', z: 0.5, scale: 0.55, parallax: 0.55 },
];

function PhotoLayer({ src, z, scale, parallax, pointerRef }: Layer & { pointerRef: React.RefObject<{ x: number; y: number }> }) {
  const meshRef = useRef<THREE.Mesh>(null);
  const texture = useLoader(THREE.TextureLoader, src);

  useFrame(() => {
    const mesh = meshRef.current;
    if (!mesh) return;
    const p = pointerRef.current;
    const targetX = p.x * parallax;
    const targetY = p.y * parallax * 0.6;
    mesh.position.x += (targetX - mesh.position.x) * 0.08;
    mesh.position.y += (targetY - mesh.position.y) * 0.08;
  });

  return (
    <mesh ref={meshRef} position={[0, 0, z]}>
      <planeGeometry args={[4 * scale, 2.67 * scale]} />
      <meshBasicMaterial map={texture} toneMapped={false} />
    </mesh>
  );
}

function Scene() {
  const pointerRef = useRef({ x: 0, y: 0 });

  useFrame((state) => {
    pointerRef.current.x = state.pointer.x;
    pointerRef.current.y = state.pointer.y;
  });

  return (
    <>
      {LAYERS.map((layer) => (
        <PhotoLayer key={layer.src} {...layer} pointerRef={pointerRef} />
      ))}
    </>
  );
}

// R3F v9 tipa `onPointerMissed` amb un MouseEvent del DOM, NO amb un
// ThreeEvent (no hi ha intersecció: precisament s'ha clicat fora de tota
// malla). Tipar-ho com a ThreeEvent compila en dev però trenca el `next
// build` de producció, que sí passa el typecheck.
function handlePointerMissed(_e: MouseEvent) {
  // no-op: evita warning de R3F si es clica fora de la malla.
}

export function SpatialPhoto() {
  return (
    <Canvas
      camera={{ position: [0, 0, 2.2], fov: 55 }}
      onPointerMissed={handlePointerMissed}
      style={{ width: '100%', height: '100%', background: '#000' }}
    >
      <Suspense fallback={null}>
        <Scene />
      </Suspense>
    </Canvas>
  );
}
