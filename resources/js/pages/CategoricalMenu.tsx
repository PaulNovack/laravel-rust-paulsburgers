import { Link } from '@inertiajs/react';
import { useState } from 'react';

import { compareMenuText, compareOrderInGroup, moveNoneOptionsLast } from '../menuSections';
import { menuDisplaySizing, type MenuDisplayScale } from '../menuDisplaySizing';
import {
    defaultCustomizationQuantities,
    isQuantityOption,
    matchCustomizationOption,
    normalizeCustomizationName,
    parseCustomizationQuantityText,
    quantityMaximum,
    quantityMinimum,
    type CustomizationQuantities,
} from '../customizationQuantities';

interface MenuItem {
    id: number;
    item_number: number;
    order_in_group: number | null;
    name: string;
    category: string;
    description: string | null;
    size: string | null;
    image_filename: string | null;
    image_display_size: string;
    price: string | number;
    toppings: string[];
    customization_groups: CustomizationGroup[] | null;
}

interface CustomizationGroup {
    name: string;
    required: boolean;
    min_selections: number;
    max_selections: number | null;
    options: CustomizationOption[];
}

interface CustomizationOption {
    name: string;
    aliases?: string[];
    price_delta_cents: number;
    allow_multiple?: boolean;
    min_quantity?: number;
    max_quantity?: number;
}

interface OrderLine {
    item_id: number;
    name: string;
    size: string | null;
    quantity: number;
    price: string | number;
    add: string[];
    remove: string[];
    customization_quantities?: CustomizationQuantities;
    patty_count?: number | null;
}

interface Props {
    restaurant: {
        name: string;
        slug: string;
    };
    menu: {
        name: string;
        slug: string;
        primary_color: string;
        accent_color: string;
        background_color: string;
        surface_color: string;
        item_columns: number;
        speech_display_scale: MenuDisplayScale;
    };
    menuItems: MenuItem[];
    orderItems: OrderLine[];
    taxRate: number;
}

interface OrderResponse {
    action: string;
    items: OrderLine[];
    orderId?: number;
    customizationItemId?: number;
    missingCustomizationGroups?: string[];
}

export default function CategoricalMenu({ restaurant, menu, menuItems, orderItems: initialOrder, taxRate }: Props) {
    const menuPath = `/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}`;
    const displaySizing = menuDisplaySizing[menu.speech_display_scale];
    const categories = [...new Set(menuItems.map((item) => item.category).filter(Boolean))].sort(compareMenuText);
    const [selectedCategory, setSelectedCategory] = useState(categories[0] ?? '');
    const [orderItems, setOrderItems] = useState(initialOrder);
    const [customizingItem, setCustomizingItem] = useState<MenuItem | null>(null);
    const [selections, setSelections] = useState<Record<string, string[]>>({});
    const [customizationQuantities, setCustomizationQuantities] = useState<CustomizationQuantities>({});
    const [headerCollapsed, setHeaderCollapsed] = useState(false);
    const [busy, setBusy] = useState(false);
    const [notice, setNotice] = useState('');
    const [error, setError] = useState('');

    const visibleItems = menuItems
        .filter((item) => item.category === selectedCategory)
        .sort(
            (left, right) =>
                compareOrderInGroup(left.order_in_group, right.order_in_group) ||
                compareMenuText(left.name, right.name) ||
                compareMenuText(left.size ?? '', right.size ?? ''),
        );
    const subtotal = orderItems.reduce((sum, line) => sum + Number(line.price) * line.quantity, 0);
    const validCustomization =
        customizingItem?.customization_groups?.every((group, index) => {
            const defaults = defaultCustomizationQuantities(
                customizingItem.toppings,
                customizingItem.customization_groups ?? [],
            );
            const count = group.options.filter((option) =>
                isQuantityOption(option)
                    ? (customizationQuantities[option.name] ?? defaults[option.name] ?? quantityMinimum(option)) > 0
                    : (selections[String(index)]?.includes(option.name) ?? false),
            ).length;
            const minimum = group.required ? Math.max(group.min_selections, 1) : group.min_selections;
            return count >= minimum && (group.max_selections === null || count <= group.max_selections);
        }) ?? true;
    const defaultCustomizations = customizingItem ? defaultCustomizationSelections(customizingItem) : {};

    function chooseItem(item: MenuItem) {
        if (item.customization_groups?.length) {
            setSelections(defaultCustomizationSelections(item));
            setCustomizationQuantities(defaultCustomizationQuantities(item.toppings, item.customization_groups));
            setCustomizingItem(item);
            return;
        }

        void addItem(item, [], [], {});
    }

    function toggleOption(groupIndex: number, group: CustomizationGroup, optionName: string) {
        setSelections((current) => {
            const key = String(groupIndex);
            const selected = current[key] ?? [];
            const defaults = defaultCustomizationQuantities(
                customizingItem?.toppings ?? [],
                customizingItem?.customization_groups ?? [],
            );
            const quantitySelected = group.options.filter(
                (option) =>
                    isQuantityOption(option) &&
                    (customizationQuantities[option.name] ?? defaults[option.name] ?? quantityMinimum(option)) > 0,
            ).length;
            const next = selected.includes(optionName)
                ? selected.filter((name) => name !== optionName)
                : group.max_selections === 1
                  ? quantitySelected > 0
                      ? selected
                      : [optionName]
                  : group.max_selections !== null && selected.length + quantitySelected >= group.max_selections
                    ? selected
                    : [...selected, optionName];
            return { ...current, [key]: next };
        });
    }

    function saveCustomization() {
        if (!customizingItem || !validCustomization) return;
        const changes = customizationSelectionChanges(customizingItem, selections);
        void addItem(customizingItem, changes.additions, changes.removals, customizationQuantities);
    }

    function broadcastOrderUpdated() {
        if (typeof BroadcastChannel === 'undefined') return;
        const channel = new BroadcastChannel(`burgerjoint-order:${menuPath}`);
        channel.postMessage('order-updated');
        channel.close();
    }

    async function addItem(
        item: MenuItem,
        additions: string[],
        removals: string[],
        quantities: CustomizationQuantities,
    ) {
        setBusy(true);
        setError('');
        setNotice('');
        try {
            const choices = [...additions];
            const defaults = defaultCustomizationQuantities(item.toppings, item.customization_groups ?? []);
            choices.push(
                ...(item.customization_groups ?? [])
                    .flatMap((group) => group.options)
                    .filter(isQuantityOption)
                    .flatMap((option) => {
                        const quantity = quantities[option.name] ?? defaults[option.name] ?? quantityMinimum(option);
                        return quantity === (defaults[option.name] ?? quantityMinimum(option))
                            ? []
                            : [`${quantity} ${option.name}`];
                    }),
            );
            const modifiers = [
                choices.length ? `with ${choices.join(' and ')}` : '',
                removals.length ? `without ${removals.join(' and ')}` : '',
            ].filter(Boolean);
            const command = `add #${item.item_number}${modifiers.length ? ` ${modifiers.join(' ')}` : ''}`;
            const result = await postOrder(
                `${menuPath}/order/command`,
                command,
                Boolean(item.customization_groups?.length),
            );
            if (result.action !== 'add') {
                throw new Error(
                    result.missingCustomizationGroups?.length
                        ? `Choose required options: ${result.missingCustomizationGroups.join(', ')}.`
                        : 'The item could not be added to the order.',
                );
            }

            setOrderItems(result.items);
            setNotice(`${item.name}${item.size ? ` (${item.size})` : ''} added to the order.`);
            setCustomizingItem(null);
            setSelections({});
            setCustomizationQuantities({});
            broadcastOrderUpdated();
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    async function removeOrderLine(line: OrderLine) {
        setBusy(true);
        setError('');
        setNotice('');
        try {
            const size = line.size ? ` ${line.size}` : '';
            const item = menuItems.find((menuItem) => menuItem.id === line.item_id);
            const quantityModifiers = item ? formatLineQuantityModifiers(line, item) : [];
            const quantityModifier = quantityModifiers.length ? ` with ${quantityModifiers.join(' and ')}` : '';
            const result = await postOrder(
                `${menuPath}/order/command`,
                `remove ${line.name}${size}${quantityModifier}`,
            );
            if (result.action !== 'remove') {
                throw new Error('The item could not be removed from the order.');
            }

            setOrderItems(result.items);
            setNotice(`One ${line.name}${line.size ? ` (${line.size})` : ''} removed from the order.`);
            broadcastOrderUpdated();
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    async function finalizeOrder(status: 'submitted' | 'cancelled') {
        setBusy(true);
        setError('');
        setNotice('');
        try {
            const endpoint = status === 'submitted' ? 'submit' : 'clear';
            const result = await postOrder(`${menuPath}/order/${endpoint}`);
            if (!result.orderId) {
                throw new Error(`The ${status} order did not include an order ID.`);
            }

            setOrderItems(result.items);
            setNotice(`Order #${result.orderId} was ${status} and saved to history.`);
            broadcastOrderUpdated();
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    return (
        <main className="min-h-screen bg-zinc-50 text-zinc-900">
            <header
                id="categorical-page-header"
                hidden={headerCollapsed}
                className="border-b border-orange-200 bg-white px-4 py-5"
            >
                <div className="mx-auto max-w-screen-2xl">
                    <div className="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">
                                {restaurant.name}
                            </p>
                            <h1 className="mt-1 text-3xl font-bold">{menu.name}</h1>
                        </div>
                        <Link
                            href={`${menuPath}/order`}
                            className="flex min-h-11 items-center rounded-lg bg-orange-700 px-4 py-2 font-semibold text-white"
                        >
                            Open ordering page
                        </Link>
                    </div>
                </div>
            </header>

            <div className="mx-auto grid max-w-screen-2xl gap-5 p-4 lg:grid-cols-[20rem_minmax(0,1fr)] lg:p-6">
                <nav
                    aria-label="Menu categories"
                    className="rounded-2xl border border-orange-200 bg-white p-4 lg:col-span-2"
                >
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        {categories.length === 0 ? (
                            <p className="text-sm text-zinc-600">This menu has no categories yet.</p>
                        ) : (
                            <ul className="flex flex-1 flex-wrap gap-2">
                                {categories.map((category) => (
                                    <li key={category}>
                                        <button
                                            type="button"
                                            aria-pressed={category === selectedCategory}
                                            onClick={() => setSelectedCategory(category)}
                                            className={`min-h-11 rounded-lg px-4 py-2 text-center font-semibold ${
                                                category === selectedCategory
                                                    ? 'bg-orange-700 text-white'
                                                    : 'bg-orange-50 text-orange-950 hover:bg-orange-100'
                                            }`}
                                        >
                                            {category}
                                        </button>
                                    </li>
                                ))}
                            </ul>
                        )}
                        <button
                            type="button"
                            aria-expanded={!headerCollapsed}
                            aria-controls="categorical-page-header"
                            onClick={() => setHeaderCollapsed((collapsed) => !collapsed)}
                            className="min-h-11 shrink-0 rounded-lg border border-zinc-300 px-4 py-2 font-semibold"
                        >
                            {headerCollapsed ? 'Show header' : 'Collapse header'}
                        </button>
                    </div>
                </nav>

                <aside className="rounded-2xl border border-orange-200 bg-white p-4">
                    <div className="flex flex-wrap items-center justify-between gap-3">
                        <h2 className="text-lg font-bold">Current order</h2>
                        <div className="flex flex-wrap gap-2">
                            <button
                                type="button"
                                disabled={busy || orderItems.length === 0}
                                onClick={() => void finalizeOrder('cancelled')}
                                className="min-h-11 rounded-lg border border-zinc-300 px-3 py-2 text-sm font-semibold disabled:opacity-50"
                            >
                                Cancel order
                            </button>
                            <button
                                type="button"
                                disabled={busy || orderItems.length === 0}
                                onClick={() => void finalizeOrder('submitted')}
                                className="min-h-11 rounded-lg bg-orange-700 px-3 py-2 text-sm font-semibold text-white disabled:opacity-50"
                            >
                                {busy ? 'Working…' : 'Pay Now'}
                            </button>
                        </div>
                    </div>
                    {orderItems.length === 0 ? (
                        <p className="mt-3 text-sm text-zinc-600">No items have been added yet.</p>
                    ) : (
                        <ul className="mt-3 divide-y divide-zinc-200">
                            {orderItems.map((line, index) => (
                                <li
                                    key={`${line.item_id}-${line.add.join()}-${line.remove.join()}-${JSON.stringify(line.customization_quantities ?? {})}-${line.patty_count ?? ''}-${index}`}
                                    className="flex items-start justify-between gap-3 py-3 text-sm"
                                >
                                    <div className="min-w-0">
                                        <p className="font-semibold">
                                            {line.quantity} × {line.name}
                                            {line.size ? ` (${line.size})` : ''}
                                        </p>
                                        {(formatLineQuantitySummary(line) ||
                                            line.add.length > 0 ||
                                            line.remove.length > 0) && (
                                            <p className="text-sm text-zinc-600">
                                                {formatLineQuantitySummary(line)}
                                                {formatLineQuantitySummary(line) &&
                                                    (line.add.length > 0 || line.remove.length > 0) &&
                                                    ' · '}
                                                {line.add.length > 0 && `Add: ${line.add.join(', ')}`}
                                                {line.add.length > 0 && line.remove.length > 0 && ' · '}
                                                {line.remove.length > 0 && `Without: ${line.remove.join(', ')}`}
                                            </p>
                                        )}
                                    </div>
                                    <div className="shrink-0 text-right">
                                        <p>{money(Number(line.price) * line.quantity)}</p>
                                        <button
                                            type="button"
                                            disabled={busy}
                                            onClick={() => void removeOrderLine(line)}
                                            className="min-h-11 text-sm text-red-700 underline disabled:opacity-50"
                                        >
                                            Remove one
                                        </button>
                                    </div>
                                </li>
                            ))}
                        </ul>
                    )}
                    <dl className="mt-3 space-y-1 border-t border-zinc-200 pt-3 text-sm">
                        <div className="flex justify-between">
                            <dt>Subtotal</dt>
                            <dd>{money(subtotal)}</dd>
                        </div>
                        <div className="flex justify-between">
                            <dt>Total with tax</dt>
                            <dd>{money(subtotal * (1 + taxRate))}</dd>
                        </div>
                    </dl>
                </aside>

                <section aria-labelledby="selected-category" className="min-w-0">
                    <h2 id="selected-category" className={`mb-4 font-bold ${displaySizing.categoryHeading}`}>
                        {selectedCategory || 'Menu items'}
                    </h2>
                    {visibleItems.length === 0 ? (
                        <p className="rounded-2xl border border-orange-200 bg-white p-5 text-zinc-600">
                            No items in this category.
                        </p>
                    ) : (
                        <ul className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
                            {visibleItems.map((item) => {
                                const imageItem =
                                    item.image_filename && item.image_display_size !== 'off'
                                        ? item
                                        : item.size
                                          ? menuItems.find(
                                                (candidate) =>
                                                    candidate.category === item.category &&
                                                    candidate.name === item.name &&
                                                    candidate.image_filename &&
                                                    candidate.image_display_size !== 'off',
                                            )
                                          : undefined;

                                return (
                                    <li
                                        key={item.id}
                                        className={`flex flex-col rounded-2xl border border-orange-200 bg-white ${displaySizing.tilePadding} shadow-sm`}
                                    >
                                        {imageItem?.image_filename && (
                                            <img
                                                src={`/storage/restaurants/${encodeURIComponent(restaurant.slug)}/menu-items/${encodeURIComponent(imageItem.image_filename)}`}
                                                alt={item.name}
                                                loading="lazy"
                                                decoding="async"
                                                style={{
                                                    width: imageItem.image_display_size,
                                                    height: imageItem.image_display_size,
                                                }}
                                                className="mb-3 max-w-full self-center rounded-xl object-cover"
                                            />
                                        )}
                                        <h3 className={`${displaySizing.itemName} font-bold`}>
                                            {item.name}
                                            {item.size ? ` (${item.size})` : ''}
                                        </h3>
                                        {item.description && (
                                            <p className={`mt-2 text-zinc-600 ${displaySizing.itemDetails}`}>
                                                {item.description}
                                            </p>
                                        )}
                                        <div className="mt-auto flex items-center justify-between gap-3 pt-4">
                                            <span className={`font-semibold ${displaySizing.itemOptions}`}>
                                                {money(Number(item.price))}
                                            </span>
                                            <button
                                                type="button"
                                                disabled={busy}
                                                onClick={() => chooseItem(item)}
                                                className={`min-h-11 rounded-lg bg-orange-700 px-4 py-2 font-semibold text-white disabled:opacity-50 ${displaySizing.itemOptions}`}
                                            >
                                                {item.customization_groups?.length ? 'Customize' : 'Add'}
                                            </button>
                                        </div>
                                    </li>
                                );
                            })}
                        </ul>
                    )}
                </section>
            </div>

            <div className="mx-auto max-w-screen-2xl px-4 pb-6" aria-live="polite">
                {notice && <p className="rounded-lg bg-emerald-50 p-3 text-emerald-800">{notice}</p>}
                {error && (
                    <p role="alert" className="rounded-lg bg-red-50 p-3 text-red-800">
                        {error}
                    </p>
                )}
            </div>

            {customizingItem && (
                <div className="fixed inset-0 z-50 grid place-items-center bg-black/50 p-4">
                    <section
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="categorical-customization-title"
                        className="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-2xl bg-white p-6 shadow-2xl"
                    >
                        <h2 id="categorical-customization-title" className="text-2xl font-bold">
                            Customize {customizingItem.name}
                        </h2>
                        <p className="mt-1 text-sm text-zinc-600">
                            Included options are preselected. Set quantities for countable options; prices adjust from
                            the included amount.
                        </p>
                        <div className="mt-5 space-y-5">
                            {(customizingItem.customization_groups ?? []).map((group, groupIndex) => (
                                <fieldset key={`${group.name}-${groupIndex}`}>
                                    <legend className="font-semibold">
                                        {group.name}
                                        {group.required ? ' (required)' : ''}
                                    </legend>
                                    <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                        {moveNoneOptionsLast(group.options).map((option) => {
                                            if (isQuantityOption(option)) {
                                                const defaults = defaultCustomizationQuantities(
                                                    customizingItem.toppings,
                                                    customizingItem.customization_groups ?? [],
                                                );
                                                const minimum = quantityMinimum(option);
                                                const maximum = Math.max(minimum, quantityMaximum(option));
                                                const baseQuantity = defaults[option.name] ?? minimum;
                                                const selectedQuantity =
                                                    customizationQuantities[option.name] ?? baseQuantity;
                                                const priceChange =
                                                    (selectedQuantity - baseQuantity) * option.price_delta_cents;
                                                return (
                                                    <div
                                                        key={option.name}
                                                        className="flex min-h-11 items-center gap-3 rounded-lg border border-zinc-200 px-3 py-2"
                                                    >
                                                        <label
                                                            htmlFor={`categorical-quantity-${groupIndex}-${normalizeCustomizationName(option.name).replace(/\s+/g, '-')}`}
                                                            className="flex-1 font-medium"
                                                        >
                                                            {option.name}
                                                        </label>
                                                        <select
                                                            id={`categorical-quantity-${groupIndex}-${normalizeCustomizationName(option.name).replace(/\s+/g, '-')}`}
                                                            aria-label={`${option.name} quantity`}
                                                            value={selectedQuantity}
                                                            onChange={(event) =>
                                                                setCustomizationQuantities((current) => ({
                                                                    ...current,
                                                                    [option.name]: Number(event.currentTarget.value),
                                                                }))
                                                            }
                                                            className="min-h-9 rounded-md border bg-white px-2"
                                                        >
                                                            {Array.from(
                                                                { length: maximum - minimum + 1 },
                                                                (_, index) => minimum + index,
                                                            ).map((count) => (
                                                                <option key={count} value={count}>
                                                                    {count}
                                                                </option>
                                                            ))}
                                                        </select>
                                                        <span className="text-sm text-zinc-600">
                                                            {priceChange === 0
                                                                ? selectedQuantity === baseQuantity
                                                                    ? 'Included'
                                                                    : 'No price change'
                                                                : `${priceChange > 0 ? '+' : '-'}${money(Math.abs(priceChange) / 100)}`}
                                                        </span>
                                                    </div>
                                                );
                                            }
                                            const selected =
                                                selections[String(groupIndex)]?.includes(option.name) ?? false;
                                            const included =
                                                defaultCustomizations[String(groupIndex)]?.includes(option.name) ??
                                                false;
                                            return (
                                                <label
                                                    key={option.name}
                                                    className="flex min-h-11 items-center gap-3 rounded-lg border border-zinc-200 px-3 py-2"
                                                >
                                                    <input
                                                        type={group.max_selections === 1 ? 'radio' : 'checkbox'}
                                                        name={`category-option-${groupIndex}`}
                                                        checked={selected}
                                                        onChange={() => toggleOption(groupIndex, group, option.name)}
                                                    />
                                                    <span>
                                                        {option.name}
                                                        {included
                                                            ? ' (Included)'
                                                            : option.price_delta_cents
                                                              ? ` (+${money(option.price_delta_cents / 100)})`
                                                              : ''}
                                                    </span>
                                                </label>
                                            );
                                        })}
                                    </div>
                                </fieldset>
                            ))}
                        </div>
                        <div className="mt-6 flex flex-wrap justify-end gap-3">
                            <button
                                type="button"
                                disabled={busy}
                                onClick={() => {
                                    setCustomizingItem(null);
                                    setSelections({});
                                    setCustomizationQuantities({});
                                }}
                                className="min-h-11 rounded-lg border border-zinc-300 px-4 py-2 font-semibold"
                            >
                                Cancel
                            </button>
                            <button
                                type="button"
                                disabled={busy || !validCustomization}
                                onClick={saveCustomization}
                                className="min-h-11 rounded-lg bg-orange-700 px-4 py-2 font-semibold text-white disabled:opacity-50"
                            >
                                {busy ? 'Adding…' : 'Add to order'}
                            </button>
                        </div>
                    </section>
                </div>
            )}
        </main>
    );
}

function defaultCustomizationSelections(item: MenuItem): Record<string, string[]> {
    const groups = item.customization_groups ?? [];
    const selections = Object.fromEntries(groups.map((_, index) => [String(index), [] as string[]]));

    for (const topping of item.toppings) {
        const phrase = parseCustomizationQuantityText(topping).optionText;
        const matchedOption = matchCustomizationOption(phrase, groups);
        if (!matchedOption || isQuantityOption(matchedOption.option)) continue;

        const selected = selections[String(matchedOption.groupIndex)]!;
        if (!selected.includes(matchedOption.option.name)) selected.push(matchedOption.option.name);
    }

    return selections;
}

function customizationSelectionChanges(
    item: MenuItem,
    selections: Record<string, string[]>,
): { additions: string[]; removals: string[] } {
    const defaults = defaultCustomizationSelections(item);
    const additions: string[] = [];
    const removals: string[] = [];
    for (const [groupIndex, group] of (item.customization_groups ?? []).entries()) {
        const defaultNames = defaults[String(groupIndex)] ?? [];
        const selectedNames = selections[String(groupIndex)] ?? [];
        additions.push(
            ...group.options
                .filter(
                    (option) =>
                        !isQuantityOption(option) &&
                        selectedNames.includes(option.name) &&
                        !defaultNames.includes(option.name),
                )
                .map((option) => option.name),
        );
        removals.push(...defaultNames.filter((name) => !selectedNames.includes(name)));
    }
    return { additions, removals };
}

function isBeefPattyCustomizationName(name: string): boolean {
    const words = normalizeCustomizationName(name).split(' ');
    return words.includes('beef') && words.some((word) => ['patty', 'patties', 'paddy', 'paddies'].includes(word));
}

function formatLineQuantitySummary(line: OrderLine): string {
    const quantities = Object.entries(line.customization_quantities ?? {});
    if (line.patty_count != null && !quantities.some(([name]) => isBeefPattyCustomizationName(name))) {
        quantities.push(['Beef patties', line.patty_count]);
    }
    return quantities.map(([name, count]) => `${name}: ${count}`).join(', ');
}

function formatLineQuantityModifiers(line: OrderLine, item: MenuItem): string[] {
    const defaults = defaultCustomizationQuantities(item.toppings, item.customization_groups ?? []);
    return (item.customization_groups ?? [])
        .flatMap((group) => group.options)
        .filter(isQuantityOption)
        .map((option) => {
            const legacyCount =
                isBeefPattyCustomizationName(option.name) && line.patty_count != null ? line.patty_count : undefined;
            const quantity =
                line.customization_quantities?.[option.name] ??
                legacyCount ??
                defaults[option.name] ??
                quantityMinimum(option);
            return `${quantity} ${option.name}`;
        });
}

async function postOrder(url: string, text?: string, customizationComplete = false): Promise<OrderResponse> {
    const token = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content;
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            ...(token ? { 'X-CSRF-TOKEN': token } : {}),
        },
        body: JSON.stringify({
            ...(text === undefined ? {} : { text }),
            ...(customizationComplete ? { customization_complete: true } : {}),
        }),
    });
    const payload = (await response.json()) as OrderResponse & { error?: string };
    if (!response.ok) throw new Error(payload.error ?? `Request failed (${response.status}).`);
    return payload;
}

function errorMessage(reason: unknown): string {
    return reason instanceof Error ? reason.message : String(reason);
}

function money(amount: number): string {
    return new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(amount);
}
