import Image from 'next/image';
import { Box, Text, Title } from '@mantine/core';

interface Moment {
  media: 'photo' | 'video';
  src: string;
  alt: string;
  eyebrow: string;
  title: string;
}

const moments: Moment[] = [
  {
    media: 'video',
    src: '/img/fira-2026/entrada-loop.mp4',
    alt: "Caminant cap a l'entrada de la MEMEnginy 2026, pla real del teaser oficial",
    eyebrow: '08:00 · Arribes',
    title: 'Travesses la porta i ja hi ets.',
  },
  {
    media: 'photo',
    src: '/img/fira-2026/moment-xerrada.jpg',
    alt: 'Silueta d’un ponent davant d’una pantalla de text durant una xerrada a la MEMEnginy 2026',
    eyebrow: 'Entres a una xerrada',
    title: 'Algú t’explica el que fa de veritat.',
  },
  {
    media: 'photo',
    src: '/img/fira-2026/estudiants-1to1-interview.jpg',
    alt: "Estudiant en una entrevista 1 a 1 amb una empresa a la MEMEnginy 2026",
    eyebrow: 'Parles amb una empresa',
    title: 'Deu minuts. Sense currículum de per mig.',
  },
  {
    media: 'photo',
    src: '/img/fira-2026/estudiants-classe-taller.jpg',
    alt: 'Taller pràctic amb estudiants a la MEMEnginy 2026',
    eyebrow: 'Proves un taller',
    title: 'Les mans, no només els apunts.',
  },
  {
    media: 'photo',
    src: '/img/fira-2026/gallery-party-lights.jpg',
    alt: 'Festa de clausura de la MEMEnginy 2026',
    eyebrow: 'I acabes ballant',
    title: 'Perquè un dia sencer també és això.',
  },
];

/**
 * Prototip de "scrollytelling" — seqüència de moments reals del dia, un per
 * pantalla, amb zoom lligat DIRECTAMENT a la posició de scroll (CSS
 * `animation-timeline: view()`, `.meme-moment-media` a globals.css) — dona
 * sensació d'avançar cap a l'escena. SENSE Three.js: reconstruir la facultat
 * en 3D exigiria escanejar/modelar l'edifici real (projecte a part, no
 * assets que tinguem). El primer moment és VÍDEO real (no foto): els
 * primers 2s del teaser oficial 2026 ja mostren algú caminant cap a
 * l'entrada — literal, no simulat.
 *
 * Explorat 01/09/2026 a petició d'Albert. Viu a `/preview-scrolly`, no
 * enllaçat al nav.
 */
export function MomentsScrolly() {
  return (
    <Box>
      {moments.map((m) => (
        <Box
          key={m.src}
          style={{
            position: 'relative',
            minHeight: '100svh',
            display: 'flex',
            alignItems: 'flex-end',
            overflow: 'hidden',
          }}
        >
          {m.media === 'video' ? (
            // eslint-disable-next-line jsx-a11y/media-has-caption -- decoratiu, sense àudio
            <video
              className="meme-moment-media"
              autoPlay
              muted
              loop
              playsInline
              style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'cover' }}
            >
              <source src={m.src} type="video/mp4" />
            </video>
          ) : (
            <Box className="meme-moment-media" style={{ position: 'absolute', inset: 0 }}>
              <Image src={m.src} alt={m.alt} fill sizes="100vw" style={{ objectFit: 'cover' }} />
            </Box>
          )}
          <Box
            style={{
              position: 'absolute',
              inset: 0,
              background: 'linear-gradient(to top, rgba(0,0,0,0.75) 0%, rgba(0,0,0,0.15) 45%, rgba(0,0,0,0) 70%)',
            }}
          />
          <Box style={{ position: 'relative', padding: '48px' }}>
            <Text c="cyan.4" fw={700} tt="uppercase" fz="sm" style={{ letterSpacing: '0.08em' }}>
              {m.eyebrow}
            </Text>
            <Title order={2} c="white" fz={{ base: 28, md: 44 }} maw={700} mt={4}>
              {m.title}
            </Title>
          </Box>
        </Box>
      ))}
    </Box>
  );
}
