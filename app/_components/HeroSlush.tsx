import { Box, Button, Container, Group, SimpleGrid, Stack, Text } from '@mantine/core';
import { BackgroundMedia } from './BackgroundMedia';
import { HeroTitle, type TitleSegment, type Typography } from './HeroTitle';

const stats = [
  { value: '80', label: 'empreses' },
  { value: '1.500+', label: 'participants' },
  { value: '1.000+', label: 'entrevistes 1 a 1' },
  { value: '12', label: 'edicions' },
];

/**
 * Variant de hero "estil Slush" (slush.org, 01/09/2026): foto a pantalla
 * completa amb scrim fosc, titular amb pesos de font mixtos (paraules clau
 * en bold dins la mateixa frase), i les xifres integrades DINS del hero (no
 * en una secció a part — per això `HomeBody` es crida amb `showStats={false}`
 * en aquesta pàgina). Comparada en viu amb `HeroWebSummit` (`/`) abans de
 * triar direcció amb l'equip.
 */
const segments: TitleSegment[] = [
  { text: 'La fira de tecnologia i enginyeria ' },
  { text: 'de referència de la UAB', strong: true },
  { text: ' des de 2014. ' },
  { text: 'Pont entre estudiants i el món professional.', strong: true },
];

export function HeroSlush({
  background = 'photo',
  typography = 'mixed',
}: {
  background?: 'photo' | 'video' | '3d' | 'flat';
  typography?: Typography;
}) {
  return (
    <Box
      component="section"
      style={{
        position: 'relative',
        minHeight: 'calc(92svh - var(--app-nav-h, 64px))',
        display: 'flex',
        alignItems: 'flex-end',
        overflow: 'hidden',
      }}
    >
      <Box style={{ position: 'absolute', inset: 0 }}>
        <BackgroundMedia type={background} />
        <Box
          style={{
            position: 'absolute',
            inset: 0,
            background: 'linear-gradient(to top, rgba(0,0,0,0.92) 0%, rgba(0,0,0,0.55) 40%, rgba(0,0,0,0.2) 100%)',
          }}
        />
      </Box>

      <Container size="lg" w="100%" py={{ base: 32, md: 56 }} style={{ position: 'relative' }}>
        <Text
          component="span"
          fz="sm"
          fw={700}
          tt="uppercase"
          c="gray.4"
          style={{ letterSpacing: '0.1em' }}
        >
          13a edició · 18 de març de 2027 · Escola d’Enginyeria UAB
        </Text>

        {/* El titular passa pel component compartit `HeroTitle` perquè l'eix
            TIPOGRAFIA de `/lab` valgui també aquí; `mixed` (pesos mixtos dins
            la frase) segueix sent el default d'aquesta variant, que és el que
            la fa "Slush". El gris atenuat puja de `gray.5` a `gray.3`: sobre
            foto amb scrim, `gray.5` no arribava a AA. */}
        <HeroTitle
          segments={segments}
          typography={typography}
          color="white"
          dimColor="gray.3"
          fz={{ base: 32, sm: 46, md: 58 }}
          maw={880}
          mt="sm"
        />

        <SimpleGrid cols={{ base: 2, sm: 4 }} spacing="xl" mt={40} mb={32} maw={720}>
          {stats.map((s) => (
            <Stack key={s.label} gap={0}>
              <Text fw={800} fz={{ base: 24, md: 32 }} c="white" lh={1}>
                {s.value}
              </Text>
              <Text fz="xs" fw={600} tt="uppercase" c="gray.5" style={{ letterSpacing: '0.04em' }}>
                {s.label}
              </Text>
            </Stack>
          ))}
        </SimpleGrid>

        <Group>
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
            style={{ borderColor: 'white' }}
          >
            Per a empreses
          </Button>
        </Group>
      </Container>
    </Box>
  );
}
