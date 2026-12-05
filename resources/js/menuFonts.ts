import { useEffect } from 'react';
import type { CSSProperties } from 'react';

export const defaultMenuFontId = 0;
export const maxMenuFontId = 100;

const currentAppFontFamily =
    '"Instrument Sans", ui-sans-serif, system-ui, sans-serif, "Apple Color Emoji", "Segoe UI Emoji", "Segoe UI Symbol", "Noto Color Emoji"';

interface MenuFontOption {
    id: number;
    label: string;
    family: string;
    fallback: string;
    googleFamily?: string;
}

interface MenuFontGroup {
    label: string;
    options: MenuFontOption[];
}

type GoogleFontEntry = string | { label: string; family?: string; fallback?: string };

function systemFont(id: number, label: string, fallback: string): MenuFontOption {
    return { id, label, family: label, fallback };
}

function googleFonts(startId: number, entries: GoogleFontEntry[], fallback: string): MenuFontOption[] {
    return entries.map((entry, index) => {
        const label = typeof entry === 'string' ? entry : entry.label;
        const family = typeof entry === 'string' ? entry : (entry.family ?? entry.label);
        const fontFallback = typeof entry === 'string' ? fallback : (entry.fallback ?? fallback);
        return {
            id: startId + index,
            label,
            family,
            fallback: fontFallback,
            googleFamily: family,
        };
    });
}

export const menuFontGroups: MenuFontGroup[] = [
    {
        label: 'System fonts and CSS fallbacks',
        options: [
            systemFont(1, 'Arial', 'sans-serif'),
            systemFont(2, 'Arial Black', 'sans-serif'),
            systemFont(3, 'Helvetica', 'sans-serif'),
            systemFont(4, 'Helvetica Neue', 'sans-serif'),
            systemFont(5, 'Verdana', 'sans-serif'),
            systemFont(6, 'Tahoma', 'sans-serif'),
            systemFont(7, 'Trebuchet MS', 'sans-serif'),
            systemFont(8, 'Segoe UI', 'sans-serif'),
            systemFont(9, 'Calibri', 'sans-serif'),
            systemFont(10, 'Impact', 'sans-serif'),
            systemFont(11, 'Times New Roman', 'serif'),
            systemFont(12, 'Times', 'serif'),
            systemFont(13, 'Georgia', 'serif'),
            systemFont(14, 'Garamond', 'serif'),
            systemFont(15, 'Palatino Linotype', 'serif'),
            systemFont(16, 'Courier New', 'monospace'),
            systemFont(17, 'Consolas', 'monospace'),
            systemFont(18, 'Menlo', 'monospace'),
            systemFont(19, 'Monaco', 'monospace'),
            systemFont(20, 'Comic Sans MS', 'cursive'),
        ],
    },
    {
        label: 'Sans-serif',
        options: googleFonts(
            21,
            [
                'Roboto',
                'Open Sans',
                'Inter',
                'Lato',
                'Montserrat',
                'Poppins',
                'Raleway',
                'Nunito',
                'Nunito Sans',
                'Source Sans 3',
                'Noto Sans',
                'Ubuntu',
                'Rubik',
                'PT Sans',
                'Oswald',
                'Roboto Condensed',
                'Mukta',
                'Hind',
                'Quicksand',
                'Assistant',
                'DM Sans',
                'Work Sans',
                'Figtree',
                'Manrope',
                'Mulish',
                'Barlow',
                'Cabin',
                'Oxygen',
                { label: "Muli's successor, Mulish", family: 'Mulish' },
                'Urbanist',
                'Archivo',
                'Public Sans',
                'Lexend',
                'Outfit',
                'IBM Plex Sans',
                'Space Grotesk',
                'Heebo',
                'Karla',
                'Josefin Sans',
                'Titillium Web',
            ],
            'sans-serif',
        ),
    },
    {
        label: 'Serif',
        options: googleFonts(
            61,
            [
                'Merriweather',
                'Playfair Display',
                'Lora',
                'Noto Serif',
                'PT Serif',
                'Source Serif 4',
                'Libre Baskerville',
                'EB Garamond',
                'Cormorant Garamond',
                'Libre Caslon Text',
                'Bitter',
                'Spectral',
                'Crimson Text',
                'Alegreya',
                'Vollkorn',
                'Cardo',
                'Old Standard TT',
                'DM Serif Display',
                'Bodoni Moda',
                'Fraunces',
            ],
            'serif',
        ),
    },
    {
        label: 'Monospace',
        options: googleFonts(
            81,
            [
                'Roboto Mono',
                'JetBrains Mono',
                'Fira Code',
                'Source Code Pro',
                'IBM Plex Mono',
                'Inconsolata',
                'Space Mono',
                'Ubuntu Mono',
                'Cousine',
                'DM Mono',
            ],
            'monospace',
        ),
    },
    {
        label: 'Display and handwritten',
        options: googleFonts(
            91,
            [
                { label: 'Bebas Neue', fallback: 'sans-serif' },
                { label: 'Anton', fallback: 'sans-serif' },
                { label: 'Abril Fatface', fallback: 'serif' },
                { label: 'Lobster', fallback: 'cursive' },
                { label: 'Cinzel', fallback: 'serif' },
                { label: 'Pacifico', fallback: 'cursive' },
                { label: 'Dancing Script', fallback: 'cursive' },
                { label: 'Caveat', fallback: 'cursive' },
                { label: 'Permanent Marker', fallback: 'cursive' },
                { label: 'Great Vibes', fallback: 'cursive' },
            ],
            'sans-serif',
        ),
    },
];

const menuFontsById = new Map(menuFontGroups.flatMap((group) => group.options).map((font) => [font.id, font]));

export function menuFontFamily(fontId: number): string {
    const font = menuFontsById.get(fontId);
    return font ? `"${font.family}", ${font.fallback}` : currentAppFontFamily;
}

export function menuFontStyle(fontId: number): CSSProperties & { '--font-sans': string } {
    const fontFamily = menuFontFamily(fontId);
    return { '--font-sans': fontFamily, fontFamily };
}

export function useMenuGoogleFonts(...fontIds: number[]): void {
    const families = Array.from(
        new Set(
            fontIds
                .map((fontId) => menuFontsById.get(fontId)?.googleFamily)
                .filter((family): family is string => family !== undefined),
        ),
    ).sort();
    const familyKey = families.join('|');

    useEffect(() => {
        const linkId = 'menu-selected-google-fonts';
        let link = document.querySelector<HTMLLinkElement>(`#${linkId}`);
        if (!familyKey) {
            link?.remove();
            return;
        }

        if (!link) {
            link = document.createElement('link');
            link.id = linkId;
            link.rel = 'stylesheet';
            link.referrerPolicy = 'no-referrer';
            document.head.append(link);
        }

        const query = new URLSearchParams();
        for (const family of familyKey.split('|')) {
            query.append('family', family);
        }
        query.set('display', 'swap');
        link.href = `https://fonts.googleapis.com/css2?${query.toString()}`;
    }, [familyKey]);
}
