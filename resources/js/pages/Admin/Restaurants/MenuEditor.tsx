import { Link, router, useForm } from '@inertiajs/react';
import {
    type FormEvent,
    type InputHTMLAttributes,
    type KeyboardEvent,
    type TextareaHTMLAttributes,
    useEffect,
    useMemo,
    useState,
} from 'react';

import { compareMenuText, menuSectionKey, menuSectionTitle, moveNoneOptionsLast } from '../../../menuSections';
import {
    customizationGroupFontScaleOptions,
    type CustomizationGroupFontScale,
} from '../../../customizationGroupFontScale';
import { defaultMenuFontId, maxMenuFontId, menuFontGroups } from '../../../menuFonts';

interface Restaurant {
    name: string;
    slug: string;
}

interface Menu {
    id: number;
    name: string;
    slug: string;
}

interface EditableMenuItem {
    id: number;
    name: string;
    type: string;
    category: string;
    description?: string | null;
    size?: string | null;
    order_in_group?: number | null;
    image_filename?: string | null;
    image_display_size?: string;
    image_as_background?: boolean;
    price: number;
    active?: boolean;
    toppings?: string[] | null;
    aliases?: string[] | null;
    customization_group_ids?: string[];
    customization_groups?: CustomizationGroup[] | null;
    [key: string]: unknown;
}

interface NewMenuItemDraft {
    name: string;
    type: string;
    category: string;
    price: string;
    size: string;
    description: string;
}

interface SpeechReplacement {
    heard_phrase: string;
    replacement_phrase: string;
}

interface MenuTestPhrase {
    phrase: string;
    expected_action?: string;
    expected_item_id?: number;
    expected_item_name?: string;
    expected_quantity?: number;
    expected_add?: string[];
    expected_remove?: string[];
    [key: string]: unknown;
}

interface MenuSettings {
    active: boolean;
    primary_color: string;
    accent_color: string;
    background_color: string;
    surface_color: string;
    category_text_color: string;
    item_name_text_color: string;
    item_label_background_color?: string;
    item_label_background_mode?: 'color' | 'overlay';
    display_item_number?: boolean;
    order_panel_font?: number;
    other_panel_font?: number;
    layout: string;
    item_columns?: number;
    speech_display_scale?: SpeechDisplayScale | 'normal';
    customization_group_font_scale?: CustomizationGroupFontScale;
}

interface MenuSource {
    menu_image_url?: string;
    menu_image_date?: string;
    burger_menu_url?: string;
    burger_prices_checked_date?: string;
    notes?: string;
    [key: string]: unknown;
}

type MenuSourceField =
    | 'menu_image_url'
    | 'menu_image_date'
    | 'burger_menu_url'
    | 'burger_prices_checked_date'
    | 'notes';

interface CustomizationOption {
    name: string;
    aliases?: string[];
    price_delta_cents?: number;
    allow_multiple?: boolean;
    min_quantity?: number;
    max_quantity?: number;
    [key: string]: unknown;
}

interface CustomizationGroup {
    name: string;
    required?: boolean;
    min_selections?: number;
    max_selections?: number | null;
    read_options_aloud?: boolean;
    options: CustomizationOption[];
    [key: string]: unknown;
}

interface MenuDisplay {
    id: number;
    show_order: boolean;
    mode?: 'menu' | 'categorical';
    categories?: string[];
    item_ids?: number[] | null;
    category_order?: string[];
}

interface MenuDisplaySettings {
    order_display_id?: number | null;
    rotation_interval_seconds?: number;
    rotation_show_order?: boolean;
    displays: MenuDisplay[];
}

interface MenuDocument {
    tax_rate?: number;
    restaurant_name?: string;
    restaurant_slug?: string;
    menu_name?: string;
    menu_slug?: string;
    menu_settings?: MenuSettings;
    source?: MenuSource;
    items?: Record<string, EditableMenuItem>;
    toppings?: string[];
    modifier_aliases?: Record<string, string[]>;
    speech_replacements?: SpeechReplacement[];
    speech_phrase_replacements?: SpeechReplacement[];
    item_customizations_enabled?: boolean;
    customization_groups?: Record<string, CustomizationGroup>;
    category_customizations?: Record<string, CustomizationGroup[]>;
    display_settings?: MenuDisplaySettings | null;
    test_phrases?: MenuTestPhrase[];
    [key: string]: unknown;
}

const menuItemImageDisplaySizes = ['off', '32px', '64px', '96px', '128px', '212px', '256px'];
const menuItemColumnOptions = [2, 3, 4, 5, 6] as const;
const speechDisplayScaleOptions = ['x-small', 'small', 'medium', 'large', 'x-large'] as const;
const rotationIntervalSecondsMin = 1;
const rotationIntervalSecondsMax = 300;
const defaultRotationIntervalSeconds = 10;
const recommendedMaxScreenPanels = 15;

type SpeechDisplayScale = (typeof speechDisplayScaleOptions)[number];

function normalizeSpeechDisplayScale(scale: SpeechDisplayScale | 'normal' | undefined): SpeechDisplayScale {
    return scale === undefined || scale === 'normal' ? 'medium' : scale;
}

interface Props {
    restaurant: Restaurant;
    menu: Menu;
    document: string;
    voiceServicesEnabled: boolean;
}

const menuEditorTabs = [
    { id: 'details', label: 'Details' },
    { id: 'items', label: 'Menu items' },
    { id: 'screens', label: 'Screens' },
    { id: 'customization-groups', label: 'Customization groups' },
    { id: 'customizations', label: 'Options & speech' },
    { id: 'test-phrases', label: 'Test phrases' },
] as const;

type MenuEditorTab = (typeof menuEditorTabs)[number]['id'];
const MAX_MENU_DISPLAYS = 10;

interface BufferedInputProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'value' | 'onChange' | 'onBlur'> {
    value: string;
    onCommit: (value: string) => void;
}

function BufferedInput({ value, onCommit, ...props }: BufferedInputProps) {
    const [draft, setDraft] = useState(value);

    useEffect(() => setDraft(value), [value]);

    return (
        <input
            {...props}
            data-buffered-input=""
            value={draft}
            onChange={(event) => setDraft(event.currentTarget.value)}
            onBlur={() => {
                if (draft !== value) onCommit(draft);
            }}
        />
    );
}

interface BufferedTextareaProps extends Omit<
    TextareaHTMLAttributes<HTMLTextAreaElement>,
    'value' | 'onChange' | 'onBlur'
> {
    value: string;
    onCommit: (value: string) => void;
}

function BufferedTextarea({ value, onCommit, ...props }: BufferedTextareaProps) {
    const [draft, setDraft] = useState(value);

    useEffect(() => setDraft(value), [value]);

    return (
        <textarea
            {...props}
            data-buffered-input=""
            value={draft}
            onChange={(event) => setDraft(event.currentTarget.value)}
            onBlur={() => {
                if (draft !== value) onCommit(draft);
            }}
        />
    );
}

interface DebouncedInputProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'value' | 'onChange'> {
    value: string;
    onValueChange: (value: string) => void;
}

function DebouncedInput({ value, onValueChange, ...props }: DebouncedInputProps) {
    const [draft, setDraft] = useState(value);

    useEffect(() => setDraft(value), [value]);
    useEffect(() => {
        if (draft === value) return;
        const timer = window.setTimeout(() => onValueChange(draft), 180);
        return () => window.clearTimeout(timer);
    }, [draft, onValueChange, value]);

    return <input {...props} value={draft} onChange={(event) => setDraft(event.currentTarget.value)} />;
}

function isCustomizationGroups(value: unknown): value is CustomizationGroup[] {
    return (
        Array.isArray(value) &&
        value.every((group) => {
            if (typeof group !== 'object' || group === null || Array.isArray(group)) return false;
            const groupRecord = group as Record<string, unknown>;
            if (
                typeof groupRecord.name !== 'string' ||
                !Array.isArray(groupRecord.options) ||
                (groupRecord.read_options_aloud !== undefined && typeof groupRecord.read_options_aloud !== 'boolean')
            ) {
                return false;
            }
            return groupRecord.options.every((option) => {
                if (typeof option !== 'object' || option === null || Array.isArray(option)) return false;
                return typeof (option as Record<string, unknown>).name === 'string';
            });
        })
    );
}

function isMenuDisplaySettings(value: unknown): value is MenuDisplaySettings {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
    const settings = value as Record<string, unknown>;
    const displays = settings.displays;
    if (!Array.isArray(displays)) return false;
    const orderDisplayId = settings.order_display_id;
    const rotationIntervalSeconds = settings.rotation_interval_seconds;
    const rotationShowOrder = settings.rotation_show_order;

    return (
        (orderDisplayId === undefined ||
            orderDisplayId === null ||
            (typeof orderDisplayId === 'number' &&
                Number.isInteger(orderDisplayId) &&
                orderDisplayId > 0 &&
                orderDisplayId <= 255)) &&
        (rotationIntervalSeconds === undefined ||
            (typeof rotationIntervalSeconds === 'number' &&
                Number.isInteger(rotationIntervalSeconds) &&
                rotationIntervalSeconds >= rotationIntervalSecondsMin &&
                rotationIntervalSeconds <= rotationIntervalSecondsMax)) &&
        (rotationShowOrder === undefined || typeof rotationShowOrder === 'boolean') &&
        displays.every((display) => {
            if (typeof display !== 'object' || display === null || Array.isArray(display)) return false;
            const screen = display as Record<string, unknown>;
            return (
                typeof screen.id === 'number' &&
                Number.isInteger(screen.id) &&
                screen.id > 0 &&
                screen.id <= 255 &&
                typeof screen.show_order === 'boolean' &&
                (screen.mode === undefined || screen.mode === 'menu' || screen.mode === 'categorical') &&
                (screen.categories === undefined ||
                    (Array.isArray(screen.categories) &&
                        screen.categories.every((category) => typeof category === 'string'))) &&
                (screen.item_ids === undefined ||
                    screen.item_ids === null ||
                    (Array.isArray(screen.item_ids) &&
                        screen.item_ids.every(
                            (itemId) => typeof itemId === 'number' && Number.isSafeInteger(itemId),
                        ))) &&
                (screen.category_order === undefined ||
                    (Array.isArray(screen.category_order) &&
                        screen.category_order.every((category) => typeof category === 'string') &&
                        new Set(screen.category_order).size === screen.category_order.length))
            );
        })
    );
}

function isSpeechReplacements(value: unknown): value is SpeechReplacement[] {
    return (
        Array.isArray(value) &&
        value.every(
            (replacement) =>
                typeof replacement === 'object' &&
                replacement !== null &&
                !Array.isArray(replacement) &&
                typeof (replacement as Record<string, unknown>).heard_phrase === 'string' &&
                typeof (replacement as Record<string, unknown>).replacement_phrase === 'string',
        )
    );
}

function isMenuTestPhrases(value: unknown): value is MenuTestPhrase[] {
    return (
        Array.isArray(value) &&
        value.every((phrase) => {
            if (typeof phrase !== 'object' || phrase === null || Array.isArray(phrase)) return false;
            const testPhrase = phrase as Record<string, unknown>;
            return (
                typeof testPhrase.phrase === 'string' &&
                (testPhrase.expected_action === undefined || typeof testPhrase.expected_action === 'string') &&
                (testPhrase.expected_item_id === undefined ||
                    (typeof testPhrase.expected_item_id === 'number' &&
                        Number.isSafeInteger(testPhrase.expected_item_id))) &&
                (testPhrase.expected_item_name === undefined || typeof testPhrase.expected_item_name === 'string') &&
                (testPhrase.expected_quantity === undefined ||
                    (typeof testPhrase.expected_quantity === 'number' &&
                        Number.isSafeInteger(testPhrase.expected_quantity))) &&
                (testPhrase.expected_add === undefined ||
                    (Array.isArray(testPhrase.expected_add) &&
                        testPhrase.expected_add.every((item) => typeof item === 'string'))) &&
                (testPhrase.expected_remove === undefined ||
                    (Array.isArray(testPhrase.expected_remove) &&
                        testPhrase.expected_remove.every((item) => typeof item === 'string')))
            );
        })
    );
}

function isMenuSource(value: unknown): value is MenuSource {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
    return ['menu_image_url', 'menu_image_date', 'burger_menu_url', 'burger_prices_checked_date', 'notes'].every(
        (field) => {
            const entry = (value as Record<string, unknown>)[field];
            return entry === undefined || typeof entry === 'string';
        },
    );
}

function isMenuSettings(value: unknown): boolean {
    if (typeof value !== 'object' || value === null || Array.isArray(value)) return false;
    const settings = value as Record<string, unknown>;
    const itemColumns = settings.item_columns;
    const itemLabelBackgroundMode = settings.item_label_background_mode;
    const displayItemNumber = settings.display_item_number;
    const speechDisplayScale = settings.speech_display_scale;
    const customizationGroupFontScale = settings.customization_group_font_scale;
    const isMenuFontId = (fontId: unknown) =>
        fontId === undefined ||
        (typeof fontId === 'number' &&
            Number.isInteger(fontId) &&
            fontId >= defaultMenuFontId &&
            fontId <= maxMenuFontId);
    const isColor = (color: unknown) =>
        color === undefined || (typeof color === 'string' && /^#[\da-f]{6}$/i.test(color));
    return (
        isColor(settings.category_text_color) &&
        isColor(settings.item_name_text_color) &&
        isColor(settings.item_label_background_color) &&
        (itemLabelBackgroundMode === undefined ||
            itemLabelBackgroundMode === 'color' ||
            itemLabelBackgroundMode === 'overlay') &&
        (displayItemNumber === undefined || typeof displayItemNumber === 'boolean') &&
        (itemColumns === undefined ||
            (typeof itemColumns === 'number' &&
                Number.isInteger(itemColumns) &&
                menuItemColumnOptions.some((columns) => columns === itemColumns))) &&
        (speechDisplayScale === undefined ||
            speechDisplayScale === 'normal' ||
            speechDisplayScaleOptions.some((scale) => scale === speechDisplayScale)) &&
        (customizationGroupFontScale === undefined ||
            customizationGroupFontScaleOptions.some((scale) => scale === customizationGroupFontScale)) &&
        isMenuFontId(settings.order_panel_font) &&
        isMenuFontId(settings.other_panel_font)
    );
}

function parseDocument(source: string): MenuDocument | null {
    try {
        const value: unknown = JSON.parse(source);
        if (typeof value !== 'object' || value === null || Array.isArray(value)) {
            return null;
        }
        const document = value as Record<string, unknown>;
        if (
            (document.items !== undefined &&
                (typeof document.items !== 'object' || document.items === null || Array.isArray(document.items))) ||
            (document.toppings !== undefined &&
                (!Array.isArray(document.toppings) ||
                    document.toppings.some((topping) => typeof topping !== 'string'))) ||
            (document.category_customizations !== undefined &&
                (typeof document.category_customizations !== 'object' ||
                    document.category_customizations === null ||
                    Array.isArray(document.category_customizations) ||
                    Object.values(document.category_customizations).some(
                        (groups) => !isCustomizationGroups(groups),
                    ))) ||
            (document.customization_groups !== undefined &&
                (typeof document.customization_groups !== 'object' ||
                    document.customization_groups === null ||
                    Array.isArray(document.customization_groups) ||
                    Object.values(document.customization_groups).some((group) => !isCustomizationGroups([group])))) ||
            (document.modifier_aliases !== undefined &&
                (typeof document.modifier_aliases !== 'object' ||
                    document.modifier_aliases === null ||
                    Array.isArray(document.modifier_aliases) ||
                    Object.values(document.modifier_aliases).some(
                        (aliases) => !Array.isArray(aliases) || aliases.some((alias) => typeof alias !== 'string'),
                    ))) ||
            (document.display_settings !== undefined &&
                document.display_settings !== null &&
                !isMenuDisplaySettings(document.display_settings)) ||
            (document.menu_settings !== undefined && !isMenuSettings(document.menu_settings)) ||
            (document.speech_replacements !== undefined && !isSpeechReplacements(document.speech_replacements)) ||
            (document.speech_phrase_replacements !== undefined &&
                !isSpeechReplacements(document.speech_phrase_replacements)) ||
            (document.test_phrases !== undefined && !isMenuTestPhrases(document.test_phrases)) ||
            (document.source !== undefined && !isMenuSource(document.source))
        ) {
            return null;
        }
        if (
            document.items &&
            Object.values(document.items).some((item) => {
                if (typeof item !== 'object' || item === null || Array.isArray(item)) return true;
                const menuItem = item as Record<string, unknown>;
                return (
                    (menuItem.toppings !== undefined &&
                        menuItem.toppings !== null &&
                        (!Array.isArray(menuItem.toppings) ||
                            menuItem.toppings.some((topping) => typeof topping !== 'string'))) ||
                    (menuItem.aliases !== undefined &&
                        menuItem.aliases !== null &&
                        (!Array.isArray(menuItem.aliases) ||
                            menuItem.aliases.some((alias) => typeof alias !== 'string'))) ||
                    (menuItem.image_filename !== undefined &&
                        menuItem.image_filename !== null &&
                        typeof menuItem.image_filename !== 'string') ||
                    (menuItem.image_display_size !== undefined &&
                        (typeof menuItem.image_display_size !== 'string' ||
                            !menuItemImageDisplaySizes.includes(menuItem.image_display_size))) ||
                    (menuItem.image_as_background !== undefined && typeof menuItem.image_as_background !== 'boolean') ||
                    (menuItem.order_in_group !== undefined &&
                        menuItem.order_in_group !== null &&
                        (typeof menuItem.order_in_group !== 'number' ||
                            !Number.isSafeInteger(menuItem.order_in_group) ||
                            menuItem.order_in_group < 1)) ||
                    (menuItem.customization_group_ids !== undefined &&
                        (!Array.isArray(menuItem.customization_group_ids) ||
                            menuItem.customization_group_ids.some((groupId) => typeof groupId !== 'string'))) ||
                    (menuItem.customization_groups !== undefined &&
                        menuItem.customization_groups !== null &&
                        !isCustomizationGroups(menuItem.customization_groups))
                );
            })
        ) {
            return null;
        }
        return value as MenuDocument;
    } catch {
        return null;
    }
}

function menuItemImageUrl(restaurantSlug: string, filename: string) {
    return `/storage/restaurants/${encodeURIComponent(restaurantSlug)}/menu-items/${encodeURIComponent(filename)}`;
}

function splitList(value: string) {
    return value
        .split(',')
        .map((item) => item.trim())
        .filter(Boolean);
}

function compareMenuItems(left: EditableMenuItem, right: EditableMenuItem): number {
    return (
        compareMenuText(left.type, right.type) ||
        compareMenuText(left.category, right.category) ||
        compareMenuText(left.name, right.name) ||
        left.id - right.id
    );
}

function displayHasItem(display: MenuDisplay, item: EditableMenuItem): boolean {
    if (display.item_ids !== undefined && display.item_ids !== null) {
        return display.item_ids.includes(item.id);
    }
    return display.categories?.includes(item.category) ?? false;
}

function displayPanelCount(display: MenuDisplay, items: EditableMenuItem[]): number {
    const panels = new Set<string>();

    items
        .filter((item) => displayHasItem(display, item))
        .forEach((item) => {
            const details = item.description?.trim() || (item.toppings ?? []).join(', ');
            const group = item.size ? JSON.stringify(['size', item.name, details]) : JSON.stringify(['item', item.id]);
            panels.add(JSON.stringify([menuSectionKey(item.category, item.type), group]));
        });

    return panels.size;
}

function CustomizationGroupsEditor({
    groups,
    hideAddGroup = false,
    onChange,
}: {
    groups: CustomizationGroup[];
    hideAddGroup?: boolean;
    onChange: (groups: CustomizationGroup[]) => void;
}) {
    function updateGroup(index: number, patch: Partial<CustomizationGroup>) {
        onChange(groups.map((group, groupIndex) => (groupIndex === index ? { ...group, ...patch } : group)));
    }

    function updateOption(groupIndex: number, optionIndex: number, patch: Partial<CustomizationOption>) {
        onChange(
            groups.map((group, index) =>
                index === groupIndex
                    ? {
                          ...group,
                          options: group.options.map((option, currentIndex) =>
                              currentIndex === optionIndex ? { ...option, ...patch } : option,
                          ),
                      }
                    : group,
            ),
        );
    }

    return (
        <div className="space-y-4">
            <p className="text-sm text-zinc-600">
                To make an ingredient countable (for example, beef patties or meatballs), enable the quantity control on
                its choice below. Set its minimum, maximum, and price per unit, then assign this group to each
                applicable item in the Menu items tab.
            </p>
            {groups.map((group, groupIndex) => (
                <article key={groupIndex} className="rounded-lg border border-zinc-200 p-4">
                    <div className="flex flex-wrap items-end gap-3">
                        <label className="min-w-52 flex-1 text-sm font-medium">
                            Choice group
                            <BufferedInput
                                value={group.name}
                                onCommit={(name) => updateGroup(groupIndex, { name })}
                                className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                            />
                        </label>
                        <label className="text-sm font-medium">
                            Minimum
                            <BufferedInput
                                type="number"
                                min="0"
                                value={String(group.min_selections ?? 0)}
                                onCommit={(value) => updateGroup(groupIndex, { min_selections: Number(value) })}
                                className="mt-1 min-h-10 w-24 rounded-md border border-zinc-300 px-3"
                            />
                        </label>
                        <label className="text-sm font-medium">
                            Maximum
                            <BufferedInput
                                type="number"
                                min="0"
                                value={String(group.max_selections ?? '')}
                                onCommit={(value) =>
                                    updateGroup(groupIndex, {
                                        max_selections: value ? Number(value) : null,
                                    })
                                }
                                className="mt-1 min-h-10 w-24 rounded-md border border-zinc-300 px-3"
                            />
                        </label>
                        <label className="flex min-h-10 items-center gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={group.required ?? false}
                                onChange={(event) => updateGroup(groupIndex, { required: event.target.checked })}
                                className="size-4 accent-orange-700"
                            />
                            Required
                        </label>
                        <label className="flex min-h-10 items-center gap-2 text-sm font-medium">
                            <input
                                type="checkbox"
                                checked={group.read_options_aloud ?? false}
                                onChange={(event) =>
                                    updateGroup(groupIndex, { read_options_aloud: event.target.checked })
                                }
                                className="size-4 accent-orange-700"
                            />
                            Read options aloud
                        </label>
                        <button
                            type="button"
                            onClick={() => onChange(groups.filter((_, index) => index !== groupIndex))}
                            className="min-h-10 text-sm font-semibold text-red-700 underline"
                        >
                            Remove group
                        </button>
                    </div>
                    <div className="mt-4 space-y-3">
                        {moveNoneOptionsLast(group.options).map((option) => {
                            const optionIndex = group.options.indexOf(option);
                            return (
                                <div
                                    key={optionIndex}
                                    className="grid gap-3 rounded-md bg-zinc-50 p-3 sm:grid-cols-2 lg:grid-cols-[1fr_1fr_9rem_auto]"
                                >
                                    <label className="text-sm font-medium">
                                        Choice
                                        <BufferedInput
                                            value={option.name}
                                            onCommit={(name) => updateOption(groupIndex, optionIndex, { name })}
                                            className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                                        />
                                    </label>
                                    <label className="text-sm font-medium">
                                        Spoken aliases (comma separated)
                                        <BufferedInput
                                            value={(option.aliases ?? []).join(', ')}
                                            onCommit={(value) =>
                                                updateOption(groupIndex, optionIndex, { aliases: splitList(value) })
                                            }
                                            className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                                        />
                                    </label>
                                    <label className="text-sm font-medium">
                                        {option.allow_multiple ? 'Price per unit (cents)' : 'Extra price (cents)'}
                                        <BufferedInput
                                            type="number"
                                            value={String(option.price_delta_cents ?? 0)}
                                            onCommit={(value) =>
                                                updateOption(groupIndex, optionIndex, {
                                                    price_delta_cents: Number(value),
                                                })
                                            }
                                            className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                                        />
                                    </label>
                                    <label className="flex min-h-10 items-center gap-2 text-sm font-medium">
                                        <input
                                            type="checkbox"
                                            checked={option.allow_multiple ?? false}
                                            onChange={(event) =>
                                                updateOption(groupIndex, optionIndex, {
                                                    allow_multiple: event.currentTarget.checked,
                                                    min_quantity: event.currentTarget.checked
                                                        ? (option.min_quantity ?? 0)
                                                        : 0,
                                                    max_quantity: event.currentTarget.checked
                                                        ? (option.max_quantity ?? 0) > 1
                                                            ? option.max_quantity
                                                            : 3
                                                        : 1,
                                                })
                                            }
                                            className="size-4 accent-orange-700"
                                        />
                                        Use quantity selector and voice quantity commands
                                    </label>
                                    {option.allow_multiple && (
                                        <>
                                            <label className="text-sm font-medium">
                                                Minimum quantity
                                                <BufferedInput
                                                    type="number"
                                                    min="0"
                                                    max={option.max_quantity ?? 100}
                                                    value={String(option.min_quantity ?? 0)}
                                                    onCommit={(value) =>
                                                        updateOption(groupIndex, optionIndex, {
                                                            min_quantity: Number(value),
                                                        })
                                                    }
                                                    className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                                                />
                                            </label>
                                            <label className="text-sm font-medium">
                                                Maximum quantity
                                                <BufferedInput
                                                    type="number"
                                                    min={option.min_quantity ?? 0}
                                                    max="100"
                                                    value={String(option.max_quantity ?? 3)}
                                                    onCommit={(value) =>
                                                        updateOption(groupIndex, optionIndex, {
                                                            max_quantity: Number(value),
                                                        })
                                                    }
                                                    className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 px-3"
                                                />
                                            </label>
                                        </>
                                    )}
                                    <button
                                        type="button"
                                        onClick={() =>
                                            updateGroup(groupIndex, {
                                                options: group.options.filter((_, index) => index !== optionIndex),
                                            })
                                        }
                                        className="min-h-10 self-end text-sm font-semibold text-red-700 underline"
                                    >
                                        Remove choice
                                    </button>
                                </div>
                            );
                        })}
                        <button
                            type="button"
                            onClick={() =>
                                updateGroup(groupIndex, {
                                    options: [
                                        ...group.options,
                                        {
                                            name: 'New choice',
                                            aliases: [],
                                            price_delta_cents: 0,
                                            allow_multiple: false,
                                            min_quantity: 0,
                                            max_quantity: 1,
                                        },
                                    ],
                                })
                            }
                            className="text-sm font-semibold text-orange-800 underline"
                        >
                            Add choice
                        </button>
                    </div>
                </article>
            ))}
            {!hideAddGroup && (
                <button
                    type="button"
                    onClick={() =>
                        onChange([
                            ...groups,
                            {
                                name: 'New choice group',
                                required: false,
                                min_selections: 0,
                                max_selections: 1,
                                options: [
                                    {
                                        name: 'New choice',
                                        aliases: [],
                                        price_delta_cents: 0,
                                        allow_multiple: false,
                                        min_quantity: 0,
                                        max_quantity: 1,
                                    },
                                ],
                            },
                        ])
                    }
                    className="text-sm font-semibold text-orange-800 underline"
                >
                    Add choice group
                </button>
            )}
        </div>
    );
}

export default function MenuEditor({ restaurant, menu, document, voiceServicesEnabled }: Props) {
    const form = useForm({ document });
    const [submitAfterBlur, setSubmitAfterBlur] = useState(false);
    const [activeTab, setActiveTab] = useState<MenuEditorTab>('details');
    const [itemSearch, setItemSearch] = useState('');
    const [itemCategoryFilter, setItemCategoryFilter] = useState('');
    const [newItemDraft, setNewItemDraft] = useState<NewMenuItemDraft | null>(null);
    const [newItemError, setNewItemError] = useState<string | null>(null);
    const [customizationGroupFilter, setCustomizationGroupFilter] = useState('');
    const [uploadingImageItemId, setUploadingImageItemId] = useState<number | null>(null);
    const [imageUploadError, setImageUploadError] = useState<{ itemId: number; message: string } | null>(null);
    const parsedDocument = useMemo(() => parseDocument(form.data.document), [form.data.document]);
    const items = parsedDocument?.items;
    const itemEntries = useMemo(
        () =>
            items && typeof items === 'object'
                ? Object.entries(items)
                      .filter((entry): entry is [string, EditableMenuItem] => {
                          return typeof entry[1] === 'object' && entry[1] !== null;
                      })
                      .sort(([, left], [, right]) => compareMenuItems(left, right))
                : [],
        [items],
    );
    const menuPhotoCount = itemEntries.filter(([, item]) => Boolean(item.image_filename)).length;
    const itemCategories = useMemo(
        () =>
            [
                ...new Set(
                    itemEntries.map(([, item]) => item.category.trim()).filter((category) => category.length > 0),
                ),
            ].sort(compareMenuText),
        [itemEntries],
    );
    const searchQuery = itemSearch.trim().toLowerCase();
    const filteredItemEntries = useMemo(
        () =>
            itemEntries.filter(([itemKey, item]) => {
                if (itemCategoryFilter && item.category !== itemCategoryFilter) return false;
                if (!searchQuery) return true;

                const searchableText = [
                    itemKey,
                    String(item.id),
                    item.name,
                    item.type,
                    item.category,
                    item.size ?? '',
                    item.description ?? '',
                ]
                    .join(' ')
                    .toLowerCase();
                return searchableText.includes(searchQuery);
            }),
        [itemEntries, itemCategoryFilter, searchQuery],
    );
    const testActions = useMemo(
        () =>
            Array.from(
                new Set([
                    'add',
                    'remove',
                    'noop',
                    ...(parsedDocument?.test_phrases ?? [])
                        .map((phrase) => phrase.expected_action)
                        .filter((action): action is string => Boolean(action)),
                ]),
            ),
        [parsedDocument?.test_phrases],
    );
    const editUrl = `/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${menu.id}/edit`;
    const menuPath = `/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}`;
    const menuDisplays = parsedDocument?.display_settings?.displays ?? [];
    const configuredOrderDisplayId = parsedDocument?.display_settings?.order_display_id;
    const categoricalDisplay = menuDisplays.find((display) => display.mode === 'categorical');
    const orderDisplayId =
        categoricalDisplay?.id ??
        menuDisplays.find((display) => display.id === configuredOrderDisplayId)?.id ??
        menuDisplays.find((display) => display.id === 1)?.id ??
        menuDisplays[0]?.id ??
        null;
    const secondaryDisplays = menuDisplays.filter((display) => display.id !== 1);
    const customizationGroupEntries = useMemo(
        () => Object.entries(parsedDocument?.customization_groups ?? {}),
        [parsedDocument?.customization_groups],
    );
    const filteredCustomizationGroupEntries = useMemo(
        () =>
            customizationGroupFilter
                ? customizationGroupEntries.filter(([groupId]) => groupId === customizationGroupFilter)
                : customizationGroupEntries,
        [customizationGroupEntries, customizationGroupFilter],
    );

    useEffect(() => {
        if (!submitAfterBlur) return;

        setSubmitAfterBlur(false);
        form.put(editUrl);
    }, [editUrl, form, submitAfterBlur]);

    function screenUrl(displayId: number) {
        return displayId === 1 ? menuPath : `${menuPath}/display/${displayId}`;
    }

    function uploadItemImage(itemKey: string, itemId: number, image: File) {
        setUploadingImageItemId(itemId);
        setImageUploadError(null);
        router.post(
            `${editUrl}/items/${itemId}/image`,
            { image },
            {
                forceFormData: true,
                preserveScroll: true,
                onError: (errors) => {
                    const message = Object.values(errors).find((error): error is string => typeof error === 'string');
                    setImageUploadError({
                        itemId,
                        message: errors.image ?? message ?? 'The server rejected the image upload.',
                    });
                },
                onHttpException: (response) => {
                    setImageUploadError({
                        itemId,
                        message:
                            response.status === 413
                                ? 'The image upload exceeds the server request-size limit. Try a smaller file.'
                                : `The server returned HTTP ${response.status} while processing the image.`,
                    });
                },
                onNetworkError: (error) => {
                    setImageUploadError({ itemId, message: `The upload connection failed: ${error.message}` });
                },
                onSuccess: (page) => {
                    const storedDocument =
                        typeof page.props.document === 'string' ? parseDocument(page.props.document) : null;
                    const storedItem = storedDocument?.items?.[itemKey];
                    const current = parseDocument(form.data.document);
                    if (!storedItem || typeof storedItem.image_filename !== 'string' || !current?.items?.[itemKey]) {
                        setImageUploadError({ itemId, message: 'The uploaded image was not returned by the server.' });
                        return;
                    }

                    current.items[itemKey] = {
                        ...current.items[itemKey],
                        image_filename: storedItem.image_filename,
                        image_display_size: storedItem.image_display_size,
                        image_as_background: storedItem.image_as_background,
                    };
                    form.setData('document', JSON.stringify(current, null, 2));
                },
                onFinish: () => setUploadingImageItemId(null),
            },
        );
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const activeElement = event.currentTarget.ownerDocument.activeElement;
        if (activeElement instanceof HTMLElement && activeElement.hasAttribute('data-buffered-input')) {
            setSubmitAfterBlur(true);
            activeElement.blur();
            return;
        }

        form.put(editUrl);
    }

    function handleTabKeyDown(event: KeyboardEvent<HTMLButtonElement>, currentIndex: number) {
        let nextIndex: number;
        if (event.key === 'ArrowRight') nextIndex = (currentIndex + 1) % menuEditorTabs.length;
        else if (event.key === 'ArrowLeft') {
            nextIndex = (currentIndex - 1 + menuEditorTabs.length) % menuEditorTabs.length;
        } else if (event.key === 'Home') nextIndex = 0;
        else if (event.key === 'End') nextIndex = menuEditorTabs.length - 1;
        else return;

        event.preventDefault();
        const nextTab = menuEditorTabs[nextIndex];
        setActiveTab(nextTab.id);
        event.currentTarget.parentElement?.querySelector<HTMLButtonElement>(`#menu-tab-${nextTab.id}`)?.focus();
    }

    function updateItem(itemKey: string, field: string, value: unknown) {
        const current = parseDocument(form.data.document);
        if (!current?.items) return;

        current.items[itemKey] = { ...current.items[itemKey], [field]: value };
        form.setData('document', JSON.stringify(current, null, 2));
    }

    function commitCategory(itemKey: string, currentCategory: string, category: string) {
        if (category !== currentCategory) {
            updateItem(itemKey, 'category', category);
            if (itemCategoryFilter === currentCategory) setItemCategoryFilter('');
        }
    }

    function updateDisplayMode(index: number, mode: 'menu' | 'categorical') {
        updateDocument((current) => {
            const settings = current.display_settings;
            const displays = settings?.displays ?? [];
            const display = displays[index];
            if (
                !display ||
                (mode === 'categorical' &&
                    displays.some((other, otherIndex) => otherIndex !== index && other.mode === 'categorical'))
            ) {
                return current;
            }

            return {
                ...current,
                display_settings: {
                    ...settings,
                    displays: displays.map((other, displayIndex) =>
                        displayIndex === index
                            ? { ...other, mode, ...(mode === 'categorical' ? { show_order: true } : {}) }
                            : other,
                    ),
                    order_display_id: mode === 'categorical' ? display.id : settings?.order_display_id,
                },
            };
        });
    }

    function openNewItemModal() {
        setNewItemError(null);
        setNewItemDraft({
            name: '',
            type: 'food',
            category: itemCategoryFilter,
            price: '0',
            size: '',
            description: '',
        });
    }

    function updateNewItemDraft(patch: Partial<NewMenuItemDraft>) {
        setNewItemDraft((current) => (current ? { ...current, ...patch } : current));
    }

    function addItem(draft: NewMenuItemDraft) {
        const current = parseDocument(form.data.document);
        if (!current) {
            setNewItemError('The menu data could not be read. Refresh the page before adding an item.');
            return;
        }
        const nextItems = { ...current.items };
        let temporaryId = -Date.now();
        while (String(temporaryId) in nextItems) temporaryId -= 1;
        nextItems[String(temporaryId)] = {
            id: temporaryId,
            name: draft.name.trim(),
            type: draft.type.trim(),
            category: draft.category.trim(),
            description: draft.description.trim() || null,
            size: draft.size.trim() || null,
            price: Number(draft.price),
            toppings: [],
            aliases: [],
            active: true,
        };
        form.setData('document', JSON.stringify({ ...current, items: nextItems }, null, 2));
        setItemCategoryFilter('');
        setItemSearch(draft.name.trim());
        setNewItemDraft(null);
        setNewItemError(null);
    }

    function saveNewItem() {
        if (!newItemDraft) return;

        const name = newItemDraft.name.trim();
        const type = newItemDraft.type.trim();
        const category = newItemDraft.category.trim();
        const price = Number(newItemDraft.price);
        if (!name || !type || !category) {
            setNewItemError('Enter an item name, type, and category.');
            return;
        }
        if (!newItemDraft.price.trim() || !Number.isFinite(price) || price < 0 || price > 999999.99) {
            setNewItemError('Enter a price between 0 and 999999.99.');
            return;
        }

        addItem(newItemDraft);
    }

    function removeItem(itemKey: string) {
        const current = parseDocument(form.data.document);
        if (!current?.items) return;
        const nextItems = { ...current.items };
        const removedItemId = nextItems[itemKey]?.id;
        delete nextItems[itemKey];
        const displaySettings = current.display_settings
            ? {
                  ...current.display_settings,
                  displays: current.display_settings.displays.map((display) => ({
                      ...display,
                      item_ids: display.item_ids?.filter((itemId) => itemId !== removedItemId),
                  })),
              }
            : current.display_settings;
        form.setData(
            'document',
            JSON.stringify(
                {
                    ...current,
                    items: nextItems,
                    display_settings: displaySettings,
                },
                null,
                2,
            ),
        );
    }

    function updateDocument(update: (current: MenuDocument) => MenuDocument) {
        const current = parseDocument(form.data.document);
        if (current) form.setData('document', JSON.stringify(update(current), null, 2));
    }

    function setAllMenuImagesAsBackgrounds() {
        updateDocument((current) => ({
            ...current,
            items: Object.fromEntries(
                Object.entries(current.items ?? {}).map(([itemKey, item]) => [
                    itemKey,
                    item.image_filename ? { ...item, image_as_background: true } : item,
                ]),
            ),
        }));
    }

    function updateDisplay(index: number, patch: Partial<MenuDisplay>) {
        updateDocument((current) => {
            const settings = current.display_settings;
            const displays = settings?.displays ?? [];
            const currentDisplay = displays[index];
            if (!currentDisplay) return current;

            const updatedDisplays = displays.map((display, displayIndex) => {
                if (displayIndex !== index) return display;
                const updated = { ...display, ...patch };
                if (updated.mode === 'categorical') updated.show_order = true;
                return updated;
            });
            const categoricalDisplay = updatedDisplays.find((display) => display.mode === 'categorical');
            const selectedOrderDisplayId =
                categoricalDisplay?.id ??
                settings?.order_display_id ??
                displays.find((display) => display.id === 1)?.id ??
                displays[0]?.id;
            const orderDisplayId =
                selectedOrderDisplayId === currentDisplay.id ? (patch.id ?? currentDisplay.id) : selectedOrderDisplayId;

            return {
                ...current,
                display_settings: {
                    ...settings,
                    displays: updatedDisplays,
                    order_display_id: orderDisplayId,
                },
            };
        });
    }

    function updateOrderDisplay(displayId: number) {
        updateDocument((current) => {
            const settings = current.display_settings;
            if (!settings?.displays.some((display) => display.id === displayId)) {
                return current;
            }

            return {
                ...current,
                display_settings: { ...settings, order_display_id: displayId },
            };
        });
    }

    function updateRotationInterval(seconds: number) {
        if (
            !Number.isInteger(seconds) ||
            seconds < rotationIntervalSecondsMin ||
            seconds > rotationIntervalSecondsMax
        ) {
            return;
        }

        updateDocument((current) => {
            const settings = current.display_settings;
            if (!settings) return current;

            return {
                ...current,
                display_settings: { ...settings, rotation_interval_seconds: seconds },
            };
        });
    }

    function updateRotationOrderPanel(showOrder: boolean) {
        updateDocument((current) => {
            const settings = current.display_settings;
            if (!settings) return current;

            return {
                ...current,
                display_settings: { ...settings, rotation_show_order: showOrder },
            };
        });
    }

    function displayCategories(display: MenuDisplay): string[] {
        const availableCategories = [
            ...new Set(
                itemEntries
                    .filter(([, item]) => displayHasItem(display, item))
                    .map(([, item]) => menuSectionKey(item.category, item.type)),
            ),
        ].sort((left, right) => compareMenuText(menuSectionTitle(left), menuSectionTitle(right)));
        const availableCategorySet = new Set(availableCategories);
        const configuredCategories = [
            ...new Set((display.category_order ?? []).filter((category) => availableCategorySet.has(category))),
        ];

        return [
            ...configuredCategories,
            ...availableCategories.filter((category) => !configuredCategories.includes(category)),
        ];
    }

    function moveCategory(displayIndex: number, categoryIndex: number, direction: -1 | 1) {
        const display = parsedDocument?.display_settings?.displays[displayIndex];
        if (!display) return;

        const categories = displayCategories(display);
        const nextIndex = categoryIndex + direction;
        if (nextIndex < 0 || nextIndex >= categories.length) return;

        const nextCategories = [...categories];
        const [category] = nextCategories.splice(categoryIndex, 1);
        if (category === undefined) return;
        nextCategories.splice(nextIndex, 0, category);

        const unassignedCategories = (display.category_order ?? []).filter(
            (configuredCategory) => !categories.includes(configuredCategory),
        );
        updateDisplay(displayIndex, { category_order: [...nextCategories, ...unassignedCategories] });
    }

    function resetCategoryOrder(displayIndex: number) {
        updateDisplay(displayIndex, { category_order: [] });
    }

    function addDisplay() {
        updateDocument((current) => {
            const displays = current.display_settings?.displays ?? [];
            if (displays.length >= MAX_MENU_DISPLAYS) return current;
            const usedIds = new Set(displays.map((display) => display.id));
            const id = Array.from({ length: 255 }, (_, index) => index + 1).find(
                (candidate) => !usedIds.has(candidate),
            );
            if (id === undefined) return current;

            return {
                ...current,
                display_settings: {
                    ...current.display_settings,
                    order_display_id:
                        current.display_settings?.order_display_id ??
                        displays.find((display) => display.id === 1)?.id ??
                        displays[0]?.id ??
                        id,
                    displays: [
                        ...displays,
                        { id, show_order: true, mode: 'menu', categories: [], item_ids: [], category_order: [] },
                    ],
                },
            };
        });
    }

    function removeDisplay(index: number) {
        updateDocument((current) => {
            const settings = current.display_settings;
            const displays = settings?.displays ?? [];
            const updatedDisplays = displays.filter((_, displayIndex) => displayIndex !== index);
            const selectedOrderDisplayId =
                settings?.order_display_id ?? displays.find((display) => display.id === 1)?.id ?? displays[0]?.id;
            const orderDisplayId = updatedDisplays.some((display) => display.id === selectedOrderDisplayId)
                ? selectedOrderDisplayId
                : (updatedDisplays.find((display) => display.id === 1)?.id ?? updatedDisplays[0]?.id ?? null);

            return {
                ...current,
                display_settings: {
                    ...settings,
                    displays: updatedDisplays,
                    order_display_id: orderDisplayId,
                },
            };
        });
    }

    function assignItemToDisplay(displayIndex: number, item: EditableMenuItem, assigned: boolean) {
        updateDocument((current) => {
            const displays = current.display_settings?.displays ?? [];
            const display = displays[displayIndex];
            if (!display) return current;

            const selectedIds =
                display.item_ids ??
                Object.values(current.items ?? {})
                    .filter((menuItem) => display.categories?.includes(menuItem.category))
                    .map((menuItem) => menuItem.id);
            const nextIds = new Set(selectedIds);
            if (assigned) nextIds.add(item.id);
            else nextIds.delete(item.id);

            return {
                ...current,
                display_settings: {
                    ...current.display_settings,
                    displays: displays.map((currentDisplay, index) =>
                        index === displayIndex
                            ? { ...currentDisplay, categories: [], item_ids: [...nextIds] }
                            : currentDisplay,
                    ),
                },
            };
        });
    }

    function renameTopping(oldName: string, newName: string) {
        updateDocument((current) => {
            const toppings = current.toppings ?? [];
            const modifierAliases = { ...current.modifier_aliases };
            const aliases = modifierAliases[oldName];
            delete modifierAliases[oldName];
            if (newName) modifierAliases[newName] = aliases ?? [];
            return {
                ...current,
                toppings: toppings.map((topping) => (topping === oldName ? newName : topping)),
                modifier_aliases: modifierAliases,
            };
        });
    }

    function removeTopping(name: string) {
        updateDocument((current) => {
            const modifierAliases = { ...current.modifier_aliases };
            delete modifierAliases[name];
            return {
                ...current,
                toppings: (current.toppings ?? []).filter((topping) => topping !== name),
                modifier_aliases: modifierAliases,
            };
        });
    }

    function assignCustomizationGroupToItem(itemKey: string, groupId: string, assigned: boolean) {
        const current = parseDocument(form.data.document);
        const item = current?.items?.[itemKey];
        if (!current?.items || !item) return;

        const groupIds = new Set(item.customization_group_ids ?? []);
        if (assigned) groupIds.add(groupId);
        else groupIds.delete(groupId);
        current.items[itemKey] = { ...item, customization_group_ids: [...groupIds] };
        form.setData('document', JSON.stringify(current, null, 2));
    }

    function addCustomizationGroup() {
        updateDocument((current) => {
            const groups = current.customization_groups ?? {};
            const baseId = `group-${Date.now()}`;
            let groupId = baseId;
            let suffix = 2;
            while (Object.hasOwn(groups, groupId)) {
                groupId = `${baseId}-${suffix}`;
                suffix += 1;
            }

            return {
                ...current,
                customization_groups: {
                    ...groups,
                    [groupId]: {
                        name: 'New choice group',
                        required: false,
                        min_selections: 0,
                        max_selections: 1,
                        options: [
                            {
                                name: 'New choice',
                                aliases: [],
                                price_delta_cents: 0,
                                allow_multiple: false,
                                min_quantity: 0,
                                max_quantity: 1,
                            },
                        ],
                    },
                },
            };
        });
    }

    function updateCustomizationGroup(groupId: string, group: CustomizationGroup) {
        updateDocument((current) => ({
            ...current,
            customization_groups: {
                ...current.customization_groups,
                [groupId]: group,
            },
        }));
    }

    function removeCustomizationGroup(groupId: string) {
        updateDocument((current) => {
            const customizationGroups = { ...current.customization_groups };
            delete customizationGroups[groupId];
            const items = Object.fromEntries(
                Object.entries(current.items ?? {}).map(([itemKey, item]) => [
                    itemKey,
                    {
                        ...item,
                        customization_group_ids: (item.customization_group_ids ?? []).filter((id) => id !== groupId),
                    },
                ]),
            );

            return { ...current, customization_groups: customizationGroups, items };
        });
        if (customizationGroupFilter === groupId) setCustomizationGroupFilter('');
    }

    function updateSpeechReplacement(
        field: 'speech_replacements' | 'speech_phrase_replacements',
        index: number,
        patch: Partial<SpeechReplacement>,
    ) {
        updateDocument((current) => ({
            ...current,
            [field]: (current[field] ?? []).map((replacement, replacementIndex) =>
                replacementIndex === index ? { ...replacement, ...patch } : replacement,
            ),
        }));
    }

    function addSpeechReplacement(field: 'speech_replacements' | 'speech_phrase_replacements') {
        updateDocument((current) => ({
            ...current,
            [field]: [...(current[field] ?? []), { heard_phrase: '', replacement_phrase: '' }],
        }));
    }

    function removeSpeechReplacement(field: 'speech_replacements' | 'speech_phrase_replacements', index: number) {
        updateDocument((current) => ({
            ...current,
            [field]: (current[field] ?? []).filter((_, replacementIndex) => replacementIndex !== index),
        }));
    }

    function updateTestPhrase(index: number, patch: Partial<MenuTestPhrase>) {
        updateDocument((current) => ({
            ...current,
            test_phrases: (current.test_phrases ?? []).map((phrase, phraseIndex) =>
                phraseIndex === index ? { ...phrase, ...patch } : phrase,
            ),
        }));
    }

    function addTestPhrase() {
        updateDocument((current) => ({
            ...current,
            test_phrases: [
                ...(current.test_phrases ?? []),
                {
                    phrase: '',
                    expected_action: 'add',
                    expected_quantity: 1,
                    expected_add: [],
                    expected_remove: [],
                },
            ],
        }));
    }

    function removeTestPhrase(index: number) {
        updateDocument((current) => ({
            ...current,
            test_phrases: (current.test_phrases ?? []).filter((_, phraseIndex) => phraseIndex !== index),
        }));
    }

    function updateMenuSettings(patch: Partial<MenuSettings>) {
        updateDocument((current) => ({
            ...current,
            menu_settings: {
                active: true,
                primary_color: '#C2410C',
                accent_color: '#FFEDD5',
                background_color: '#FAFAFA',
                surface_color: '#FFFFFF',
                category_text_color: '#18181B',
                item_name_text_color: '#18181B',
                item_label_background_color: '#000000',
                item_label_background_mode: 'color',
                display_item_number: true,
                layout: 'classic',
                item_columns: 3,
                speech_display_scale: 'medium',
                customization_group_font_scale: 'small',
                order_panel_font: defaultMenuFontId,
                other_panel_font: defaultMenuFontId,
                ...current.menu_settings,
                ...patch,
            },
        }));
    }

    function updateSource(field: MenuSourceField, value: string) {
        updateDocument((current) => ({
            ...current,
            source: { ...current.source, [field]: value },
        }));
    }

    return (
        <main className="mx-auto min-h-screen max-w-screen-2xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">
                        Menu editor · {restaurant.name}
                    </p>
                    <h1 className="mt-2 text-3xl font-bold">{menu.name}</h1>
                    <p className="mt-1 text-sm text-zinc-600">/{menu.slug}</p>
                </div>
                <Link
                    href={`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus`}
                    className="font-semibold text-orange-800 underline"
                >
                    Back to menus
                </Link>
            </header>

            <nav aria-label="Menu page links" className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                <h2 className="text-lg font-bold">Menu links</h2>
                <div className="mt-3 flex flex-wrap gap-x-6 gap-y-2 text-sm">
                    <Link
                        href={`${menuPath}/categories`}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="font-semibold text-orange-800 underline"
                    >
                        Standalone category display
                    </Link>
                    {voiceServicesEnabled && (
                        <Link
                            href={`${menuPath}/speakorder`}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="font-semibold text-orange-800 underline"
                        >
                            Speech ordering page
                        </Link>
                    )}
                    <Link
                        href={menuPath}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="font-semibold text-orange-800 underline"
                    >
                        Screen 1 (
                        {menuDisplays.find((display) => display.id === 1)?.show_order === false
                            ? 'display-only'
                            : 'clickable'}
                        {orderDisplayId === 1 ? ' · order' : ''})
                    </Link>
                    {categoricalDisplay && (
                        <Link
                            href={screenUrl(categoricalDisplay.id)}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="font-semibold text-orange-800 underline"
                        >
                            Categorical screen (Screen {categoricalDisplay.id})
                        </Link>
                    )}
                    {secondaryDisplays.map((display) => (
                        <Link
                            key={display.id}
                            href={screenUrl(display.id)}
                            target="_blank"
                            rel="noopener noreferrer"
                            className="font-semibold text-orange-800 underline"
                        >
                            Screen {display.id} ({display.show_order ? 'clickable' : 'display-only'}
                            {orderDisplayId === display.id ? ' · order' : ''})
                        </Link>
                    ))}
                </div>
            </nav>

            <form onSubmit={submit} className="space-y-6">
                {!parsedDocument && (
                    <p role="alert" className="rounded-lg border border-red-300 bg-red-50 p-4 text-sm text-red-800">
                        This menu contains data the form editor could not read. No changes can be saved until the menu
                        data is corrected.
                    </p>
                )}

                <div
                    role="tablist"
                    aria-label="Menu editor sections"
                    className="flex flex-wrap gap-2 rounded-xl border border-orange-200 bg-orange-50 p-2"
                >
                    {menuEditorTabs.map((tab, index) => (
                        <button
                            key={tab.id}
                            type="button"
                            id={`menu-tab-${tab.id}`}
                            role="tab"
                            aria-controls={`menu-panel-${tab.id}`}
                            aria-selected={activeTab === tab.id}
                            tabIndex={activeTab === tab.id ? 0 : -1}
                            onClick={() => setActiveTab(tab.id)}
                            onKeyDown={(event) => handleTabKeyDown(event, index)}
                            className={`min-h-11 rounded-lg border px-4 font-semibold ${
                                activeTab === tab.id
                                    ? 'border-orange-700 bg-orange-700 text-white'
                                    : 'border-transparent bg-white text-zinc-700 hover:border-orange-300 hover:bg-orange-100'
                            }`}
                        >
                            {tab.label}
                        </button>
                    ))}
                </div>

                <div
                    id="menu-panel-details"
                    role="tabpanel"
                    aria-labelledby="menu-tab-details"
                    tabIndex={0}
                    hidden={activeTab !== 'details'}
                    className="space-y-6"
                >
                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <h2 className="text-xl font-bold">Restaurant and menu details</h2>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            <label className="text-sm font-medium">
                                Restaurant name
                                <BufferedInput
                                    value={parsedDocument?.restaurant_name ?? ''}
                                    onCommit={(value) =>
                                        updateDocument((current) => ({ ...current, restaurant_name: value }))
                                    }
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Restaurant URL slug
                                <input
                                    value={parsedDocument?.restaurant_slug ?? restaurant.slug}
                                    readOnly
                                    aria-describedby="restaurant-slug-help"
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 bg-zinc-100 px-3 text-zinc-600"
                                />
                                <span
                                    id="restaurant-slug-help"
                                    className="mt-1 block text-xs font-normal text-zinc-600"
                                >
                                    The restaurant slug is fixed because it identifies this restaurant's admin URL.
                                </span>
                            </label>
                            <label className="text-sm font-medium">
                                Menu name
                                <BufferedInput
                                    value={parsedDocument?.menu_name ?? ''}
                                    onCommit={(value) =>
                                        updateDocument((current) => ({ ...current, menu_name: value }))
                                    }
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Menu URL slug
                                <BufferedInput
                                    value={parsedDocument?.menu_slug ?? ''}
                                    onCommit={(value) =>
                                        updateDocument((current) => ({ ...current, menu_slug: value }))
                                    }
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Tax rate
                                <BufferedInput
                                    type="number"
                                    min="0"
                                    max="1"
                                    step="0.0001"
                                    value={String(parsedDocument?.tax_rate ?? 0)}
                                    onCommit={(value) =>
                                        updateDocument((current) => ({ ...current, tax_rate: Number(value) }))
                                    }
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                                <span className="mt-1 block text-xs font-normal text-zinc-600">
                                    Enter a decimal rate: 8.25% is 0.0825.
                                </span>
                            </label>
                        </div>
                    </section>

                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <div className="flex flex-wrap items-start justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-bold">Menu appearance and availability</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Control whether this menu is active and customize its display colors and layout.
                                </p>
                            </div>
                            <label className="flex items-center gap-2 text-sm font-medium">
                                <input
                                    type="checkbox"
                                    checked={parsedDocument?.menu_settings?.active ?? false}
                                    onChange={(event) => updateMenuSettings({ active: event.target.checked })}
                                    className="size-4 accent-orange-700"
                                />
                                Menu is active
                            </label>
                        </div>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                            {(
                                [
                                    ['primary_color', 'Primary color'],
                                    ['accent_color', 'Accent color'],
                                    ['background_color', 'Background color'],
                                    ['surface_color', 'Surface color'],
                                    ['category_text_color', 'Category text color'],
                                    ['item_name_text_color', 'Item name text color'],
                                    ['item_label_background_color', 'Item number and price background color'],
                                ] as const
                            ).map(([field, label]) => (
                                <div key={field} className="text-sm font-medium">
                                    <div className="flex min-h-5 items-center justify-between gap-3">
                                        <label htmlFor={`menu-setting-${field}`}>{label}</label>
                                        {field === 'item_label_background_color' && (
                                            <label className="inline-flex shrink-0 items-center gap-2 font-normal">
                                                <input
                                                    type="checkbox"
                                                    checked={
                                                        parsedDocument?.menu_settings?.item_label_background_mode ===
                                                        'overlay'
                                                    }
                                                    onChange={(event) =>
                                                        updateMenuSettings({
                                                            item_label_background_mode: event.target.checked
                                                                ? 'overlay'
                                                                : 'color',
                                                        })
                                                    }
                                                    className="size-4 accent-orange-700"
                                                />
                                                Overlay
                                            </label>
                                        )}
                                    </div>
                                    <input
                                        id={`menu-setting-${field}`}
                                        type="color"
                                        value={
                                            parsedDocument?.menu_settings?.[field] ??
                                            (field === 'item_label_background_color' ? '#000000' : '#18181B')
                                        }
                                        onChange={(event) => updateMenuSettings({ [field]: event.target.value })}
                                        className="mt-1 h-11 w-full rounded-md border border-zinc-300 p-1"
                                    />
                                    {field === 'item_label_background_color' && (
                                        <>
                                            <span className="mt-1 block text-xs font-normal text-zinc-600">
                                                Used at 60% opacity on tiles with Image as Background when Overlay is
                                                off. Overlay uses the white text treatment of the item name.
                                            </span>
                                            <label className="mt-2 flex items-center gap-2 text-sm font-medium">
                                                <input
                                                    type="checkbox"
                                                    checked={parsedDocument?.menu_settings?.display_item_number ?? true}
                                                    onChange={(event) =>
                                                        updateMenuSettings({
                                                            display_item_number: event.target.checked,
                                                        })
                                                    }
                                                    className="size-4 accent-orange-700"
                                                />
                                                Display Menu Item #
                                            </label>
                                        </>
                                    )}
                                </div>
                            ))}
                            <label className="text-sm font-medium">
                                Layout
                                <select
                                    value={parsedDocument?.menu_settings?.layout ?? 'classic'}
                                    onChange={(event) => updateMenuSettings({ layout: event.target.value })}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                >
                                    {Array.from(
                                        new Set([
                                            'classic',
                                            'compact',
                                            'cards',
                                            parsedDocument?.menu_settings?.layout ?? 'classic',
                                        ]),
                                    ).map((layout) => (
                                        <option key={layout} value={layout}>
                                            {layout}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label className="text-sm font-medium">
                                Item columns
                                <select
                                    value={parsedDocument?.menu_settings?.item_columns ?? menuItemColumnOptions[1]}
                                    onChange={(event) =>
                                        updateMenuSettings({ item_columns: Number(event.target.value) })
                                    }
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                >
                                    {menuItemColumnOptions.map((columns) => (
                                        <option key={columns} value={columns}>
                                            {columns} columns
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label className="text-sm font-medium">
                                Menu text and tile size
                                <select
                                    value={normalizeSpeechDisplayScale(
                                        parsedDocument?.menu_settings?.speech_display_scale,
                                    )}
                                    onChange={(event) => {
                                        const scale = speechDisplayScaleOptions.find(
                                            (option) => option === event.target.value,
                                        );
                                        if (scale) updateMenuSettings({ speech_display_scale: scale });
                                    }}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                >
                                    <option value="x-small">X-Small (fit more)</option>
                                    <option value="small">Small</option>
                                    <option value="medium">Medium</option>
                                    <option value="large">Large</option>
                                    <option value="x-large">X-Large</option>
                                </select>
                                <span className="mt-1 block text-xs font-normal text-zinc-600">
                                    Changes menu text and tile padding on speech and clickable pages.
                                </span>
                            </label>
                            <label className="text-sm font-medium">
                                Customization group font size
                                <select
                                    value={parsedDocument?.menu_settings?.customization_group_font_scale ?? 'small'}
                                    onChange={(event) => {
                                        const scale = customizationGroupFontScaleOptions.find(
                                            (option) => option === event.target.value,
                                        );
                                        if (scale) updateMenuSettings({ customization_group_font_scale: scale });
                                    }}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                >
                                    {customizationGroupFontScaleOptions.map((scale) => (
                                        <option key={scale} value={scale}>
                                            {scale === 'x-small'
                                                ? 'X-Small'
                                                : scale === 'x-large'
                                                  ? 'X-Large'
                                                  : scale.charAt(0).toUpperCase() + scale.slice(1)}
                                        </option>
                                    ))}
                                </select>
                                <span className="mt-1 block text-xs font-normal text-zinc-600">
                                    Controls customization group names and choices in the item popup.
                                </span>
                            </label>
                            {(
                                [
                                    ['order_panel_font', 'Order panel font'],
                                    ['other_panel_font', 'All other panels font'],
                                ] as const
                            ).map(([field, label]) => (
                                <label key={field} className="text-sm font-medium">
                                    {label}
                                    <select
                                        value={parsedDocument?.menu_settings?.[field] ?? defaultMenuFontId}
                                        onChange={(event) =>
                                            updateMenuSettings({ [field]: Number(event.currentTarget.value) })
                                        }
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    >
                                        <option value={defaultMenuFontId}>Current app font (Instrument Sans)</option>
                                        {menuFontGroups.map((group) => (
                                            <optgroup key={group.label} label={group.label}>
                                                {group.options.map((font) => (
                                                    <option key={font.id} value={font.id}>
                                                        {font.label}
                                                    </option>
                                                ))}
                                            </optgroup>
                                        ))}
                                    </select>
                                    <span className="mt-1 block text-xs font-normal text-zinc-600">
                                        System fonts depend on the device; selected web fonts load from Google Fonts.
                                    </span>
                                </label>
                            ))}
                        </div>
                    </section>

                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <h2 className="text-xl font-bold">Source and reference details</h2>
                        <p className="mt-1 text-sm text-zinc-600">
                            Keep source links, dates, and notes with this menu for administrative reference.
                        </p>
                        <div className="mt-4 grid gap-4 sm:grid-cols-2">
                            <label className="text-sm font-medium">
                                Source menu image URL
                                <BufferedInput
                                    type="url"
                                    value={parsedDocument?.source?.menu_image_url ?? ''}
                                    onCommit={(value) => updateSource('menu_image_url', value)}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Source menu image date
                                <BufferedInput
                                    type="date"
                                    value={parsedDocument?.source?.menu_image_date ?? ''}
                                    onCommit={(value) => updateSource('menu_image_date', value)}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Online menu URL
                                <BufferedInput
                                    type="url"
                                    value={parsedDocument?.source?.burger_menu_url ?? ''}
                                    onCommit={(value) => updateSource('burger_menu_url', value)}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium">
                                Prices last checked
                                <BufferedInput
                                    type="date"
                                    value={parsedDocument?.source?.burger_prices_checked_date ?? ''}
                                    onCommit={(value) => updateSource('burger_prices_checked_date', value)}
                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                />
                            </label>
                            <label className="text-sm font-medium sm:col-span-2">
                                Source notes
                                <BufferedTextarea
                                    rows={4}
                                    value={parsedDocument?.source?.notes ?? ''}
                                    onCommit={(value) => updateSource('notes', value)}
                                    className="mt-1 w-full rounded-md border border-zinc-300 px-3 py-2"
                                />
                            </label>
                        </div>
                    </section>
                </div>

                <div
                    id="menu-panel-items"
                    role="tabpanel"
                    aria-labelledby="menu-tab-items"
                    tabIndex={0}
                    hidden={activeTab !== 'items'}
                    className="space-y-6"
                >
                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <div className="flex flex-wrap items-start justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-bold">Menu items</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Edit item details, availability, aliases, toppings, and item-specific choices using
                                    the controls below.
                                </p>
                            </div>
                            <div className="flex flex-wrap items-end gap-3">
                                <div>
                                    <button
                                        type="button"
                                        onClick={setAllMenuImagesAsBackgrounds}
                                        disabled={!parsedDocument || menuPhotoCount === 0}
                                        className="min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800 disabled:opacity-50"
                                    >
                                        Set all as Image As Background
                                    </button>
                                    <p className="mt-1 text-xs text-zinc-600">
                                        Applies to all {menuPhotoCount} items with an uploaded image in {menu.name}
                                        only, regardless of search or category filters. Save the menu to keep this
                                        change.
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    onClick={openNewItemModal}
                                    disabled={!parsedDocument}
                                    className="min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800 disabled:opacity-50"
                                >
                                    Add item
                                </button>
                            </div>
                        </div>
                        {itemEntries.length === 0 ? (
                            <p className="mt-4 rounded-lg bg-orange-50 p-4 text-sm text-zinc-700">
                                No menu items are configured yet. Add an item above to get started.
                            </p>
                        ) : (
                            <>
                                <div className="mt-4 grid gap-3 md:grid-cols-[minmax(0,1fr)_minmax(14rem,0.4fr)]">
                                    <label className="text-sm font-medium">
                                        Search menu items
                                        <DebouncedInput
                                            type="search"
                                            value={itemSearch}
                                            onValueChange={setItemSearch}
                                            placeholder="Name, category, type, or ID"
                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                        />
                                    </label>
                                    <label className="text-sm font-medium">
                                        Filter by category
                                        <select
                                            value={itemCategoryFilter}
                                            onChange={(event) => setItemCategoryFilter(event.target.value)}
                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 bg-white px-3"
                                        >
                                            <option value="">All categories ({itemEntries.length})</option>
                                            {itemCategories.map((category) => (
                                                <option key={category} value={category}>
                                                    {category}
                                                </option>
                                            ))}
                                        </select>
                                    </label>
                                </div>
                                <div className="mt-3 flex flex-wrap items-center justify-between gap-3">
                                    <p role="status" aria-live="polite" className="text-sm text-zinc-600">
                                        Showing {filteredItemEntries.length} of {itemEntries.length} menu items
                                    </p>
                                    {(itemSearch || itemCategoryFilter) && (
                                        <button
                                            type="button"
                                            onClick={() => {
                                                setItemSearch('');
                                                setItemCategoryFilter('');
                                            }}
                                            className="text-sm font-semibold text-orange-800 underline"
                                        >
                                            Clear filters
                                        </button>
                                    )}
                                </div>
                                {filteredItemEntries.length === 0 ? (
                                    <p className="mt-4 rounded-lg bg-orange-50 p-4 text-sm text-zinc-700">
                                        No menu items match these filters.
                                    </p>
                                ) : (
                                    <div className="mt-4 space-y-4">
                                        {filteredItemEntries.map(([itemKey, item]) => (
                                            <article key={itemKey} className="rounded-xl border border-zinc-200 p-4">
                                                <div className="mb-4 flex flex-wrap items-center justify-between gap-3">
                                                    <h3 className="font-semibold">
                                                        {item.name || 'Unnamed item'}{' '}
                                                        <span className="font-normal text-zinc-500">#{itemKey}</span>
                                                    </h3>
                                                    <button
                                                        type="button"
                                                        onClick={() => removeItem(itemKey)}
                                                        className="text-sm font-semibold text-red-700 underline"
                                                    >
                                                        Remove item
                                                    </button>
                                                </div>
                                                <div className="mb-4 flex flex-wrap items-center gap-4">
                                                    {item.image_filename && (
                                                        <img
                                                            src={menuItemImageUrl(restaurant.slug, item.image_filename)}
                                                            alt={`${item.name} menu item`}
                                                            className="size-24 rounded-lg border border-zinc-200 object-cover"
                                                        />
                                                    )}
                                                    <label className="text-sm font-medium">
                                                        Menu item picture (640 × 640)
                                                        <input
                                                            type="file"
                                                            accept="image/*"
                                                            disabled={uploadingImageItemId !== null || item.id <= 0}
                                                            onClick={(event) => {
                                                                event.currentTarget.value = '';
                                                            }}
                                                            onChange={(event) => {
                                                                const image = event.currentTarget.files?.[0];
                                                                if (image) uploadItemImage(itemKey, item.id, image);
                                                            }}
                                                            className="mt-1 block max-w-full text-sm"
                                                        />
                                                    </label>
                                                    {uploadingImageItemId === item.id && (
                                                        <span role="status" className="text-sm text-zinc-600">
                                                            Uploading and resizing…
                                                        </span>
                                                    )}
                                                    {item.id <= 0 && (
                                                        <p className="text-sm text-zinc-600">
                                                            Save this menu item before uploading a picture.
                                                        </p>
                                                    )}
                                                    {imageUploadError?.itemId === item.id && (
                                                        <p role="alert" className="text-sm text-red-700">
                                                            {imageUploadError.message}
                                                        </p>
                                                    )}
                                                </div>
                                                <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                                    <label className="text-sm font-medium">
                                                        Item ID (managed)
                                                        <input
                                                            value={item.id}
                                                            readOnly
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 bg-zinc-100 px-3 text-zinc-600"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Name
                                                        <BufferedInput
                                                            value={item.name ?? ''}
                                                            onCommit={(value) => updateItem(itemKey, 'name', value)}
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Order in category
                                                        <BufferedInput
                                                            type="number"
                                                            min="1"
                                                            step="1"
                                                            value={
                                                                item.order_in_group == null
                                                                    ? ''
                                                                    : String(item.order_in_group)
                                                            }
                                                            onCommit={(value) => {
                                                                if (value.trim() === '') {
                                                                    updateItem(itemKey, 'order_in_group', null);
                                                                    return;
                                                                }
                                                                const order = Number(value);
                                                                if (Number.isSafeInteger(order) && order >= 1) {
                                                                    updateItem(itemKey, 'order_in_group', order);
                                                                }
                                                            }}
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                        <span className="mt-1 block font-normal text-zinc-600">
                                                            Lower numbers appear first. Leave blank for the existing
                                                            alphabetical order.
                                                        </span>
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Type
                                                        <BufferedInput
                                                            value={item.type ?? ''}
                                                            onCommit={(value) => updateItem(itemKey, 'type', value)}
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Category
                                                        <BufferedInput
                                                            value={item.category ?? ''}
                                                            onCommit={(value) =>
                                                                commitCategory(itemKey, item.category, value)
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Price
                                                        <BufferedInput
                                                            type="number"
                                                            min="0"
                                                            max="999999.99"
                                                            step="0.01"
                                                            value={String(item.price ?? 0)}
                                                            onCommit={(value) =>
                                                                updateItem(itemKey, 'price', Number(value))
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Size
                                                        <BufferedInput
                                                            value={item.size ?? ''}
                                                            onCommit={(value) =>
                                                                updateItem(itemKey, 'size', value || null)
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium">
                                                        Image display size
                                                        <select
                                                            value={item.image_display_size ?? 'off'}
                                                            onChange={(event) =>
                                                                updateItem(
                                                                    itemKey,
                                                                    'image_display_size',
                                                                    event.target.value,
                                                                )
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        >
                                                            <option value="off">Off</option>
                                                            {menuItemImageDisplaySizes.slice(1).map((size) => (
                                                                <option key={size} value={size}>
                                                                    {size.replace('px', ' px')}
                                                                </option>
                                                            ))}
                                                        </select>
                                                        <span className="mt-1 block font-normal text-zinc-600">
                                                            Off hides the image. Uploading an image selects 64 px when
                                                            no display size has been set. When used as a background, the
                                                            image fills the tile regardless of this size.
                                                        </span>
                                                    </label>
                                                    <label className="flex items-start gap-2 text-sm font-medium">
                                                        <input
                                                            type="checkbox"
                                                            checked={item.image_as_background ?? false}
                                                            onChange={(event) =>
                                                                updateItem(
                                                                    itemKey,
                                                                    'image_as_background',
                                                                    event.target.checked,
                                                                )
                                                            }
                                                            className="mt-1 size-4 accent-orange-700"
                                                        />
                                                        <span>
                                                            Image as Background
                                                            <span className="mt-1 block font-normal text-zinc-600">
                                                                In the category browser, show the uploaded image behind
                                                                the item text when its display size is not Off.
                                                            </span>
                                                        </span>
                                                    </label>
                                                    <label className="flex items-center gap-2 pt-6 text-sm font-medium">
                                                        <input
                                                            type="checkbox"
                                                            checked={item.active !== false}
                                                            onChange={(event) =>
                                                                updateItem(itemKey, 'active', event.target.checked)
                                                            }
                                                            className="size-4 accent-orange-700"
                                                        />
                                                        Available on this menu
                                                    </label>
                                                    <label className="text-sm font-medium sm:col-span-2 lg:col-span-3">
                                                        Description
                                                        <BufferedTextarea
                                                            rows={2}
                                                            value={item.description ?? ''}
                                                            onCommit={(value) =>
                                                                updateItem(itemKey, 'description', value || null)
                                                            }
                                                            className="mt-1 w-full rounded-md border border-zinc-300 px-3 py-2"
                                                        />
                                                    </label>
                                                    <label className="text-sm font-medium sm:col-span-2">
                                                        Default toppings (comma separated)
                                                        <BufferedInput
                                                            value={(item.toppings ?? []).join(', ')}
                                                            onCommit={(value) =>
                                                                updateItem(itemKey, 'toppings', splitList(value))
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                            placeholder="Lettuce, tomato, onions"
                                                        />
                                                        <span className="mt-1 block font-normal text-zinc-600">
                                                            Included quantities are detected here. Use entries like
                                                            “Beef Patty” or “2 Beef Patties” to set the starting count.
                                                        </span>
                                                    </label>
                                                    <label className="text-sm font-medium sm:col-span-2">
                                                        Spoken item aliases (comma separated)
                                                        <BufferedInput
                                                            value={(item.aliases ?? []).join(', ')}
                                                            onCommit={(value) =>
                                                                updateItem(itemKey, 'aliases', splitList(value))
                                                            }
                                                            className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                        />
                                                    </label>
                                                </div>
                                                <fieldset className="mt-4 rounded-lg border border-zinc-200 p-4">
                                                    <legend className="px-1 font-semibold">Add-on groups</legend>
                                                    <p className="mb-3 text-sm text-zinc-600">
                                                        Select each group this item can use. Countable choices in an
                                                        assigned group appear as quantity selectors and respond to voice
                                                        commands such as “add beef patty” or “2 meatballs.”
                                                    </p>
                                                    {Object.entries(parsedDocument?.customization_groups ?? {}).length >
                                                    0 ? (
                                                        <div className="grid gap-2 sm:grid-cols-2 lg:grid-cols-3">
                                                            {Object.entries(
                                                                parsedDocument?.customization_groups ?? {},
                                                            ).map(([groupId, group]) => (
                                                                <label
                                                                    key={groupId}
                                                                    className="flex items-start gap-2 text-sm"
                                                                >
                                                                    <input
                                                                        type="checkbox"
                                                                        checked={(
                                                                            item.customization_group_ids ?? []
                                                                        ).includes(groupId)}
                                                                        onChange={(event) =>
                                                                            assignCustomizationGroupToItem(
                                                                                itemKey,
                                                                                groupId,
                                                                                event.target.checked,
                                                                            )
                                                                        }
                                                                        className="mt-0.5 size-4 accent-orange-700"
                                                                    />
                                                                    <span>{group.name}</span>
                                                                </label>
                                                            ))}
                                                        </div>
                                                    ) : (
                                                        <p className="text-sm text-zinc-600">
                                                            No add-on groups exist yet. Create one in the Customization
                                                            groups tab.
                                                        </p>
                                                    )}
                                                </fieldset>
                                            </article>
                                        ))}
                                    </div>
                                )}
                            </>
                        )}
                    </section>
                </div>

                <div
                    id="menu-panel-screens"
                    role="tabpanel"
                    aria-labelledby="menu-tab-screens"
                    tabIndex={0}
                    hidden={activeTab !== 'screens'}
                    className="min-w-0 space-y-6"
                >
                    <section className="min-w-0 rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <div className="flex flex-wrap items-start justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-bold">Screen assignments</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Configure up to ten screens, choose which menu items appear on each, and select
                                    which screen shows the order. Clickable screens can still add items without showing
                                    the order panel.
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={addDisplay}
                                disabled={
                                    !parsedDocument ||
                                    (parsedDocument.display_settings?.displays.length ?? 0) >= MAX_MENU_DISPLAYS
                                }
                                className="min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800 disabled:opacity-50"
                            >
                                Add screen
                            </button>
                        </div>
                        <div className="mt-4 flex flex-wrap items-end gap-3">
                            {menuDisplays.length > 0 && (
                                <>
                                    <label className="block min-w-48 text-sm font-medium">
                                        Rotate screens every (seconds)
                                        <input
                                            type="number"
                                            min={rotationIntervalSecondsMin}
                                            max={rotationIntervalSecondsMax}
                                            step="1"
                                            value={
                                                parsedDocument?.display_settings?.rotation_interval_seconds ??
                                                defaultRotationIntervalSeconds
                                            }
                                            onChange={(event) => updateRotationInterval(Number(event.target.value))}
                                            disabled={!parsedDocument}
                                            className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 bg-white px-3 text-sm disabled:bg-zinc-100"
                                        />
                                    </label>
                                    <div className="max-w-sm">
                                        <label className="flex min-h-10 items-center gap-2 text-sm font-medium">
                                            <input
                                                type="checkbox"
                                                checked={parsedDocument?.display_settings?.rotation_show_order ?? true}
                                                onChange={(event) => updateRotationOrderPanel(event.target.checked)}
                                                disabled={!parsedDocument}
                                                className="size-4 accent-orange-700"
                                            />
                                            Show order panel on rotation page
                                        </label>
                                        <p className="text-xs text-zinc-600">
                                            Turn this off for a display-only rotation with no ordering or voice
                                            controls.
                                        </p>
                                    </div>
                                    <p className="max-w-xl pb-2 text-sm text-zinc-600">
                                        The rotation page cycles assigned screens in numerical order.
                                    </p>
                                    <Link
                                        href={`/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}/rotate`}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="pb-2 text-sm font-semibold text-orange-800 underline"
                                    >
                                        Open rotation page
                                    </Link>
                                </>
                            )}
                            <label className="block min-w-56 text-sm font-medium">
                                Show order on
                                <select
                                    value={orderDisplayId ?? ''}
                                    onChange={(event) => {
                                        const displayId = Number(event.target.value);
                                        if (Number.isInteger(displayId) && displayId > 0) {
                                            updateOrderDisplay(displayId);
                                        }
                                    }}
                                    disabled={menuDisplays.length === 0 || categoricalDisplay !== undefined}
                                    className="mt-1 min-h-10 w-full rounded-md border border-zinc-300 bg-white px-3 text-sm disabled:bg-zinc-100"
                                >
                                    {menuDisplays.length === 0 ? (
                                        <option value="">No screens configured</option>
                                    ) : (
                                        menuDisplays.map((display) => (
                                            <option key={display.id} value={display.id}>
                                                {display.mode === 'categorical'
                                                    ? 'Categorical'
                                                    : `Screen ${display.id}`}{' '}
                                                ({display.show_order ? 'clickable' : 'display-only'})
                                            </option>
                                        ))
                                    )}
                                </select>
                            </label>
                            <p className="max-w-xl pb-2 text-sm text-zinc-600">
                                {categoricalDisplay
                                    ? 'The Categorical screen always shows the order and is selected as the order display. Change its screen layout to Menu grid to choose another order display.'
                                    : 'The selected screen shows the order panel. Other clickable screens can still add menu items without displaying the order.'}
                            </p>
                        </div>
                        {menuDisplays.length > 0 && (
                            <div
                                className="mt-4 max-w-full overflow-x-auto"
                                role={menuDisplays.length > 4 ? 'region' : undefined}
                                aria-label={menuDisplays.length > 4 ? 'Screen configuration panels' : undefined}
                                tabIndex={menuDisplays.length > 4 ? 0 : undefined}
                            >
                                <div
                                    className={`grid gap-4 ${
                                        menuDisplays.length > 4
                                            ? 'w-max grid-flow-col auto-cols-[18rem]'
                                            : 'sm:grid-cols-2 2xl:grid-cols-4'
                                    }`}
                                >
                                    {menuDisplays.map((display, displayIndex) => (
                                        <section
                                            key={display.id}
                                            className="min-w-0 rounded-xl border border-orange-200 bg-orange-50/40 p-4"
                                        >
                                            <h3 className="mb-3 font-semibold">Screen {display.id}</h3>
                                            <label className="block text-xs font-medium">
                                                Screen number
                                                <input
                                                    type="number"
                                                    min="1"
                                                    max="255"
                                                    step="1"
                                                    value={display.id}
                                                    onChange={(event) =>
                                                        updateDisplay(displayIndex, {
                                                            id: Number(event.target.value),
                                                        })
                                                    }
                                                    className="mt-1 min-h-9 w-24 rounded-md border border-zinc-300 px-2 text-sm"
                                                />
                                            </label>
                                            <Link
                                                href={screenUrl(display.id)}
                                                target="_blank"
                                                rel="noopener noreferrer"
                                                className="mt-2 block break-all text-xs font-semibold text-orange-800 underline"
                                            >
                                                {screenUrl(display.id)}
                                            </Link>
                                            <label className="mt-2 block text-xs font-medium">
                                                Screen layout
                                                <select
                                                    value={display.mode ?? 'menu'}
                                                    onChange={(event) =>
                                                        updateDisplayMode(
                                                            displayIndex,
                                                            event.target.value as 'menu' | 'categorical',
                                                        )
                                                    }
                                                    className="mt-1 min-h-9 w-full min-w-0 rounded-md border border-zinc-300 bg-white px-2 text-sm"
                                                >
                                                    <option value="menu">Menu grid</option>
                                                    <option
                                                        value="categorical"
                                                        disabled={menuDisplays.some(
                                                            (other) =>
                                                                other.id !== display.id && other.mode === 'categorical',
                                                        )}
                                                    >
                                                        Categorical
                                                    </option>
                                                </select>
                                            </label>
                                            <label className="mt-2 block text-xs font-medium">
                                                Screen type
                                                <select
                                                    value={
                                                        display.mode === 'categorical'
                                                            ? 'clickable'
                                                            : display.show_order
                                                              ? 'clickable'
                                                              : 'display-only'
                                                    }
                                                    onChange={(event) =>
                                                        updateDisplay(displayIndex, {
                                                            show_order: event.target.value === 'clickable',
                                                        })
                                                    }
                                                    disabled={display.mode === 'categorical'}
                                                    className="mt-1 min-h-9 w-full min-w-0 rounded-md border border-zinc-300 bg-white px-2 text-sm"
                                                >
                                                    <option value="clickable">Clickable</option>
                                                    <option value="display-only">Display-only</option>
                                                </select>
                                            </label>
                                            {!display.show_order && (
                                                <p className="mt-1 text-xs text-zinc-600">
                                                    Items on this screen cannot be clicked to add them to an order.
                                                </p>
                                            )}
                                            <div className="mt-2 flex flex-wrap gap-3">
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        updateDisplay(displayIndex, {
                                                            categories: [],
                                                            item_ids: itemEntries.map(([, item]) => item.id),
                                                        })
                                                    }
                                                    className="text-xs font-semibold text-orange-800 underline"
                                                >
                                                    Select all
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() =>
                                                        updateDisplay(displayIndex, {
                                                            categories: [],
                                                            item_ids: [],
                                                        })
                                                    }
                                                    className="text-xs font-semibold text-orange-800 underline"
                                                >
                                                    Clear
                                                </button>
                                                <button
                                                    type="button"
                                                    onClick={() => removeDisplay(displayIndex)}
                                                    className="text-xs font-semibold text-red-700 underline"
                                                >
                                                    Remove screen
                                                </button>
                                            </div>
                                        </section>
                                    ))}
                                </div>
                            </div>
                        )}
                        {(parsedDocument?.display_settings?.displays.length ?? 0) === 0 ? (
                            <p className="mt-4 rounded-lg bg-orange-50 p-4 text-sm text-zinc-700">
                                No screens are configured yet. Add a screen, then select the items it should display.
                            </p>
                        ) : itemEntries.length === 0 ? (
                            <p className="mt-4 rounded-lg bg-orange-50 p-4 text-sm text-zinc-700">
                                Add menu items before assigning them to screens.
                            </p>
                        ) : (
                            <>
                                <h3 className="mt-6 font-semibold">Menu Item</h3>
                                <div className="mt-4 max-w-full min-w-0 overflow-x-auto">
                                    <table className="w-full table-fixed border-collapse text-left text-sm">
                                        <thead>
                                            <tr className="border-b border-zinc-200">
                                                {menuDisplays.map((display) => (
                                                    <th
                                                        key={display.id}
                                                        scope="col"
                                                        className="px-3 py-2 text-center font-semibold"
                                                    >
                                                        Screen {display.id}
                                                    </th>
                                                ))}
                                            </tr>
                                        </thead>
                                        {itemEntries.map(([itemKey, item]) => (
                                            <tbody key={itemKey}>
                                                <tr className="border-b border-zinc-100 bg-zinc-50">
                                                    <th
                                                        scope="rowgroup"
                                                        colSpan={menuDisplays.length}
                                                        className="px-3 py-2 font-medium"
                                                    >
                                                        <span>
                                                            {item.name}
                                                            {item.size ? ` (${item.size})` : ''}
                                                        </span>
                                                        <span className="mt-1 block text-xs font-normal text-zinc-500">
                                                            {item.category}
                                                            {item.active === false ? ' · unavailable' : ''}
                                                        </span>
                                                    </th>
                                                </tr>
                                                <tr className="border-b border-zinc-100">
                                                    {(parsedDocument?.display_settings?.displays ?? []).map(
                                                        (display, displayIndex) => (
                                                            <td key={display.id} className="px-3 py-2 text-center">
                                                                <input
                                                                    type="checkbox"
                                                                    checked={displayHasItem(display, item)}
                                                                    onChange={(event) =>
                                                                        assignItemToDisplay(
                                                                            displayIndex,
                                                                            item,
                                                                            event.target.checked,
                                                                        )
                                                                    }
                                                                    aria-label={`Show ${item.name}${item.size ? ` ${item.size}` : ''} on screen ${display.id}`}
                                                                    className="size-5 accent-orange-700"
                                                                />
                                                            </td>
                                                        ),
                                                    )}
                                                </tr>
                                            </tbody>
                                        ))}
                                    </table>
                                </div>
                                <div className="mt-6 grid gap-4 xl:grid-cols-2">
                                    {(parsedDocument?.display_settings?.displays ?? []).map((display, displayIndex) => {
                                        const categories = displayCategories(display);
                                        const panelCount = displayPanelCount(
                                            display,
                                            itemEntries.map(([, item]) => item),
                                        );
                                        return (
                                            <section
                                                key={display.id}
                                                className="rounded-xl border border-orange-200 bg-orange-50/40 p-4"
                                            >
                                                <div className="flex flex-wrap items-start justify-between gap-3">
                                                    <div>
                                                        <h3 className="font-semibold">
                                                            Category order · Screen {display.id}
                                                        </h3>
                                                        <p className="mt-1 text-sm text-zinc-600">
                                                            {panelCount} item panels assigned; aim for{' '}
                                                            {recommendedMaxScreenPanels} or fewer per screen.
                                                        </p>
                                                        {panelCount > recommendedMaxScreenPanels && (
                                                            <p
                                                                role="alert"
                                                                className="mt-2 text-sm font-semibold text-amber-800"
                                                            >
                                                                This screen exceeds the recommended capacity. Split its
                                                                item assignments across additional screens.
                                                            </p>
                                                        )}
                                                        <p className="mt-1 text-sm text-zinc-600">
                                                            Move categories up or down to override alphabetical order
                                                            for this screen. Speech and clickable pages use the same
                                                            order.
                                                        </p>
                                                    </div>
                                                    <button
                                                        type="button"
                                                        disabled={!display.category_order?.length}
                                                        onClick={() => resetCategoryOrder(displayIndex)}
                                                        className="text-sm font-semibold text-orange-800 underline disabled:opacity-50"
                                                    >
                                                        Reset to alphabetical
                                                    </button>
                                                </div>
                                                {categories.length === 0 ? (
                                                    <p className="mt-3 text-sm text-zinc-600">
                                                        Assign menu items to this screen to set its category order.
                                                    </p>
                                                ) : (
                                                    <ol className="mt-3 space-y-2">
                                                        {categories.map((category, categoryIndex) => (
                                                            <li
                                                                key={category}
                                                                className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-zinc-200 bg-white p-3"
                                                            >
                                                                <span className="font-medium">
                                                                    {categoryIndex + 1}. {menuSectionTitle(category)}
                                                                </span>
                                                                <div className="flex gap-2">
                                                                    <button
                                                                        type="button"
                                                                        disabled={categoryIndex === 0}
                                                                        onClick={() =>
                                                                            moveCategory(
                                                                                displayIndex,
                                                                                categoryIndex,
                                                                                -1,
                                                                            )
                                                                        }
                                                                        aria-label={`Move ${menuSectionTitle(category)} up on screen ${display.id}`}
                                                                        className="min-h-9 rounded-md border border-zinc-300 px-3 text-sm font-semibold disabled:opacity-50"
                                                                    >
                                                                        Move up
                                                                    </button>
                                                                    <button
                                                                        type="button"
                                                                        disabled={
                                                                            categoryIndex === categories.length - 1
                                                                        }
                                                                        onClick={() =>
                                                                            moveCategory(displayIndex, categoryIndex, 1)
                                                                        }
                                                                        aria-label={`Move ${menuSectionTitle(category)} down on screen ${display.id}`}
                                                                        className="min-h-9 rounded-md border border-zinc-300 px-3 text-sm font-semibold disabled:opacity-50"
                                                                    >
                                                                        Move down
                                                                    </button>
                                                                </div>
                                                            </li>
                                                        ))}
                                                    </ol>
                                                )}
                                            </section>
                                        );
                                    })}
                                </div>
                            </>
                        )}
                    </section>
                </div>

                <div
                    id="menu-panel-customization-groups"
                    role="tabpanel"
                    aria-labelledby="menu-tab-customization-groups"
                    tabIndex={0}
                    hidden={activeTab !== 'customization-groups'}
                    className="space-y-6"
                >
                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <div className="flex flex-wrap items-start justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-bold">Reusable customization groups</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Create add-on groups once, then attach any number of groups to individual items in
                                    the Menu items tab.
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={addCustomizationGroup}
                                disabled={!parsedDocument}
                                className="min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800 disabled:opacity-50"
                            >
                                Add customization group
                            </button>
                        </div>
                        <label className="mt-4 block max-w-sm text-sm font-medium">
                            Filter customization groups
                            <select
                                value={customizationGroupFilter}
                                onChange={(event) => setCustomizationGroupFilter(event.target.value)}
                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 bg-white px-3"
                            >
                                <option value="">All customization groups ({customizationGroupEntries.length})</option>
                                {customizationGroupEntries.map(([groupId, group]) => (
                                    <option key={groupId} value={groupId}>
                                        {group.name || 'Unnamed customization group'}
                                    </option>
                                ))}
                            </select>
                        </label>
                        {customizationGroupEntries.length > 0 ? (
                            <div className="mt-4 space-y-4">
                                {filteredCustomizationGroupEntries.map(([groupId, group]) => (
                                    <details key={groupId} open className="rounded-xl border border-zinc-200 p-4">
                                        <summary className="cursor-pointer font-semibold">
                                            {group.name || 'Unnamed customization group'}
                                        </summary>
                                        <div className="mt-4">
                                            <CustomizationGroupsEditor
                                                groups={[group]}
                                                hideAddGroup
                                                onChange={(groups) => {
                                                    const updatedGroup = groups[0];
                                                    if (updatedGroup) updateCustomizationGroup(groupId, updatedGroup);
                                                    else removeCustomizationGroup(groupId);
                                                }}
                                            />
                                        </div>
                                    </details>
                                ))}
                            </div>
                        ) : (
                            <p className="mt-4 text-sm text-zinc-600">
                                No customization groups yet. Add one here, then select it on each menu item where it
                                should be available.
                            </p>
                        )}
                    </section>
                </div>

                <div
                    id="menu-panel-customizations"
                    role="tabpanel"
                    aria-labelledby="menu-tab-customizations"
                    tabIndex={0}
                    hidden={activeTab !== 'customizations'}
                    className="space-y-6"
                >
                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <h2 className="text-xl font-bold">Speech recognition corrections</h2>
                        <p className="mt-1 text-sm text-zinc-600">
                            Replace common transcription mistakes or complete phrases with the wording the order parser
                            understands.
                        </p>
                        <div className="mt-4 space-y-6">
                            {(
                                [
                                    ['speech_replacements', 'Word and phrase corrections'],
                                    ['speech_phrase_replacements', 'Complete phrase corrections'],
                                ] as const
                            ).map(([field, label]) => (
                                <div key={field} className="rounded-xl border border-zinc-200 p-4">
                                    <div className="flex flex-wrap items-center justify-between gap-3">
                                        <h3 className="font-semibold">{label}</h3>
                                        <button
                                            type="button"
                                            onClick={() => addSpeechReplacement(field)}
                                            className="text-sm font-semibold text-orange-800 underline"
                                        >
                                            Add correction
                                        </button>
                                    </div>
                                    <div className="mt-3 space-y-3">
                                        {(parsedDocument?.[field] ?? []).map((replacement, index) => (
                                            <div
                                                key={`${field}-${index}`}
                                                className="grid gap-3 sm:grid-cols-[1fr_1fr_auto]"
                                            >
                                                <label className="text-sm font-medium">
                                                    Heard phrase
                                                    <BufferedInput
                                                        value={replacement.heard_phrase}
                                                        onCommit={(value) =>
                                                            updateSpeechReplacement(field, index, {
                                                                heard_phrase: value,
                                                            })
                                                        }
                                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                    />
                                                </label>
                                                <label className="text-sm font-medium">
                                                    Replace with
                                                    <BufferedInput
                                                        value={replacement.replacement_phrase}
                                                        onCommit={(value) =>
                                                            updateSpeechReplacement(field, index, {
                                                                replacement_phrase: value,
                                                            })
                                                        }
                                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                    />
                                                </label>
                                                <button
                                                    type="button"
                                                    onClick={() => removeSpeechReplacement(field, index)}
                                                    className="self-end min-h-11 text-sm font-semibold text-red-700 underline"
                                                >
                                                    Remove
                                                </button>
                                            </div>
                                        ))}
                                    </div>
                                </div>
                            ))}
                        </div>
                    </section>

                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <h2 className="text-xl font-bold">Condiments and toppings</h2>
                        <p className="mt-1 text-sm text-zinc-600">
                            Add menu-wide modifiers customers can request on items, such as ketchup, ranch, extra
                            cheese, or pizza toppings. Use aliases for alternate spoken names.
                        </p>
                        <div className="mt-4 space-y-3">
                            {(Array.isArray(parsedDocument?.toppings) ? parsedDocument.toppings : []).map(
                                (topping, index) => (
                                    <div key={`${topping}-${index}`} className="grid gap-3 sm:grid-cols-2">
                                        <label className="text-sm font-medium">
                                            Condiment or topping
                                            <BufferedInput
                                                value={topping}
                                                onCommit={(value) => renameTopping(topping, value)}
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                        <div className="flex items-end gap-3">
                                            <label className="flex-1 text-sm font-medium">
                                                Spoken aliases
                                                <BufferedInput
                                                    value={(parsedDocument?.modifier_aliases?.[topping] ?? []).join(
                                                        ', ',
                                                    )}
                                                    onCommit={(value) =>
                                                        updateDocument((current) => ({
                                                            ...current,
                                                            modifier_aliases: {
                                                                ...current.modifier_aliases,
                                                                [topping]: splitList(value),
                                                            },
                                                        }))
                                                    }
                                                    className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                                />
                                            </label>
                                            <button
                                                type="button"
                                                onClick={() => removeTopping(topping)}
                                                className="min-h-11 text-sm font-semibold text-red-700 underline"
                                            >
                                                Remove
                                            </button>
                                        </div>
                                    </div>
                                ),
                            )}
                        </div>
                        <button
                            type="button"
                            onClick={() => {
                                const current = parseDocument(form.data.document);
                                if (!current) return;
                                const toppings = [...(current.toppings ?? [])];
                                let name = 'New topping';
                                let suffix = 2;
                                while (toppings.includes(name)) {
                                    name = `New topping ${suffix}`;
                                    suffix += 1;
                                }
                                toppings.push(name);
                                form.setData(
                                    'document',
                                    JSON.stringify(
                                        {
                                            ...current,
                                            toppings,
                                            modifier_aliases: { ...current.modifier_aliases, [name]: [] },
                                        },
                                        null,
                                        2,
                                    ),
                                );
                            }}
                            disabled={!parsedDocument}
                            className="mt-4 min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800 disabled:opacity-50"
                        >
                            Add condiment or topping
                        </button>
                    </section>
                </div>

                <div
                    id="menu-panel-test-phrases"
                    role="tabpanel"
                    aria-labelledby="menu-tab-test-phrases"
                    tabIndex={0}
                    hidden={activeTab !== 'test-phrases'}
                    className="space-y-6"
                >
                    <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                        <div className="flex flex-wrap items-start justify-between gap-4">
                            <div>
                                <h2 className="text-xl font-bold">Voice test phrases</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Maintain example spoken orders and the result the parser should produce.
                                </p>
                            </div>
                            <button
                                type="button"
                                onClick={addTestPhrase}
                                className="min-h-11 rounded-md border border-orange-700 px-4 font-semibold text-orange-800"
                            >
                                Add test phrase
                            </button>
                        </div>
                        <div className="mt-4 space-y-4">
                            {(parsedDocument?.test_phrases ?? []).map((phrase, index) => (
                                <article key={`test-phrase-${index}`} className="rounded-xl border border-zinc-200 p-4">
                                    <div className="flex flex-wrap items-start justify-between gap-3">
                                        <h3 className="font-semibold">Test phrase {index + 1}</h3>
                                        <button
                                            type="button"
                                            onClick={() => removeTestPhrase(index)}
                                            className="text-sm font-semibold text-red-700 underline"
                                        >
                                            Remove phrase
                                        </button>
                                    </div>
                                    <div className="mt-3 grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                                        <label className="text-sm font-medium sm:col-span-2 lg:col-span-3">
                                            Spoken phrase
                                            <BufferedInput
                                                value={phrase.phrase}
                                                onCommit={(value) => updateTestPhrase(index, { phrase: value })}
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                        <label className="text-sm font-medium">
                                            Expected action
                                            <select
                                                value={phrase.expected_action ?? 'add'}
                                                onChange={(event) =>
                                                    updateTestPhrase(index, { expected_action: event.target.value })
                                                }
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            >
                                                {testActions.map((action) => (
                                                    <option key={action} value={action}>
                                                        {action}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                        <label className="text-sm font-medium">
                                            Expected item
                                            <select
                                                value={phrase.expected_item_id ?? ''}
                                                onChange={(event) => {
                                                    const itemId = event.target.value
                                                        ? Number(event.target.value)
                                                        : undefined;
                                                    const selectedItem = itemEntries.find(
                                                        ([, candidate]) => candidate.id === itemId,
                                                    )?.[1];
                                                    updateTestPhrase(index, {
                                                        expected_item_id: itemId,
                                                        expected_item_name: selectedItem?.name ?? '',
                                                    });
                                                }}
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            >
                                                <option value="">No specific item</option>
                                                {phrase.expected_item_id !== undefined &&
                                                    !itemEntries.some(
                                                        ([, item]) => item.id === phrase.expected_item_id,
                                                    ) && (
                                                        <option value={phrase.expected_item_id}>
                                                            {phrase.expected_item_name ||
                                                                `Item #${phrase.expected_item_id}`}
                                                        </option>
                                                    )}
                                                {itemEntries.map(([itemKey, item]) => (
                                                    <option key={itemKey} value={item.id}>
                                                        {item.name}
                                                        {item.size ? ` (${item.size})` : ''}
                                                    </option>
                                                ))}
                                            </select>
                                        </label>
                                        <label className="text-sm font-medium">
                                            Expected item name
                                            <BufferedInput
                                                value={phrase.expected_item_name ?? ''}
                                                onCommit={(value) =>
                                                    updateTestPhrase(index, { expected_item_name: value })
                                                }
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                        <label className="text-sm font-medium">
                                            Expected quantity
                                            <BufferedInput
                                                type="number"
                                                min="0"
                                                step="1"
                                                value={String(phrase.expected_quantity ?? '')}
                                                onCommit={(value) =>
                                                    updateTestPhrase(index, {
                                                        expected_quantity: value ? Number(value) : undefined,
                                                    })
                                                }
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                        <label className="text-sm font-medium sm:col-span-2">
                                            Expected additions (comma separated)
                                            <BufferedInput
                                                value={(phrase.expected_add ?? []).join(', ')}
                                                onCommit={(value) =>
                                                    updateTestPhrase(index, {
                                                        expected_add: splitList(value),
                                                    })
                                                }
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                        <label className="text-sm font-medium sm:col-span-2">
                                            Expected removals (comma separated)
                                            <BufferedInput
                                                value={(phrase.expected_remove ?? []).join(', ')}
                                                onCommit={(value) =>
                                                    updateTestPhrase(index, {
                                                        expected_remove: splitList(value),
                                                    })
                                                }
                                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                            />
                                        </label>
                                    </div>
                                </article>
                            ))}
                        </div>
                    </section>
                </div>

                <div className="flex flex-wrap items-center gap-4">
                    {Object.entries(form.errors).map(([field, message]) => (
                        <p key={field} className="w-full text-sm text-red-700">
                            {field}: {message}
                        </p>
                    ))}
                    <button
                        type="submit"
                        disabled={form.processing || !parsedDocument}
                        className="min-h-11 rounded-md bg-orange-700 px-5 font-semibold text-white disabled:opacity-50"
                    >
                        {form.processing ? 'Saving…' : 'Save menu'}
                    </button>
                    <span className="text-sm text-zinc-600">Changes are saved to the menu and database.</span>
                </div>
                {newItemDraft && (
                    <div
                        className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4"
                        onMouseDown={(event) => {
                            if (event.target === event.currentTarget) {
                                setNewItemDraft(null);
                                setNewItemError(null);
                            }
                        }}
                        onKeyDown={(event) => {
                            if (event.key === 'Escape') {
                                event.preventDefault();
                                setNewItemDraft(null);
                                setNewItemError(null);
                            }
                        }}
                    >
                        <section
                            role="dialog"
                            aria-modal="true"
                            aria-labelledby="new-menu-item-title"
                            className="max-h-[90dvh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-orange-200 bg-white p-5 shadow-xl"
                        >
                            <div className="flex items-start justify-between gap-4">
                                <div>
                                    <h2 id="new-menu-item-title" className="text-xl font-bold">
                                        Add menu item
                                    </h2>
                                    <p className="mt-1 text-sm text-zinc-600">
                                        Save the item to this menu draft, then use Save menu to persist your changes.
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    aria-label="Close add menu item dialog"
                                    onClick={() => {
                                        setNewItemDraft(null);
                                        setNewItemError(null);
                                    }}
                                    className="min-h-11 rounded-md border border-zinc-300 px-3 font-semibold"
                                >
                                    Close
                                </button>
                            </div>
                            {newItemError && (
                                <p role="alert" className="mt-4 rounded-lg bg-red-50 p-3 text-sm text-red-800">
                                    {newItemError}
                                </p>
                            )}
                            <div className="mt-4 grid gap-4 sm:grid-cols-2">
                                <label className="text-sm font-medium">
                                    Name
                                    <BufferedInput
                                        autoFocus
                                        required
                                        value={newItemDraft.name}
                                        onCommit={(value) => updateNewItemDraft({ name: value })}
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    />
                                </label>
                                <label className="text-sm font-medium">
                                    Type
                                    <BufferedInput
                                        required
                                        value={newItemDraft.type}
                                        onCommit={(value) => updateNewItemDraft({ type: value })}
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    />
                                </label>
                                <label className="text-sm font-medium">
                                    Category
                                    <BufferedInput
                                        required
                                        list="menu-item-category-options"
                                        value={newItemDraft.category}
                                        onCommit={(value) => updateNewItemDraft({ category: value })}
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    />
                                    <datalist id="menu-item-category-options">
                                        {itemCategories.map((category) => (
                                            <option key={category} value={category} />
                                        ))}
                                    </datalist>
                                </label>
                                <label className="text-sm font-medium">
                                    Price
                                    <BufferedInput
                                        type="number"
                                        required
                                        min="0"
                                        max="999999.99"
                                        step="0.01"
                                        value={newItemDraft.price}
                                        onCommit={(value) => updateNewItemDraft({ price: value })}
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    />
                                </label>
                                <label className="text-sm font-medium">
                                    Size (optional)
                                    <BufferedInput
                                        value={newItemDraft.size}
                                        onCommit={(value) => updateNewItemDraft({ size: value })}
                                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                    />
                                </label>
                                <label className="text-sm font-medium sm:col-span-2">
                                    Description (optional)
                                    <BufferedTextarea
                                        rows={3}
                                        value={newItemDraft.description}
                                        onCommit={(value) => updateNewItemDraft({ description: value })}
                                        className="mt-1 w-full rounded-md border border-zinc-300 px-3 py-2"
                                    />
                                </label>
                            </div>
                            <div className="mt-6 flex flex-wrap justify-end gap-3">
                                <button
                                    type="button"
                                    onClick={() => {
                                        setNewItemDraft(null);
                                        setNewItemError(null);
                                    }}
                                    className="min-h-11 rounded-md border border-zinc-300 px-4 font-semibold"
                                >
                                    Cancel
                                </button>
                                <button
                                    type="button"
                                    onClick={saveNewItem}
                                    className="min-h-11 rounded-md bg-orange-700 px-4 font-semibold text-white"
                                >
                                    Save item
                                </button>
                            </div>
                        </section>
                    </div>
                )}
            </form>
        </main>
    );
}
