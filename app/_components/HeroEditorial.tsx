import { Box, Button, Container, Group, SimpleGrid, Stack, Text } from '@mantine/core';
import { BackgroundMedia } from './BackgroundMedia';
import { SplitFlapBoard } from './SplitFlapBoard';
import { HeroTitle, type TitleSegment, type Typography } from './HeroTitle';

const facts = [
  { value: '80', label: 'empreses' },
  { value: '1.500+', label: 'participants' },
  { value: '1.000+', label: 'entrevistes 1 a 1' },
  { value: '12', label: 'edicions' },
];

const segments: TitleSegment[] = [
  { text: 'La fira de tecnologia i enginyeria ' },
  { text: 'de referència de la UAB', strong: true },
  { text: ', des de 2014.' },
];

/**
 * Tercera estructura de hero per a `/lab` — "editorial" (01/09/2026).
 *
 * La diferència de fons amb `HeroWebSummit` i `HeroSlush` no és l'estil: és de
 * QUÈ depèn cada una. Aquelles dues se sostenen sobre el fons (foto, vídeo o
 * 3D) i sense material bo queden buides. Aquesta se sosté sobre la TIPOGRAFIA
 * i un mecanisme (el taulell), i funciona amb `background="flat"` — que és
 * l'estat real del web cada any fins que hi ha fotos de l'edició.
 *
 * Referència capturada i deconstruïda: t3chfest.es (UC3M) — congrés
 * universitari de la mateixa mida, zero fotografia, i la seva firma reflueix
 * bé a 390px. Comparació completa a la sessió del 01/09/2026.
 *
 * L'eyebrow porta les dades dures (data, lloc, edició) en monoespaiada: en un
 * event el primer que busca qualsevol visitant és QUAN i ON, i aquí no ha de
 * competir amb cap foto.
 */
export function HeroEditorial({
  background = 'flat',
  typography = 'mono',
  signature = true,
}: {
  background?: 'photo' | 'video' | '3d' | 'flat';
  typography?: Typography;
  signature?: boolean;
}) {
  return (
    <Box
      component="section"
      style={{
        position: 'relative',
        minHeight: 'calc(100svh - var(--app-nav-h, 64px))',
        display: 'flex',
        alignItems: 'center',
        overflow: 'hidden',
      }}
    >
      <Box style={{ position: 'absolute', inset: 0 }}>
        <BackgroundMedia type={background} />
        {/* Amb foto/vídeo/3D el text necessita scrim; amb `flat` el degradat ja
            és fosc i un segon vel només l'enfangaria. */}
        {background !== 'flat' && (
          <Box style={{ position: 'absolute', inset: 0, background: 'rgba(15,15,18,0.72)' }} />
        )}
      </Box>

      <Container size="lg" w="100%" py={{ base: 28, md: 48 }} style={{ position: 'relative' }}>
        <Text
          fz={{ base: 11, md: 13 }}
          c="cyan.4"
          tt="uppercase"
          style={{ fontFamily: 'var(--font-mono), ui-monospace, monospace', letterSpacing: '0.12em' }}
        >
          18.03.2027 · Escola d’Enginyeria UAB · 13a edició
        </Text>

        <HeroTitle
          segments={segments}
          typography={typography}
          color="white"
          // Gris clar deliberat (no `gray.5`/`gray.6`): sobre aquest fons fosc
          // ha de passar AA com a text gran. Mesurat al navegador, no a ull.
          dimColor="gray.3"
          fz={{ base: 30, sm: 42, md: 54 }}
          maw={900}
          mt="sm"
        />

        {signature && (
          <Box mt={{ base: 24, md: 32 }} maw={860}>
            <SplitFlapBoard />
          </Box>
        )}

        <SimpleGrid cols={{ base: 2, sm: 4 }} spacing="lg" mt={{ base: 24, md: 34 }} maw={720}>
          {facts.map((f) => (
            <Stack key={f.label} gap={2}>
              <Text
                fz={{ base: 22, md: 28 }}
                c="white"
                lh={1}
                style={{ fontFamily: 'var(--font-mono), ui-monospace, monospace', fontWeight: 600 }}
              >
                {f.value}
              </Text>
              <Text fz="xs" fw={600} tt="uppercase" c="gray.3" style={{ letterSpacing: '0.05em' }}>
                {f.label}
              </Text>
            </Stack>
          ))}
        </SimpleGrid>

        <Group mt={{ base: 24, md: 34 }}>
          <Button component="a" href="/estudiants" size="lg" color="spark" radius="sm" fw={800}>
            Vull participar-hi
          </Button>
          <Button
            component="a"
            href="/empreses"
            size="lg"
            variant="outline"
            radius="sm"
            fw={700}
            c="white"
            style={{ borderColor: 'rgba(255,255,255,0.55)' }}
          >
            Per a empreses
          </Button>
        </Group>
      </Container>
    </Box>
  );
}
