import { Box, Button, Group, Text, Title } from '@mantine/core';

/**
 * CTA d'alt contrast ("SHOW US WHAT YOU'VE GOT", mockup ESTUDIANTS). To
 * directe, gen-Z — inspirat en fires de tecnologia/startups (Slush hi és
 * citada com a referència al propi tauler). Es promourà a `packages/ui` un
 * cop validat el disseny a mida real.
 *
 * Fons `spark.5` (morat ADR-008, `#dd00ff`, verificat contra el watermark
 * real de les 901 fotos de 2026): text BLANC — l'ADR-008 mesura 6,2:1 per a
 * blanc sobre morat (passa AA), no per a negre.
 */
export function SparkCta({
  eyebrow,
  title,
  text,
  buttonLabel,
  href,
}: {
  eyebrow?: string;
  title: string;
  text: string;
  buttonLabel: string;
  href: string;
}) {
  return (
    <Box bg="spark.5" p={{ base: 'lg', md: 'xl' }} style={{ borderRadius: 12 }}>
      <Group justify="space-between" align="flex-end" wrap="wrap" gap="lg">
        <Box style={{ maxWidth: 560 }}>
          {eyebrow && (
            <Text fz="xs" fw={800} tt="uppercase" c="white" style={{ letterSpacing: '0.08em' }}>
              {eyebrow}
            </Text>
          )}
          <Title order={2} fz={{ base: 26, md: 34 }} fw={900} c="white" mt={4} tt="uppercase" lh={1.05}>
            {title}
          </Title>
          <Text mt={10} c="white" fw={500}>
            {text}
          </Text>
        </Box>
        <Button component="a" href={href} size="lg" color="ink" radius="sm">
          {buttonLabel}
        </Button>
      </Group>
    </Box>
  );
}
