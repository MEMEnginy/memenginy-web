import Image from 'next/image';
import { Box, Button, Container, Group, Stack, Text } from '@mantine/core';
import { BackgroundMedia } from './BackgroundMedia';
import { HeroTitle, type TitleSegment, type Typography } from './HeroTitle';

const segments: TitleSegment[] = [
  { text: 'MEMEnginy — ' },
  { text: 'Passion-Driven, Future-Powered', strong: true },
];

/**
 * Variant de hero "estil Web Summit" (websummit.com, 01/09/2026): 2 targetes
 * de cantonades arrodonides sobre un fons amb degradat de marca — foto gran
 * a l'esquerra, targeta petita (testimoni/xifra) a la dreta. Comparada en viu
 * amb `HeroSlush` (`/preview-slush`) abans de triar direcció amb l'equip.
 */
export function HeroWebSummit({
  background = 'photo',
  typography = 'sans',
}: {
  background?: 'photo' | 'video' | '3d' | 'flat';
  typography?: Typography;
}) {
  return (
    <Box
      style={{
        background: 'linear-gradient(120deg, var(--mantine-color-spark-7), var(--mantine-color-ink-6) 55%, var(--mantine-color-cyan-8))',
      }}
      py={{ base: 'md', md: 'xl' }}
    >
      <Container size="lg" py={{ base: 24, md: 40 }}>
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
        <HeroTitle
          segments={segments}
          typography={typography}
          color="white"
          dimColor="gray.3"
          fz={{ base: 34, sm: 48, md: 60 }}
          maw={780}
          mt="md"
        />
        <Group mt="lg" mb="xl">
          <Button component="a" href="/estudiants" size="lg" color="spark" radius="md" fw={800}>
            Vull participar-hi
          </Button>
          <Button component="a" href="/empreses" size="lg" variant="white" radius="md" fw={700} c="ink.6">
            Per a empreses
          </Button>
        </Group>

        <Group align="stretch" gap="md" wrap="wrap">
          <Box
            style={{ position: 'relative', flex: '2 1 480px', minHeight: 380, borderRadius: 20, overflow: 'hidden' }}
          >
            <BackgroundMedia type={background} />
          </Box>

          <Box
            bg="white"
            p="xl"
            style={{ flex: '1 1 320px', minHeight: 380, borderRadius: 20, display: 'flex', flexDirection: 'column', justifyContent: 'space-between' }}
          >
            <Box>
              <Box style={{ position: 'relative', aspectRatio: '16 / 10', borderRadius: 12, overflow: 'hidden', marginBottom: 20 }}>
                <Image
                  src="/img/fira-2026/estudiants-1to1-interview.jpg"
                  alt="Estudiant en una entrevista 1 a 1 a la MEMEnginy 2026"
                  fill
                  sizes="30vw"
                  style={{ objectFit: 'cover' }}
                />
              </Box>
              <Text fz={{ base: 22, md: 26 }} fw={800} lh={1.2} c="ink.6">
                “La fira de tecnologia i enginyeria de referència de la UAB.”
              </Text>
            </Box>
            <Stack gap={4} mt="md">
              <Text fz="sm" c="gray.7">
                80 empreses · 1.500+ participants · 1.000+ entrevistes 1 a 1 (2026)
              </Text>
            </Stack>
          </Box>
        </Group>
      </Container>
    </Box>
  );
}
