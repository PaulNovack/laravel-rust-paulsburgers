export const customizationGroupFontScaleOptions = ['x-small', 'small', 'medium', 'large', 'x-large'] as const;

export type CustomizationGroupFontScale = (typeof customizationGroupFontScaleOptions)[number];

export const customizationGroupFontScaleZoom: Record<CustomizationGroupFontScale, number> = {
    'x-small': 0.8,
    small: 1,
    medium: 1.15,
    large: 1.3,
    'x-large': 1.45,
};
