import { Box, SimpleGrid, Stack, Text } from '@mantine/core';

export interface DarkStatItem {
  value: string;
  label: string;
}

// Rotació dels 2 accents de marca sobre negre.
const ACCENTS = ['cyan.5', 'spark.5'] as const;

/**
 * Bloc de xifres sobre negre (mockup Excalidraw "MEMENGINY WEB" § ABOUT).
 * Variant fosca del `Stats` de `@escola-enginyeria-uab/ui` — es promourà a `packages/ui` un
 * cop validat el disseny a mida real (veure PLA-CONTINGUT-I-COMPONENTS.md).
 */
export function DarkStats({ items, title }: { items: DarkStatItem[]; title?: string }) {
  return (
    <Box bg="ink.6" py={{ base: 40, md: 64 }} px="md" style={{ borderRadius: 12 }}>
      {title && (
        <Text ta="center" c="white" fw={800} fz={{ base: 22, md: 28 }} mb="xl">
          {title}
        </Text>
      )}
      <SimpleGrid cols={{ base: 2, sm: items.length }} spacing="xl">
        {items.map((s, i) => (
          <Stack key={s.label} gap={4} align="center" ta="center">
            <Text fw={800} fz={{ base: 32, md: 48 }} c={ACCENTS[i % ACCENTS.length]} lh={1} style={{ fontVariantNumeric: 'tabular-nums' }}>
              {s.value}
            </Text>
            <Text fz="sm" fw={500} c="gray.4" maw={200}>
              {s.label}
            </Text>
          </Stack>
        ))}
      </SimpleGrid>
    </Box>
  );
}
