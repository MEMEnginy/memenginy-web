import { Box, Button, Container, Group, Text, Title } from '@mantine/core';
import { MomentsScrolly } from '../_components/MomentsScrolly';
import { HomeBody } from '../_components/HomeBody';

export const metadata = { title: 'Preview — scrollytelling', robots: { index: false, follow: false } };

/**
 * PREVIEW — recorregut narratiu pel dia (scrollytelling), tercera direcció
 * explorada 01/09/2026 al costat de `/` (Web Summit) i `/preview-slush`.
 * NO enllaçada al nav — esborrar quan es decideixi.
 */
export default function PreviewScrollyPage() {
  return (
    <>
      <Box py={{ base: 60, md: 100 }}>
        <Container size="md">
          <Text fz="sm" fw={700} tt="uppercase" c="spark.6" style={{ letterSpacing: '0.08em' }}>
            13a edició · 18 de març de 2027
          </Text>
          <Title order={1} fz={{ base: 36, md: 56 }} mt="sm" maw={700}>
            Un dia a la MEMEnginy, minut a minut.
          </Title>
          <Group mt="lg">
            <Button component="a" href="#moments" size="lg" color="spark" radius="sm" fw={800}>
              Veure el recorregut ↓
            </Button>
          </Group>
        </Container>
      </Box>
      <div id="moments">
        <MomentsScrolly />
      </div>
      <HomeBody />
    </>
  );
}
