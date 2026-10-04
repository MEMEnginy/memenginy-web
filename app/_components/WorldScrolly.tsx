'use client';

import { Suspense, useEffect, useMemo, useRef, useState, type RefObject } from 'react';
import { Canvas, useFrame, useThree } from '@react-three/fiber';
import { ContactShadows, ScrollControls, useAnimations, useGLTF, useScroll } from '@react-three/drei';
import { Bloom, DepthOfField, EffectComposer, Vignette } from '@react-three/postprocessing';
import * as THREE from 'three';

/**
 * Món 3D estilitzat de la MEMEnginy — 3r intent de la Capa 3D (01/09/2026).
 * Albert: "quiero explorar el 3D de verdad simulando la escuela... crear
 * aunque sea un mundo ficticio basado en la escuela en three.js".
 *
 * NO és una reconstrucció fotorealista (exigiria fotogrametria real, veure
 * el pla — descartat). És una escena geomètrica pròpia (primitives: boxes,
 * cilindres, cons — cap textura fotogràfica) amb els colors de marca reals
 * (morat/cian de l'ADR-008), inspirada en la disposició real (carpa +
 * edifici + taules d'entrevistes) descrita a `/preview-scrolly`. La càmera
 * avança per un recorregut fix mentre es fa scroll (`ScrollControls` de
 * drei — l'eina estàndard per a exactament això, `useScroll` dona el
 * progrés 0→1).
 *
 * 6 punts de control — narrativa demanada per Albert 01/09/2026 ("empezar
 * desde fuera, entrar dentro, ir a una charla, hablar con un stand y acabar
 * en entrevistas y luego la fiesta"):
 * fora → dins la carpa → xerrada → stand → entrevistes 1 a 1 → festa.
 */

interface Checkpoint {
  camPos: [number, number, number];
  camLook: [number, number, number];
  eyebrow: string;
  title: string;
  /**
   * Distància focal expressada com a FOV. Llenguatge de lents, no un número
   * arbitrari: gran angular (60-70°) per als plans generals que situen, més
   * tancat (32-40°) per als plans íntims, que comprimeix i separa el subjecte
   * del fons. Abans era 55° fix a tot el recorregut, que és el que fa que
   * tot sembli el mateix pla.
   */
  fov: number;
  /**
   * Tall sec en lloc de moviment continu. El cinema TALLA entre espais; una
   * càmera que viatja en línia recta de la carpa a dins de l'edifici
   * travessaria el backdrop i la façana. Aquí el tall és alhora la decisió
   * narrativa correcta i la solució tècnica al clipping.
   */
  cut?: boolean;
}

const CHECKPOINTS: Checkpoint[] = [
  { camPos: [0, 15, 20], camLook: [0, 1, -3], fov: 62, eyebrow: '08:00 · Arribes', title: 'Aquest és el campus, un dia qualsevol de març.' },
  { camPos: [0, 2.6, 10], camLook: [0, 1.6, 2], fov: 58, eyebrow: 'Entres a la carpa', title: 'Travesses la porta i ja hi ets.' },
  { camPos: [-2.4, 1.9, 1.5], camLook: [0.4, 1.8, -6.5], fov: 44, eyebrow: 'Entres a una xerrada', title: 'Algú t’explica el que fa de veritat.' },
  // Els stands són DINS de l'edifici (a les fotos: maó vist, mampares
  // blanques, roll-ups). S'hi arriba amb un TALL, no travessant la paret.
  { camPos: [5.5, 1.7, -15.2], camLook: [-3.5, 1.5, -18], fov: 40, cut: true, eyebrow: 'Entres a l’edifici', title: 'Aquí dins hi ha les empreses.' },
  { camPos: [-4.2, 1.75, 1.2], camLook: [-4, 1.3, -2.6], fov: 34, cut: true, eyebrow: 'Entrevistes 1 a 1', title: 'Deu minuts. Sense currículum de per mig.' },
  { camPos: [0, 2.2, 9.5], camLook: [0, 1.3, 3.4], fov: 48, eyebrow: 'I acabes ballant', title: 'Perquè un dia sencer també és això.' },
];

function lerpV3(a: [number, number, number], b: [number, number, number], t: number): [number, number, number] {
  return [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];
}

/** Ease in-out cúbic — el moviment de càmera lineal es notava mecànic entre checkpoints. */
function easeInOutCubic(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2;
}

/** Una persona de l'escena, sigui quina sigui la representació (càpsula o model). */
interface PersonSpec {
  pos: [number, number, number];
  color: string;
  heightScale: number;
  rotationY: number;
  animation: string;
  variant: number;
}

function person(
  pos: [number, number, number],
  color: string,
  opts: Partial<Omit<PersonSpec, 'pos' | 'color'>> = {},
): PersonSpec {
  return {
    pos,
    color,
    heightScale: opts.heightScale ?? 1,
    rotationY: opts.rotationY ?? 0,
    animation: opts.animation ?? 'idle',
    variant: opts.variant ?? 0,
  };
}

/**
 * Multitud INSTANCIADA: dues `InstancedMesh` (cossos + caps) per a TOTES les
 * persones de l'escena, i UN sol `useFrame` que n'escriu les matrius.
 *
 * Per què (mesurat 01/09/2026, RTX 4070, build de producció): la versió
 * anterior creava un `<group>` amb 2 `<mesh>` per persona, i cada `<mesh>` en
 * JSX crea la SEVA geometria i el SEU material → ~40 geometries i ~40
 * materials pujats a GPU, ~80 objectes dibuixats a cada passada (principal +
 * ombres + ContactShadows) = **420 draw calls per frame** per a una escena de
 * 68k triangles. Els triangles no eren el problema; la quantitat de crides,
 * sí. Instanciant, els cossos i els caps passen a ser 2 crides per passada.
 *
 * A la RTX 4070 això NO es notava (anàvem clavats al sostre de vsync); es
 * nota en GPU integrada i mòbil, que és on són els estudiants.
 *
 * `frustumCulled={false}`: les matrius es reescriuen cada frame i three no
 * recalcula sol l'esfera englobant → sense això la multitud pot desaparèixer
 * segons cap on miri la càmera.
 */
function InstancedCrowd({ people }: { people: PersonSpec[] }) {
  const bodyRef = useRef<THREE.InstancedMesh>(null);
  const headRef = useRef<THREE.InstancedMesh>(null);

  // Geometria amb l'offset ja cuit dins: així una sola matriu per persona
  // val per al cos i per al cap (i l'escala d'alçada els afecta a tots dos).
  const bodyGeo = useMemo(() => new THREE.CapsuleGeometry(0.17, 0.68, 4, 8).translate(0, 0.52, 0), []);
  const headGeo = useMemo(() => new THREE.SphereGeometry(0.15, 12, 12).translate(0, 1.12, 0), []);
  const bodyMat = useMemo(() => new THREE.MeshStandardMaterial({ roughness: 0.6 }), []);
  const headMat = useMemo(() => new THREE.MeshStandardMaterial({ color: '#f2d9c4', roughness: 0.7 }), []);

  // Fase pròpia per persona: sense això la multitud es balanceja alhora,
  // com un cor sincronitzat.
  const phases = useMemo(
    () => people.map((p) => (p.pos[0] * 12.9898 + p.pos[2] * 78.233) % (Math.PI * 2)),
    [people],
  );

  const dummy = useMemo(() => new THREE.Object3D(), []);

  // El color va per instància (atribut `instanceColor`), no per material.
  useEffect(() => {
    const body = bodyRef.current;
    if (!body) return;
    const c = new THREE.Color();
    people.forEach((p, i) => body.setColorAt(i, c.set(p.color)));
    if (body.instanceColor) body.instanceColor.needsUpdate = true;
  }, [people]);

  useEffect(() => () => {
    bodyGeo.dispose();
    headGeo.dispose();
    bodyMat.dispose();
    headMat.dispose();
  }, [bodyGeo, headGeo, bodyMat, headMat]);

  useFrame((state) => {
    const body = bodyRef.current;
    const head = headRef.current;
    if (!body || !head) return;
    const t = state.clock.elapsedTime;
    for (let i = 0; i < people.length; i += 1) {
      const p = people[i];
      const phase = phases[i];
      // Balanceig molt lleu: dona "vida" sense ser una animació forçada
      // (Albert: "tampoco quiero forzar animaciones").
      dummy.position.set(p.pos[0], p.pos[1] + Math.sin(t * 1.6 + phase) * 0.012, p.pos[2]);
      dummy.rotation.set(0, p.rotationY, Math.sin(t * 1.1 + phase) * 0.022);
      dummy.scale.set(1, p.heightScale, 1);
      dummy.updateMatrix();
      body.setMatrixAt(i, dummy.matrix);
      head.setMatrixAt(i, dummy.matrix);
    }
    body.instanceMatrix.needsUpdate = true;
    head.instanceMatrix.needsUpdate = true;
  });

  return (
    <>
      <instancedMesh
        ref={bodyRef}
        args={[bodyGeo, bodyMat, people.length]}
        castShadow
        frustumCulled={false}
      />
      <instancedMesh
        ref={headRef}
        args={[headGeo, headMat, people.length]}
        castShadow
        frustumCulled={false}
      />
    </>
  );
}

/*
 * ── Persones amb model GLTF (Kenney "Blocky Characters" 2.0, CC0) ──────────
 * Descarregat de kenney.nl, llicència CC0 (ús comercial permès, atribució
 * no obligatòria però cortesia). 4 variants a `public/models/`, ~111 KB
 * cadascuna. Porten 27 animacions i `skins: 0` → són animades PER NODES
 * (parts rígides), no skinned meshes: clonar-les i animar-les surt barat.
 */
const CHARACTER_URLS = [
  '/models/character-a.glb',
  '/models/character-d.glb',
  '/models/character-h.glb',
  '/models/character-l.glb',
] as const;

CHARACTER_URLS.forEach((u) => useGLTF.preload(u));

function ModelPerson({
  url,
  position,
  rotationY = 0,
  animation = 'idle',
  heightScale = 1,
}: {
  url: string;
  position: [number, number, number];
  rotationY?: number;
  animation?: string;
  heightScale?: number;
}) {
  const { scene, animations } = useGLTF(url);
  // Clonar: `useGLTF` cacheja UNA instància per URL; sense clonar, totes les
  // persones que comparteixin model serien el MATEIX objecte (només se'n
  // veuria una, a l'última posició assignada).
  const cloned = useMemo(() => scene.clone(true), [scene]);
  const group = useRef<THREE.Group>(null);
  const { actions } = useAnimations(animations, group);

  useEffect(() => {
    const action = actions[animation];
    if (!action) return;
    // Desfasar l'inici perquè no ballin tots sincronitzats com autòmats.
    action.reset().fadeIn(0.3).play();
    action.time = (position[0] * 7.3 + position[2] * 3.1) % 2;
    return () => {
      action.fadeOut(0.2);
    };
  }, [actions, animation, position]);

  useEffect(() => {
    cloned.traverse((o) => {
      if ((o as THREE.Mesh).isMesh) {
        o.castShadow = true;
        o.receiveShadow = true;
      }
    });
  }, [cloned]);

  return (
    <group ref={group} position={position} rotation={[0, rotationY, 0]} scale={heightScale}>
      <primitive object={cloned} />
    </group>
  );
}

/**
 * Escala per igualar l'alçada del model Kenney a la de les càpsules (1,27 u),
 * que és la que manté la proporció correcta amb les taules (0,78 u).
 * 0,47 = 1,27 / 2,7, on 2,7 és l'alçada REAL assemblada del model — mesurada
 * recorrent la jerarquia de nodes del GLB, no el bbox cru dels accessors
 * (aquest dona 9,0 perquè són extents LOCALS de cada part abans d'aplicar-hi
 * la transformació del node; fiar-se'n donava gegants de 3 vegades la taula).
 */
const MODEL_SCALE = 0.47;

export type PeopleMode = 'primitives' | 'models';

export type QualityTier = 'high' | 'low';

/**
 * Tier de qualitat a partir de FETS verificables del dispositiu (nuclis,
 * memòria, tipus de punter), mai d'endevinar el model del cotxe pel soroll.
 * No és una classificació semàntica: són capacitats que el navegador exposa.
 *
 * Per què cal: mesurat el 01/09/2026 sobre una RTX 4070, l'escena va clavada
 * al sostre de vsync i sembla que no hi hagi res a optimitzar. El que la pot
 * ofegar de veritat és una GPU integrada o un mòbil, i allà els dos costos
 * grossos són la PASSADA D'OMBRES (duplica els objectes dibuixats) i el
 * BLOOM (passades de postprocés a resolució de pantalla). Es baixen els dos
 * junts, no el detall de l'escena: preferim el mateix món amb menys efectes
 * que un món pelat.
 *
 * `devicePixelRatio` alt és, a més, un multiplicador amagat: en una pantalla
 * retina es paguen 4 vegades més píxels que en la d'Albert (DPR 1), i per
 * això no es veu provant només aquí.
 */
function useQualityTier(): QualityTier {
  // Arrenca en 'high' i baixa si cal: en SSR/primer render no hi ha
  // `navigator`, i entrar per 'low' faria un flash de l'escena sense ombres.
  const [tier, setTier] = useState<QualityTier>('high');

  useEffect(() => {
    if (typeof navigator === 'undefined') return;
    const cores = navigator.hardwareConcurrency ?? 8;
    const mem = (navigator as Navigator & { deviceMemory?: number }).deviceMemory ?? 8;
    const coarse = window.matchMedia?.('(pointer: coarse)').matches ?? false;
    const smallViewport = window.innerWidth < 900;
    if (cores <= 4 || mem <= 4 || (coarse && smallViewport)) setTier('low');
  }, []);

  return tier;
}

/**
 * Tota la gent de l'escena, en un sol lloc. Abans cada zona pintava els seus
 * `<Person>` per separat; centralitzar-ho és el que permet instanciar-los
 * (una crida de dibuix per a tots) en lloc de 2 malles per persona.
 *
 * 'primitives' = càpsula abstracta en color de marca (coherent amb l'edifici
 * i la carpa geomètrics). 'models' = GLTF de Kenney: llegeix més com a gent
 * de veritat però porta la seva pròpia paleta. Comparables a `/lab`.
 */
function People({ people, mode }: { people: PersonSpec[]; mode: PeopleMode }) {
  if (mode === 'primitives') {
    return <InstancedCrowd people={people} />;
  }
  return (
    <>
      {people.map((p, i) => (
        <ModelPerson
          key={i}
          url={CHARACTER_URLS[p.variant % CHARACTER_URLS.length]}
          position={p.pos}
          rotationY={p.rotationY}
          animation={p.animation}
          heightScale={p.heightScale * MODEL_SCALE}
        />
      ))}
    </>
  );
}

function RoundTable({ position }: { position: [number, number, number] }) {
  return (
    <group position={position}>
      <mesh position={[0, 0.75, 0]} castShadow receiveShadow>
        <cylinderGeometry args={[0.5, 0.5, 0.06, 20]} />
        <meshStandardMaterial color="#f2f2f2" />
      </mesh>
      <mesh position={[0, 0.37, 0]} castShadow>
        <cylinderGeometry args={[0.04, 0.04, 0.75, 8]} />
        <meshStandardMaterial color="#cccccc" />
      </mesh>
    </group>
  );
}

/**
 * Banner tipus roll-up d'un stand d'empresa: panell vertical de color +
 * peu, sense text (no hi ha marca real a mostrar). `rotationY` orienta el
 * panell cap a la càmera del checkpoint corresponent.
 */
function StandBanner({
  position,
  color,
  rotationY = 0,
}: {
  position: [number, number, number];
  color: string;
  rotationY?: number;
}) {
  return (
    <group position={position} rotation={[0, rotationY, 0]}>
      <mesh position={[0, 1.1, 0]} castShadow>
        <planeGeometry args={[0.9, 2]} />
        {/* toneMapped={false} deixa que l'emissiu superi 1.0 → el Bloom l'agafa. */}
        <meshStandardMaterial
          color={color}
          emissive={color}
          emissiveIntensity={1.1}
          toneMapped={false}
          side={THREE.DoubleSide}
        />
      </mesh>
      <mesh position={[0, 0.05, 0]}>
        <cylinderGeometry args={[0.16, 0.2, 0.1, 16]} />
        <meshStandardMaterial color="#222222" roughness={0.8} />
      </mesh>
    </group>
  );
}

/**
 * Reixa de finestres de la façana. A les fotos reals de l'Escola són una
 * quadrícula MOLT regular de finestres d'alumini bronze amb el vidre FOSC —
 * no rectangles cians encesos, que és el que hi havia abans. De dia són
 * fosques; de nit s'encenen. Ho controla `nightRef` (veure el rig dia→nit).
 */
function Windows({
  z,
  rows = [2.2, 4.2],
  material,
}: {
  z: number;
  rows?: number[];
  material: THREE.Material;
}) {
  const xs = [-6.6, -5.1, -3.6, -2.1, 2.1, 3.6, 5.1, 6.6];
  return (
    <>
      {rows.map((y) =>
        xs.map((x) => (
          <mesh key={`${x}-${y}`} position={[x, y, z]} material={material}>
            <planeGeometry args={[1.1, 1.35]} />
          </mesh>
        )),
      )}
    </>
  );
}

/**
 * Carpa rectangular amb teulada a dues aigües i cerchas metàl·liques vistes.
 *
 * ⚠️ La versió anterior era un CON de 4 cares. A les fotos reals la carpa és
 * un envelat rectangular de lona crema translúcida amb una estructura
 * d'alumini ben visible al sostre (bigues longitudinals i transversals) —
 * és, de fet, l'element que més la identifica. Un con no s'hi assembla gens.
 */
function Marquee({
  w = 17,
  d = 14,
  wallH = 3.2,
  ridge = 1.9,
  cz = -4,
}: {
  w?: number;
  d?: number;
  wallH?: number;
  ridge?: number;
  cz?: number;
}) {
  const slope = Math.hypot(d / 2, ridge);
  const pitch = Math.atan2(ridge, d / 2);
  const beamZ = [-d / 2 + 1.6, -d / 6, d / 6, d / 2 - 1.6];

  return (
    <group position={[0, 0, cz]}>
      {/*
       * Lona lateral: NOMÉS fons i laterals. El front va OBERT, com a les
       * fotos (la gent hi entra caminant). A més d'exacte, resol un problema
       * real: la càmera dels checkpoints de dins travessava la paret frontal
       * i la lona translúcida lavava tota la imatge com una boira rosada.
       * `depthWrite={false}` perquè la transparència no desordeni el que hi
       * ha al darrere.
       */}
      {[
        { p: [0, wallH / 2, -d / 2] as [number, number, number], r: 0, len: w },
        { p: [-w / 2, wallH / 2, 0] as [number, number, number], r: Math.PI / 2, len: d },
        { p: [w / 2, wallH / 2, 0] as [number, number, number], r: Math.PI / 2, len: d },
      ].map((s, i) => (
        <mesh key={i} position={s.p} rotation={[0, s.r, 0]}>
          <planeGeometry args={[s.len, wallH]} />
          <meshStandardMaterial
            color="#e7dfd2"
            transparent
            opacity={0.07}
            depthWrite={false}
            side={THREE.DoubleSide}
          />
        </mesh>
      ))}

      {/* Teulada a dues aigües */}
      {[-1, 1].map((sgn) => (
        <mesh
          key={sgn}
          position={[0, wallH + ridge / 2, (sgn * d) / 4]}
          rotation={[sgn * pitch, 0, 0]}
        >
          <planeGeometry args={[w, slope]} />
          {/*
           * Lleugerament emissiva: a les fotos el sostre de la carpa es veu
           * des de DINS com una superfície encesa (la llum del dia travessa
           * la lona). Sense això quedava un sostre gris que enfosquia mitja
           * pantalla, justo el contrari del que passa de veritat.
           */}
          <meshStandardMaterial
            color="#eef2f7"
            emissive="#eaf4ff"
            emissiveIntensity={0.04}
            transparent
            opacity={0.3}
            depthWrite={false}
            side={THREE.DoubleSide}
          />
        </mesh>
      ))}

      {/* Biga del carener */}
      <mesh position={[0, wallH + ridge, 0]}>
        <boxGeometry args={[w, 0.14, 0.14]} />
        <meshStandardMaterial color="#c8ccd2" metalness={0.6} roughness={0.35} />
      </mesh>

      {/* Cerchas transversals: el detall que fa que es llegeixi com una carpa */}
      {beamZ.map((z) => (
        <group key={z} position={[0, 0, z]}>
          <mesh position={[0, wallH + ridge * 0.5, 0]}>
            <boxGeometry args={[w, 0.1, 0.1]} />
            <meshStandardMaterial color="#c8ccd2" metalness={0.6} roughness={0.35} />
          </mesh>
          {[-w / 2, w / 2].map((x) => (
            <mesh key={x} position={[x, wallH / 2, 0]}>
              <boxGeometry args={[0.12, wallH, 0.12]} />
              <meshStandardMaterial color="#c8ccd2" metalness={0.6} roughness={0.35} />
            </mesh>
          ))}
        </group>
      ))}
    </group>
  );
}

/**
 * Truss de llums sobre la tarima. A les fotos hi ha una estructura quadrada
 * d'alumini amb ~8 focus penjats, just davant del backdrop. És molt visible
 * i és el que fa que la zona es llegeixi com un escenari i no com una paret.
 */
function StageRig({ z }: { z: number }) {
  const lampX = [-3, -2.1, -1.2, -0.3, 0.6, 1.5, 2.4, 3.3];
  return (
    <group position={[0, 0, z]}>
      {/* Tarima negra baixa */}
      <mesh position={[0, 0.3, 0.6]} castShadow receiveShadow>
        <boxGeometry args={[7, 0.6, 2.6]} />
        <meshStandardMaterial color="#15171c" roughness={0.85} />
      </mesh>
      {/* Truss */}
      <mesh position={[0, 4.3, 1.4]}>
        <boxGeometry args={[7.6, 0.22, 0.22]} />
        <meshStandardMaterial color="#b9bec6" metalness={0.7} roughness={0.3} />
      </mesh>
      {lampX.map((x) => (
        <mesh key={x} position={[x, 4.05, 1.4]}>
          <cylinderGeometry args={[0.11, 0.14, 0.34, 8]} />
          <meshStandardMaterial color="#1c1e24" roughness={0.6} />
        </mesh>
      ))}
      {/* Altaveus PA a banda i banda, sobre peu */}
      {[-4.2, 4.2].map((x) => (
        <group key={x} position={[x, 0, 1.2]}>
          <mesh position={[0, 2.15, 0]} castShadow>
            <boxGeometry args={[0.5, 0.85, 0.45]} />
            <meshStandardMaterial color="#17191e" roughness={0.8} />
          </mesh>
          <mesh position={[0, 1.1, 0]}>
            <cylinderGeometry args={[0.05, 0.05, 2.2, 8]} />
            <meshStandardMaterial color="#2a2d33" roughness={0.7} />
          </mesh>
        </group>
      ))}
    </group>
  );
}

/**
 * Vestíbul de stands DINS de l'edifici. A les fotos de la fira les empreses
 * NO són a fora sobre la gespa (que és on les tenia jo): són en un hall
 * interior amb **paret de maó vist**, **mampares modulars blanques** amb marc
 * d'alumini, **roll-ups** verticals davant, terra gris polit i línies
 * fluorescents al sostre. És un espai amb identitat pròpia, molt diferent de
 * la carpa, i és el que dona sentit al "entrar dentro" del recorregut.
 *
 * El front va obert cap a la façana: la càmera hi arriba amb un TALL, no
 * travessant la paret.
 */
function StandsHall({
  z = -17,
  w = 21,
  d = 5,
  h = 2.9,
}: {
  z?: number;
  w?: number;
  d?: number;
  h?: number;
}) {
  const booths = [-6.5, -2.2, 2.1, 6.4];
  return (
    <group position={[0, 0, z]}>
      {/* Terra gris polit */}
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, 0.02, 0]} receiveShadow>
        <planeGeometry args={[w, d]} />
        <meshStandardMaterial color="#54585e" roughness={0.45} metalness={0.1} />
      </mesh>

      {/* Paret de maó del fons + laterals */}
      <mesh position={[0, h / 2, -d / 2]} receiveShadow>
        <planeGeometry args={[w, h]} />
        <meshStandardMaterial color="#9c5a3c" roughness={0.95} />
      </mesh>
      {[-w / 2, w / 2].map((x) => (
        <mesh key={x} position={[x, h / 2, 0]} rotation={[0, Math.PI / 2, 0]}>
          <planeGeometry args={[d, h]} />
          <meshStandardMaterial color="#8e5236" roughness={0.95} side={THREE.DoubleSide} />
        </mesh>
      ))}

      {/*
       * Façana interior amb accés central de vidre. Sense això la càmera de
       * dins veia el camp i el cel per la vora esquerra i es perdia del tot
       * la sensació d'estar a cobert.
       */}
      {[-1, 1].map((sgn) => (
        <mesh key={sgn} position={[(sgn * (w / 2 + 2.1)) / 2, h / 2, d / 2]}>
          <planeGeometry args={[w / 2 - 2.1, h]} />
          <meshStandardMaterial color="#8e5236" roughness={0.95} side={THREE.DoubleSide} />
        </mesh>
      ))}
      <mesh position={[0, h / 2, d / 2]}>
        <planeGeometry args={[4.2, h]} />
        <meshStandardMaterial
          color="#8fb8cf"
          transparent
          opacity={0.34}
          roughness={0.12}
          metalness={0.35}
          side={THREE.DoubleSide}
        />
      </mesh>

      {/* Sostre + línies de fluorescents (a les fotos són tires llargues) */}
      <mesh rotation={[Math.PI / 2, 0, 0]} position={[0, h, 0]}>
        <planeGeometry args={[w, d]} />
        <meshStandardMaterial color="#d9dbde" roughness={0.9} side={THREE.DoubleSide} />
      </mesh>
      {[-1.2, 1.2].map((zz) => (
        <mesh key={zz} position={[0, h - 0.06, zz]}>
          <boxGeometry args={[w * 0.82, 0.06, 0.16]} />
          <meshStandardMaterial color="#ffffff" emissive="#fff6e0" emissiveIntensity={1.1} toneMapped={false} />
        </mesh>
      ))}

      {/* Mampares modulars blanques + roll-up de cada empresa */}
      {booths.map((x, i) => (
        <group key={x} position={[x, 0, -d / 2 + 0.35]}>
          <mesh position={[0, 1.25, 0]} castShadow receiveShadow>
            <boxGeometry args={[3.4, 2.5, 0.1]} />
            <meshStandardMaterial color="#eef0f2" roughness={0.75} />
          </mesh>
          {/* Marc d'alumini */}
          <mesh position={[0, 2.52, 0]}>
            <boxGeometry args={[3.5, 0.07, 0.14]} />
            <meshStandardMaterial color="#b6bbc2" metalness={0.65} roughness={0.3} />
          </mesh>
          {/* Taulell */}
          <mesh position={[0, 0.45, 0.75]} castShadow receiveShadow>
            <boxGeometry args={[2.2, 0.9, 0.55]} />
            <meshStandardMaterial color="#2b2f36" roughness={0.7} />
          </mesh>
          {/* Roll-up vertical, en color de marca alternat */}
          <mesh position={[1.45, 1.05, 0.95]}>
            <planeGeometry args={[0.85, 2.1]} />
            <meshStandardMaterial
              color={i % 2 === 0 ? '#00ddff' : '#9944ff'}
              roughness={0.8}
              side={THREE.DoubleSide}
            />
          </mesh>
        </group>
      ))}
    </group>
  );
}

function Campus({ mode, quality }: { mode: PeopleMode; quality: QualityTier }) {
  const CYAN = '#00ddff';
  const MORAT = '#dd00ff';
  const LILA = '#9944ff';

  /*
   * Zona de festa: davant de la carpa (z positiu, terreny obert), NO al
   * darrere. Al 1r intent era a z=-12, encaixonada entre el backdrop de
   * l'escenari i l'edifici → la càmera del checkpoint mirava contra la
   * FAÇANA i el que es veia eren les finestres de prop, no una festa
   * (i amb el Bloom activat enlluernaven el títol). Aquí, mirant des de
   * fora, la carpa il·luminada queda de fons.
   */
  const partyLights = useMemo(
    () => [
      { pos: [-1.8, 2.4, 3.6] as [number, number, number], color: MORAT },
      { pos: [1.8, 2.6, 3.2] as [number, number, number], color: CYAN },
      { pos: [0, 1.8, 4.6] as [number, number, number], color: LILA },
    ],
    [],
  );

  /*
   * TOTA la gent de l'escena en una sola llista, perquè `<People>` la pugui
   * instanciar d'un cop. Posicions deterministes (cap `Math.random()`: es
   * recalcularia a cada re-render i la multitud saltaria).
   */
  const people = useMemo<PersonSpec[]>(() => {
    const list: PersonSpec[] = [];

    /*
     * Gent del vestíbul de stands (DINS de l'edifici, z ≈ -17): expositor
     * darrere del taulell mirant cap a fora, visitants de cara a ell.
     */
    const boothX = [-6.5, -2.2, 2.1, 6.4];
    boothX.forEach((x, i) => {
      list.push(person([x - 0.9, 0, -17.6], i % 2 === 0 ? CYAN : LILA, { rotationY: 0, variant: i }));
      list.push(person([x + 0.5, 0, -15.9], MORAT, { rotationY: Math.PI, variant: i + 2 }));
    });
    list.push(person([-4.4, 0, -15.4], CYAN, { rotationY: Math.PI * 0.75, variant: 3 }));
    list.push(person([4.6, 0, -15.5], LILA, { rotationY: -Math.PI * 0.7, variant: 1 }));

    // Entrevistes 1 a 1.
    list.push(person([-4.6, 0, -3.2], LILA, { variant: 3 }));
    list.push(person([-3.4, 0, -1.8], CYAN, { rotationY: Math.PI, variant: 1 }));

    // Multitud de la xerrada, mirant cap a l'escenari.
    for (let i = 0; i < 26; i += 1) {
      const angle = (i / 26) * Math.PI * 2;
      const radius = 2.2 + (i % 3) * 1.1;
      list.push(
        person([Math.cos(angle) * radius, 0, Math.sin(angle) * radius - 4], i % 2 === 0 ? CYAN : MORAT, {
          // Variació determinista d'alçada (0,9-1,1): trenca la uniformitat.
          heightScale: 0.9 + ((i * 37) % 20) / 100,
          rotationY: Math.PI,
          variant: i,
        }),
      );
    }

    // Rotllana de la festa.
    const palette = [CYAN, MORAT, LILA];
    for (let i = 0; i < 9; i += 1) {
      const angle = (i / 9) * Math.PI * 2;
      const radius = 1.3 + (i % 2) * 0.85;
      list.push(
        person([Math.cos(angle) * radius, 0, Math.sin(angle) * radius * 0.6 + 3.6], palette[i % 3], {
          heightScale: 0.92 + ((i * 29) % 16) / 100,
          rotationY: Math.PI + (i % 3) * 0.5,
          animation: 'emote-yes',
          variant: i + 1,
        }),
      );
    }

    return list;
  }, []);

  /*
   * ── Arc DIA → NIT ────────────────────────────────────────────────────────
   * Les fotos de la MEMEnginy són d'un dia clar: lona blanca, cel blau,
   * moqueta cian. El món 3D era una nit de neó sencera, i el rètol deia
   * "08:00 · Arribes" sobre una escena fosca. Aquí el recorregut comença de
   * dia i s'enfosqueix cap al final, que és quan hi ha la festa — fidel al
   * que passa de veritat i, de passada, conserva el neó que ja funcionava.
   *
   * Es muta l'objecte de three directament dins de `useFrame`, mai amb state
   * de React: un `setState` per frame reconstruiria l'arbre 60 cops/s.
   */
  const scroll = useScroll();
  const { scene } = useThree();
  const ambientRef = useRef<THREE.AmbientLight>(null);
  const sunRef = useRef<THREE.DirectionalLight>(null);
  const hemiRef = useRef<THREE.HemisphereLight>(null);
  const partyRefs = useRef<Array<THREE.PointLight | null>>([]);

  const DAY_SKY = useMemo(() => new THREE.Color('#a8d4ef'), []);
  const NIGHT_SKY = useMemo(() => new THREE.Color('#0b1730'), []);
  const DAY_SUN = useMemo(() => new THREE.Color('#fff4e2'), []);
  const NIGHT_SUN = useMemo(() => new THREE.Color('#5a6ea8'), []);
  const skyColor = useMemo(() => new THREE.Color(), []);
  const sunColor = useMemo(() => new THREE.Color(), []);

  // Vidre de les finestres: fosc de dia, encès de nit.
  const windowMat = useMemo(
    () =>
      new THREE.MeshStandardMaterial({
        color: '#2b3340',
        emissive: new THREE.Color('#26dfff'),
        emissiveIntensity: 0,
        roughness: 0.25,
        metalness: 0.3,
        toneMapped: false,
      }),
    [],
  );

  /*
   * Textura de façana: FOTO REAL retallada, no generada. `RepeatWrapping`
   * amb repeat (6, 1.7) perquè els dos vans del retall cobreixin els 22 u
   * del bloc mantenint l'escala de planta (2,2 u per planta).
   */
  const facadeMat = useMemo(() => {
    const tex = new THREE.TextureLoader().load('/img/fira-2026/facade-escola.jpg');
    tex.wrapS = THREE.RepeatWrapping;
    tex.wrapT = THREE.RepeatWrapping;
    tex.repeat.set(6, 1.7);
    tex.colorSpace = THREE.SRGBColorSpace;
    tex.anisotropy = 4;
    return new THREE.MeshStandardMaterial({ map: tex, roughness: 0.92 });
  }, []);

  // Backdrop MEME: degradat rosa → blanc → turquesa generat per codi.
  const backdropMat = useMemo(() => {
    const c = document.createElement('canvas');
    c.width = 512;
    c.height = 96;
    const g = c.getContext('2d')!;
    const grad = g.createLinearGradient(0, 0, c.width, 0);
    grad.addColorStop(0, '#f0567f');
    grad.addColorStop(0.28, '#f19bb0');
    grad.addColorStop(0.5, '#f2f2f2');
    grad.addColorStop(0.72, '#7fd4e8');
    grad.addColorStop(1, '#28b9d9');
    g.fillStyle = grad;
    g.fillRect(0, 0, c.width, c.height);
    const tex = new THREE.CanvasTexture(c);
    tex.colorSpace = THREE.SRGBColorSpace;
    return new THREE.MeshStandardMaterial({
      map: tex,
      emissiveMap: tex,
      emissive: new THREE.Color('#ffffff'),
      emissiveIntensity: 0,
      roughness: 0.85,
      toneMapped: false,
    });
  }, []);

  useEffect(
    () => () => {
      windowMat.dispose();
      facadeMat.map?.dispose();
      facadeMat.dispose();
      backdropMat.map?.dispose();
      backdropMat.dispose();
    },
    [windowMat, backdropMat, facadeMat],
  );

  /*
   * Cel i boira IMPERATIUS, no via `<color attach="background">` en JSX.
   * `attach` aplica la propietat a l'OBJECTE PARE, i aquí el pare és el
   * <group> de Campus, no l'escena → es posava un `background` a un group,
   * que no fa res, i el que es veia com a "cel" era el fons fosc del <div>
   * de sota el canvas. Amb el món nocturn colava; amb l'arc dia→nit va
   * quedar en evidència (terra il·luminat de dia sota un cel de nit).
   */
  useEffect(() => {
    scene.background = DAY_SKY.clone();
    scene.fog = new THREE.Fog(DAY_SKY.clone(), 34, 105);
    return () => {
      scene.background = null;
      scene.fog = null;
    };
  }, [scene, DAY_SKY]);

  useFrame(() => {
    // `smoothstep` en lloc d'un tall sec: la nit entra cap al final del
    // recorregut, ja passats els stands i les entrevistes.
    const night = THREE.MathUtils.smoothstep(scroll.offset, 0.52, 0.94);

    skyColor.copy(DAY_SKY).lerp(NIGHT_SKY, night);
    if (scene.background instanceof THREE.Color) scene.background.copy(skyColor);
    if (scene.fog) scene.fog.color.copy(skyColor);

    if (ambientRef.current) ambientRef.current.intensity = 0.34 - 0.12 * night;
    if (hemiRef.current) hemiRef.current.intensity = 0.75 - 0.5 * night;
    if (sunRef.current) {
      sunRef.current.intensity = 1.75 - 1.6 * night;
      sunRef.current.color.copy(sunColor.copy(DAY_SUN).lerp(NIGHT_SUN, night));
    }
    // Les llums de festa i els emissius només s'encenen quan es fa fosc.
    partyRefs.current.forEach((l) => {
      if (l) l.intensity = 10 * night;
    });
    windowMat.emissiveIntensity = 1.5 * night;
    backdropMat.emissiveIntensity = 0.15 + 0.85 * night;
  });

  return (
    <group>

      {/*
       * Terra: gespa/formigó del campus a fora i MOQUETA CIAN sota la carpa.
       * A les fotos la moqueta és el color més dominant de tota l'escena
       * (cian molt saturat), i el que abans era "terra blau" de tot el mapa
       * en realitat només ho és a dins de la carpa.
       */}
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, -0.02, -4]} receiveShadow>
        <planeGeometry args={[60, 60]} />
        <meshStandardMaterial color="#8d9686" roughness={1} />
      </mesh>
      <mesh rotation={[-Math.PI / 2, 0, 0]} position={[0, 0.005, -4]} receiveShadow>
        <planeGeometry args={[17, 14]} />
        <meshStandardMaterial color="#1979c7" roughness={0.95} />
      </mesh>

      {/*
       * Edifici de l'Escola: LADRILLO ROJO amb una quadrícula regular de
       * finestres fosques. Abans era una caixa marró amb finestres cianes
       * enceses — a les fotos el maó és inconfusible i els vidres són bronze
       * fosc, no llum.
       */}
      {/*
       * El volum del maó comença a y=2,9: la planta baixa queda BUIDA i és el
       * vestíbul dels stands, on la càmera entra de veritat. Abans era un bloc
       * massís de terra a dalt i els stands eren a fora sobre la gespa, que és
       * el contrari del que mostren les fotos.
       */}
      <mesh position={[0, 6.6, -17]} castShadow receiveShadow>
        <boxGeometry args={[22, 7.4, 5]} />
        <meshStandardMaterial color="#9c5a3c" roughness={0.95} />
      </mesh>
      {/*
       * Façana amb FOTO REAL de l'Escola. No és una textura inventada ni
       * generada: és un retall de `moment-entrada.jpg` (l'única foto exterior
       * que tenim) amb dos vans de finestres i dues plantes de maó, repetit
       * al llarg del bloc. Substitueix les 24 finestres fetes a mà, que a més
       * eren 24 draw calls.
       */}
      <mesh position={[0, 6.6, -14.47]} material={facadeMat}>
        <planeGeometry args={[22, 7.4]} />
      </mesh>
      <StandsHall />
      {/* Llinda de la planta baixa, sobre l'accés */}
      <mesh position={[0, 2.98, -14.48]}>
        <boxGeometry args={[22, 0.22, 0.16]} />
        <meshStandardMaterial color="#7d4530" roughness={0.9} />
      </mesh>

      <Marquee cz={-4} />
      <StageRig z={-8.2} />

      {/*
       * Backdrop MEME: a les fotos és una lona llarga amb un DEGRADAT
       * rosa → blanc → turquesa i el logotip, no un pla magenta llis.
       * El degradat es genera per codi (CanvasTexture), no cal cap foto.
       */}
      <mesh position={[0, 1.55, -8.6]} material={backdropMat}>
        <planeGeometry args={[15, 3.1]} />
      </mesh>

      {/* Els stands ja no són aquí fora: viuen dins de `<StandsHall>`. */}

      {/* Zona d'entrevistes 1 a 1 (checkpoint 5) — taules aparellades, separades de la multitud */}
      <RoundTable position={[-4.6, 0, -2.5]} />
      <RoundTable position={[-3.4, 0, -2.5]} />

      {/* Tota la gent, en una sola passada instanciada (veure `InstancedCrowd`). */}
      <People people={people} mode={mode} />

      {/* Zona de festa (últim checkpoint) — llums de colors sobre la rotllana.
          La intensitat la posa el rig dia→nit: de dia estan apagades. */}
      {partyLights.map((l, i) => (
        <pointLight
          key={i}
          ref={(r) => {
            partyRefs.current[i] = r;
          }}
          position={l.pos}
          color={l.color}
          intensity={0}
          distance={7}
        />
      ))}

      {/*
       * ⚠️ NO afegir `<SoftShadows>` de drei amb three 0.185 (provat
       * 01/09/2026): injecta un shader PCSS que crida `unpackRGBAToDepth`,
       * funció que ja no existeix amb aquesta signatura a r185 → el fragment
       * shader NO compila i TOTS els `meshStandardMaterial` de l'escena
       * desapareixen (pantalla buida, només se'n salven les ContactShadows).
       * L'error surt per consola com "no matching overloaded function found".
       * L'alternativa barata per suavitzar és pujar `shadow-radius` a la
       * llum direccional, que sí funciona.
       *
       * ContactShadows: ombra de contacte suau sota la carpa. No substitueix
       * la direccional (que dona la direcció de la llum) — assenta la gent al
       * terra, que és on més es notava que "flotaven".
       */}
      {quality === 'high' && (
        <ContactShadows position={[0, 0.015, -4]} scale={26} opacity={0.5} blur={2.4} far={5} resolution={512} />
      )}

      {/*
       * Rebot: a les fotos la MOQUETA CIAN il.lumina la gent per sota (se'ls
       * veu el to blau a la cara inferior i a les cames). Un `ambientLight`
       * pla no ho pot fer -- il.lumina igual per totes bandes. L'hemisferi
       * si: cel per dalt, moqueta per baix. Els dos colors estan MESURATS de
       * `about-tent-stage.jpg`, no triats a ull: #afd5fa i #1979c7.
       */}
      <hemisphereLight ref={hemiRef} args={['#afd5fa', '#1979c7', 0.75]} position={[0, 6, -4]} />
      <ambientLight ref={ambientRef} intensity={0.34} />
      <directionalLight
        ref={sunRef}
        position={[6, 12, 4]}
        intensity={1.75}
        // En qualitat baixa la direccional NO projecta ombra: la passada
        // d'ombres duplica el nombre d'objectes dibuixats, i és el primer
        // que cal treure en GPU integrada o mòbil. Es compensa pujant una
        // mica l'ambient perquè l'escena no quedi plana.
        castShadow={quality === 'high'}
        shadow-radius={4}
        shadow-mapSize={[1024, 1024]}
        shadow-camera-left={-18}
        shadow-camera-right={18}
        shadow-camera-top={18}
        shadow-camera-bottom={-18}
      />
    </group>
  );
}

/**
 * Foquista: manté el pla de focus SOBRE el punt que mira la càmera, frame a
 * frame, com fa una persona a un rodatge.
 *
 * ⚠️ No serveix una `focusDistance` fixa. És una distància NORMALITZADA sobre
 * el rang near-far de la càmera (far ≈ 2000 per defecte a R3F), o sigui que
 * un 0,022 aparentment petit posa el focus a ~44 unitats i deixa TOTA
 * l'escena — que fa 20 unitats — desenfocada. Provat: la imatge sencera
 * quedava una taca lletosa.
 *
 * S'actualitza per `ref` i no per prop: canviar una prop d'un efecte cada
 * frame reconstruiria el pipeline de postprocés 60 cops per segon.
 */
function FocusPuller({ focusRef }: { focusRef: RefObject<THREE.Vector3> }) {
  const dofRef = useRef<{ target?: THREE.Vector3 } | null>(null);
  useFrame(() => {
    const t = dofRef.current?.target;
    if (t && focusRef.current) t.lerp(focusRef.current, 0.12);
  });
  return (
    <DepthOfField
      ref={dofRef as never}
      target={[0, 1.5, -4]}
      focalLength={0.018}
      bokehScale={1.8}
      height={480}
    />
  );
}

/**
 * `activeIndexRef` és el pont cap enfora del Canvas: `useFrame` actualitza
 * la ref (barat, cada frame), i `WorldScrolly` (React normal, fora de
 * three.js) la llegeix amb un `requestAnimationFrame` propi per actualitzar
 * l'state que sí provoca re-render de les captions.
 *
 * Per què no `Scroll html` de drei: crea el seu propi portal amb
 * `ReactDOMClient.createRoot()`, i sota React 19 + Fast Refresh en dev això
 * llençava "You are calling createRoot() on a container that has already
 * been passed to createRoot() before" (verificat 01/09/2026, consola del
 * navegador). Evitar-lo del tot és més senzill que perseguir la causa.
 */
function CameraRig({
  activeIndexRef,
  focusRef,
}: {
  activeIndexRef: RefObject<number>;
  focusRef: RefObject<THREE.Vector3>;
}) {
  const scroll = useScroll();

  useFrame((state) => {
    const progress = scroll.offset; // 0..1
    const segments = CHECKPOINTS.length - 1;
    const scaled = progress * segments;
    const idx = Math.min(Math.floor(scaled), segments - 1);
    const raw = scaled - idx;
    const t = easeInOutCubic(raw);
    const from = CHECKPOINTS[idx];
    const to = CHECKPOINTS[idx + 1];

    /*
     * Tall sec quan el checkpoint de destí ho demana: en lloc d'un travelling
     * que travessaria parets (carpa → interior de l'edifici), la càmera es
     * queda al pla A i salta al pla B a mig recorregut. És el que fa el cinema
     * entre espais, i de passada elimina el clipping.
     */
    const cutting = to.cut === true;
    const pos = cutting ? (raw < 0.5 ? from.camPos : to.camPos) : lerpV3(from.camPos, to.camPos, t);
    const look = cutting ? (raw < 0.5 ? from.camLook : to.camLook) : lerpV3(from.camLook, to.camLook, t);

    state.camera.position.set(...pos);
    state.camera.lookAt(...look);

    /*
     * Focal per pla: gran angular per situar, focal llarga per als moments
     * íntims. El FOV s'interpola sempre (també en un tall) perquè la lent
     * "respiri" i el salt no sigui del tot pla.
     */
    const cam = state.camera as THREE.PerspectiveCamera;
    const targetFov = from.fov + (to.fov - from.fov) * t;
    if (Math.abs(cam.fov - targetFov) > 0.01) {
      cam.fov = targetFov;
      cam.updateProjectionMatrix();
    }

    // El pla de focus va SEMPRE al punt que mira la camera (veure FocusPuller).
    if (focusRef.current) focusRef.current.set(...look);

    activeIndexRef.current = Math.min(Math.round(scaled), segments);
  });

  return null;
}

/**
 * `people` per defecte 'primitives': provat el pack CC0 de Kenney (§ Person),
 * els models llegeixen més com a "gent" de silueta però porten la SEVA paleta
 * (groc, verd, gris) i un aire de videojoc que trenca la marca — l'escena és
 * geomètrica i de color corporatiu. Es deixa 'models' seleccionable a `/lab`
 * perquè la decisió és estètica i la pren Albert veient-les de costat.
 */
export function WorldScrolly({ people = 'primitives' }: { people?: PeopleMode }) {
  const activeIndexRef = useRef(0);
  const focusRef = useRef(new THREE.Vector3(0, 1.5, -4));
  const [activeIndex, setActiveIndex] = useState(0);
  const quality = useQualityTier();

  useEffect(() => {
    let raf: number;
    const tick = () => {
      setActiveIndex((prev) => (prev === activeIndexRef.current ? prev : activeIndexRef.current));
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, []);

  const active = CHECKPOINTS[activeIndex];

  return (
    // El fons del div és el cel de DIA: és el que es veu abans que el canvas
    // pinti, i l'escena ara comença de dia (amb el navy d'abans hi havia un
    // flaix fosc en carregar).
    <div style={{ position: 'relative', height: '100vh', background: '#a8d4ef' }}>
      <Canvas
        camera={{ fov: 55 }}
        shadows={quality === 'high'}
        /*
         * `dpr` acotat: sense això, R3F renderitza al devicePixelRatio del
         * dispositiu. En una pantalla retina (DPR 2) o un mòbil (DPR 3) això
         * són 4 i 9 vegades més píxels que a la pantalla d'Albert (DPR 1) —
         * un multiplicador que NO es veu provant només aquí. 1,5 és el punt
         * on encara no s'aprecien serrells i ja no es paga el 4×.
         */
        dpr={quality === 'high' ? [1, 1.5] : 1}
        style={{ position: 'absolute', inset: 0 }}
      >
        <ScrollControls pages={CHECKPOINTS.length - 1} damping={0.25}>
          {/* Suspense: `useGLTF` suspèn mentre baixa els .glb. */}
          <Suspense fallback={null}>
            <Campus mode={people} quality={quality} />
          </Suspense>
          <CameraRig activeIndexRef={activeIndexRef} focusRef={focusRef} />
        </ScrollControls>

        {/*
         * Bloom sobre els materials emissius (finestres, backdrop MEME,
         * banners dels stands, llums de festa) — els fa "brillar" de veritat
         * en lloc de ser plans de color pla. Requereix `toneMapped={false}`
         * als materials perquè el seu valor superi el llindar de luminància.
         * Vignette fosca a les vores: centra la mirada, cost gairebé zero.
         *
         * En qualitat baixa NO es munta: són passades de postprocés a
         * resolució de pantalla, el segon cost més gros després de les ombres.
         */}
        {quality === 'high' && (
          <EffectComposer>
            <Bloom intensity={0.85} luminanceThreshold={0.88} luminanceSmoothing={0.25} mipmapBlur />
            <FocusPuller focusRef={focusRef} />
            <Vignette offset={0.28} darkness={0.55} />
          </EffectComposer>
        )}
      </Canvas>

      {/*
       * Vel fosc darrere del caption. NO és decoració: amb el Bloom activat,
       * una finestra o un banner emissiu just darrere del títol el deixava
       * il·legible (verificat al checkpoint de la festa). El gradient garanteix
       * contrast sigui quin sigui el fotograma 3D que hi ha al darrere.
       */}
      <div
        aria-hidden
        style={{
          position: 'absolute',
          inset: '0 0 auto 0',
          height: 260,
          background: 'linear-gradient(to bottom, rgba(6,12,26,0.82) 0%, rgba(6,12,26,0.45) 55%, rgba(6,12,26,0) 100%)',
          pointerEvents: 'none',
        }}
      />

      {/* Captions — React normal, FORA del Canvas (cap portal de drei). */}
      <div style={{ position: 'absolute', top: 32, left: 48, width: 520, pointerEvents: 'none' }}>
        <div style={{ color: '#26dfff', fontWeight: 700, textTransform: 'uppercase', fontSize: 14, letterSpacing: '0.08em' }}>
          {active.eyebrow}
        </div>
        <div style={{ color: 'white', fontWeight: 800, fontSize: 34, marginTop: 4, lineHeight: 1.15 }}>{active.title}</div>
      </div>

      <div
        style={{
          position: 'absolute',
          bottom: 24,
          left: 48,
          color: 'rgba(255,255,255,0.6)',
          fontSize: 13,
        }}
      >
        Fes scroll per avançar · {activeIndex + 1}/{CHECKPOINTS.length}
      </div>
    </div>
  );
}
