import Image from 'next/image';
import { Box, Button, Container, Group, SimpleGrid, Stack, Text } from '@mantine/core';
import { BackgroundMedia } from './BackgroundMedia';
import { BrandDuotone } from './BrandDuotone';
import { HeroTitle, type TitleSegment, type Typography } from './HeroTitle';

const stats = [
  { value: '80', label: 'empreses' },
  { value: '1.500+', label: 'participants' },
  { value: '1.000+', label: 'entrevistes 1 a 1' },
  { value: '12', label: 'edicions' },
];

const segments: TitleSegment[] = [
  { text: 'La fira de tecnologia i enginyeria de referència de la UAB.' },
];

/**
 * Hero de la MEMEnginy — direcció TRIADA per Albert l'01/09/2026 després de
 * comparar-les en viu a `/lab`: *"me gusta un slush, con tarjetas de websummit
 * y la foto igual usar un degradado en la foto como el que hay actualmente en
 * la web de memenginy.cat. Tipografía sans un peso"*.
 *
 * És un HÍBRID deliberat de les dues referències capturades el mateix dia:
 *  - de **slush.org**, l'estructura: foto a sang que ocupa el primer viewport
 *    sencer, contingut ancorat a baix;
 *  - de **websummit.com**, el llenguatge de TARGETES arrodonides — però amb un
 *    canvi: a Web Summit les targetes són el mèdia (foto gran + citació);
 *    aquí el mèdia ja és el fons, així que les targetes porten el que la foto
 *    no pot dir — la citació i les xifres;
 *  - del **memenginy.cat actual**, el degradat duotò (`BrandDuotone`), que és
 *    el que fa que això segueixi semblant la MEMEnginy i no una plantilla.
 *
 * Tipografia: `sans` d'un sol pes, per decisió expressa. Els pesos mixtos
 * (Slush) i la mono (t3chfest) segueixen provables a `/lab` per si l'equip vol
 * revisar-ho, però el default d'aquesta variant és el que va dir Albert.
 */
export function HeroHybrid({
  background = 'photo',
  typography = 'sans',
  duotone = true,
}: {
  background?: 'photo' | 'video' | '3d' | 'flat';
  typography?: Typography;
  duotone?: boolean;
}) {
  const tinted = duotone && background !== 'flat';

  return (
    <Box
      component="section"
      style={{
        position: 'relative',
        minHeight: 'calc(100svh - var(--app-nav-h, 64px))',
        display: 'flex',
        alignItems: 'flex-end',
        overflow: 'hidden',
      }}
    >
      {/* `isolation: isolate` acota el `mix-blend-mode` del duotò a aquesta
          capa: sense això, el multiply es menjaria també el que hi ha darrere
          del hero en alguns navegadors. */}
      <Box style={{ position: 'absolute', inset: 0, isolation: 'isolate' }}>
        {/* La desaturació va al contenidor de la foto, no al `<Image>`, perquè
            val igual per al vídeo i per a l'escena 3D. */}
        <Box style={{ position: 'absolute', inset: 0, filter: tinted ? 'grayscale(1) contrast(1.06)' : undefined }}>
          <BackgroundMedia type={background} />
        </Box>
        {tinted ? (
          <BrandDuotone />
        ) : (
          <Box
            style={{
              position: 'absolute',
              inset: 0,
              background: 'linear-gradient(to top, rgba(10,10,14,0.9) 0%, rgba(10,10,14,0.45) 45%, rgba(10,10,14,0.1) 100%)',
            }}
          />
        )}
      </Box>

      <Container size="lg" w="100%" py={{ base: 28, md: 48 }} style={{ position: 'relative' }}>
        <Text
          component="span"
          fz="sm"
          fw={800}
          tt="uppercase"
          c="black"
          bg="cyan.5"
          px="sm"
          py={4}
          style={{ letterSpacing: '0.06em', borderRadius: 6, display: 'inline-block' }}
        >
          13a edició · 18 de març de 2027
        </Text>

        {/* Mides retallades respecte de les altres variants (58 → 46 a `md`) i
            `maw` més estret: amb targetes A SOTA, el titular ja no és l'únic
            que ha de cabre al primer viewport. Mesurat a 1366×768, que és on
            es trencava: el bloc sencer no hi entrava i les targetes quedaven
            tallades per la meitat (§0.septies — el primer viewport ha de
            omplir-se I cabre). */}
        <HeroTitle
          segments={segments}
          typography={typography}
          color="white"
          dimColor="gray.3"
          fz={{ base: 28, sm: 38, md: 46 }}
          maw={760}
          mt="sm"
        />

        <Group mt="md">
          <Button component="a" href="/estudiants" size="lg" color="spark" radius="md" fw={800}>
            Vull participar-hi
          </Button>
          <Button component="a" href="/empreses" size="lg" variant="white" radius="md" fw={700} c="ink.6">
            Per a empreses
          </Button>
        </Group>

        {/* Les targetes de Web Summit, amb el contingut que la foto no diu. */}
        <Group align="stretch" gap="md" mt={{ base: 18, md: 24 }} wrap="wrap">
          <Box
            bg="white"
            p={{ base: 'sm', md: 'md' }}
            style={{ flex: '2 1 420px', borderRadius: 20, display: 'flex', flexDirection: 'column', gap: 10 }}
          >
            {/* 16/5 i no 16/7: la targeta és una PROVA (mira, això passa de
                debò), no una segona portada — la foto gran ja és el fons. */}
            <Box style={{ position: 'relative', aspectRatio: '16 / 5', borderRadius: 12, overflow: 'hidden' }}>
              <Image
                src="/img/fira-2026/estudiants-1to1-interview.jpg"
                alt="Estudiant en una entrevista 1 a 1 a la MEMEnginy 2026"
                fill
                sizes="(max-width: 768px) 100vw, 45vw"
                style={{ objectFit: 'cover' }}
              />
            </Box>
            <Text fz={{ base: 16, md: 19 }} fw={800} lh={1.25} c="ink.6">
              “Pont entre els estudiants de l’Escola i el món professional, des de 2014.”
            </Text>
          </Box>

          <Box
            p={{ base: 'sm', md: 'md' }}
            style={{
              flex: '1 1 300px',
              display: 'flex',
              alignItems: 'center',
              borderRadius: 20,
              // Targeta translúcida: deixa veure el duotò de sota (continuïtat
              // amb el fons) sense que el text hi perdi contrast.
              background: 'rgba(12,12,18,0.62)',
              backdropFilter: 'blur(6px)',
              border: '1px solid rgba(255,255,255,0.18)',
            }}
          >
            <SimpleGrid cols={2} spacing="md" w="100%">
              {stats.map((s) => (
                <Stack key={s.label} gap={2}>
                  <Text fw={800} fz={{ base: 22, md: 28 }} c="white" lh={1}>
                    {s.value}
                  </Text>
                  <Text fz="xs" fw={600} tt="uppercase" c="gray.3" style={{ letterSpacing: '0.04em' }}>
                    {s.label}
                  </Text>
                </Stack>
              ))}
            </SimpleGrid>
          </Box>
        </Group>
      </Container>
    </Box>
  );
}
