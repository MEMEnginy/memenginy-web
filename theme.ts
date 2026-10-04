import { mergeThemeOverrides } from '@mantine/core';
import { uabBaseTheme } from '@escola-enginyeria-uab/theme';
import { memenginyBrand } from './brand';

/** Theme final = ADN base UAB + marca MEMEnginy (veure DESIGN-TOKENS.md § Theming). */
export const theme = mergeThemeOverrides(uabBaseTheme, memenginyBrand);
