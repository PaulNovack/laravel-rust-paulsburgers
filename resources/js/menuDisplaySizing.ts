export type MenuDisplayScale = 'small' | 'normal' | 'large';

export const menuDisplaySizing: Record<
    MenuDisplayScale,
    {
        categoryHeading: string;
        itemName: string;
        itemDetails: string;
        itemOptions: string;
        tilePadding: string;
    }
> = {
    small: {
        categoryHeading: 'text-sm',
        itemName: 'text-base',
        itemDetails: 'text-sm leading-5',
        itemOptions: 'text-sm leading-5',
        tilePadding: 'p-0.5',
    },
    normal: {
        categoryHeading: 'text-base',
        itemName: 'text-lg',
        itemDetails: 'text-base leading-6',
        itemOptions: 'text-base leading-6',
        tilePadding: 'p-1',
    },
    large: {
        categoryHeading: 'text-lg',
        itemName: 'text-xl',
        itemDetails: 'text-lg leading-7',
        itemOptions: 'text-lg leading-7',
        tilePadding: 'p-2',
    },
};
