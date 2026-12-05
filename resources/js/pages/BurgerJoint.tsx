import { Link, router } from '@inertiajs/react';
import { type CSSProperties, useEffect, useRef, useState } from 'react';

import {
    compareMenuText,
    compareOrderInGroup,
    menuSectionKey,
    menuSectionTitle,
    moveNoneOptionsLast,
} from '../menuSections';
import type { MenuDisplayScale } from '../menuDisplaySizing';
import { menuFontStyle, useMenuGoogleFonts } from '../menuFonts';
import { customizationGroupFontScaleZoom, type CustomizationGroupFontScale } from '../customizationGroupFontScale';
import {
    defaultCustomizationQuantities,
    isQuantityOption,
    matchCustomizationOption,
    normalizeCustomizationName,
    parseCustomizationQuantityRequest,
    parseCustomizationQuantityText,
    quantityMaximum,
    quantityMinimum,
    type CustomizationQuantities,
} from '../customizationQuantities';
import { KioskFitWarning, useKioskViewport } from '../kioskViewport';
import { isNonSpeechTranscription, stripTranscriptionArtifacts, transcribeAudio } from '../voice';

interface MenuItem {
    id: number;
    item_number: number;
    order_in_group: number | null;
    name: string;
    kind: string;
    category: string;
    description: string | null;
    size: string | null;
    image_filename: string | null;
    image_display_size: string;
    image_as_background: boolean;
    price: string | number;
    toppings: string[];
    customization_groups: MenuCustomizationGroup[] | null;
}

interface MenuCustomizationGroup {
    name: string;
    required: boolean;
    min_selections: number;
    max_selections: number | null;
    read_options_aloud?: boolean;
    options: MenuCustomizationOption[];
}

interface MenuCustomizationOption {
    name: string;
    aliases: string[];
    price_delta_cents: number;
    allow_multiple?: boolean;
    min_quantity?: number;
    max_quantity?: number;
}

interface CompletePhraseCorrection {
    heardPhrase: string;
    replacementPhrase: string;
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

interface RotationDisplay {
    id: number;
    categories: string[];
    item_ids: number[] | null;
    category_order: string[];
}

interface ShoppingListLine {
    name: string;
    quantity: number;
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
        category_text_color: string;
        item_name_text_color: string;
        item_label_background_color: string;
        item_label_background_mode: 'color' | 'overlay';
        display_item_number: boolean;
        order_panel_font: number;
        other_panel_font: number;
        layout: string;
        item_columns: number;
        speech_display_scale: MenuDisplayScale;
        customization_group_font_scale: CustomizationGroupFontScale;
    };
    menuItems: MenuItem[];
    orderMenuItems: MenuItem[];
    completePhraseCorrections: CompletePhraseCorrection[];
    taxRate: number;
    orderItems: OrderLine[];
    listItems: ShoppingListLine[];
    activeTab: 'order' | 'list';
    speechOnly: boolean;
    voiceServicesEnabled: boolean;
    displayOnly: boolean;
    assignedDisplay: boolean;
    categorical: boolean;
    showOrderPanel: boolean;
    categoryOrder: string[];
    rotationMode: boolean;
    rotationDisplays: RotationDisplay[];
    rotationIntervalSeconds: number;
    voiceSilenceTimeoutMs: number;
    voiceSilencePollIntervalMs: number;
    voiceMaxSegmentDurationMs: number;
}

interface CommandResponse<T> {
    action: string;
    items: T[];
    orderId?: number;
    customizationItemId?: number;
    missingCustomizationGroups?: string[];
    error?: string;
}

type MenuLayout = 'classic' | 'compact' | 'cards';

type MenuTheme = CSSProperties & {
    '--font-sans': string;
    '--menu-primary': string;
    '--menu-accent': string;
    '--menu-background': string;
    '--menu-surface': string;
    '--menu-category-text': string;
    '--menu-item-name-text': string;
};

function menuItemImageUrl(restaurantSlug: string, filename: string) {
    return `/storage/restaurants/${encodeURIComponent(restaurantSlug)}/menu-items/${encodeURIComponent(filename)}`;
}

export default function BurgerJoint({
    restaurant,
    menu,
    menuItems,
    orderMenuItems,
    completePhraseCorrections,
    taxRate,
    orderItems: initialOrder,
    listItems: initialList,
    activeTab,
    speechOnly,
    voiceServicesEnabled,
    displayOnly,
    assignedDisplay,
    categorical,
    showOrderPanel,
    categoryOrder,
    rotationMode,
    rotationDisplays,
    rotationIntervalSeconds,
    voiceSilenceTimeoutMs,
    voiceSilencePollIntervalMs,
    voiceMaxSegmentDurationMs,
}: Props) {
    const { pageRef, hasOverflow } = useKioskViewport();
    const menuPath = `/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}`;
    useMenuGoogleFonts(menu.order_panel_font, menu.other_panel_font);
    const hasOrderPanel = speechOnly || (!rotationMode && (activeTab === 'list' ? !displayOnly : showOrderPanel));
    const usesSpeechLayout = speechOnly || rotationMode;
    const compactDisplayGrid = assignedDisplay || rotationMode;
    const itemColumns = itemColumnClass(menu.item_columns, usesSpeechLayout, compactDisplayGrid);
    const customizationGroupScale = customizationGroupFontScaleZoom[menu.customization_group_font_scale];
    const [orderItems, setOrderItems] = useState(initialOrder);
    const [listItems, setListItems] = useState(initialList);
    const [orderCommand, setOrderCommand] = useState('');
    const [listCommand, setListCommand] = useState('');
    const [heard, setHeard] = useState('');
    const [busy, setBusy] = useState(false);
    const [pageHeaderVisible, setPageHeaderVisible] = useState(!speechOnly && !displayOnly);
    const [recording, setRecording] = useState(false);
    const [error, setError] = useState('');
    const [rotationRefreshError, setRotationRefreshError] = useState('');
    const [orderNotice, setOrderNotice] = useState('');
    const [customizingItem, setCustomizingItem] = useState<MenuItem | null>(null);
    const [customizationSelections, setCustomizationSelections] = useState<Record<string, string[]>>({});
    const [customizationQuantities, setCustomizationQuantities] = useState<CustomizationQuantities>({});
    const [editingOrderLine, setEditingOrderLine] = useState<OrderLine | null>(null);
    const [otherCustomizationAdditions, setOtherCustomizationAdditions] = useState<string[]>([]);
    const [selectedCategory, setSelectedCategory] = useState('');
    const [rotationIndex, setRotationIndex] = useState(0);
    const rotationIndexRef = useRef(0);
    const rotationRefreshInProgressRef = useRef(false);
    const defaultCustomizations = customizingItem ? defaultCustomizationSelections(customizingItem) : {};
    const defaultQuantityValues = customizingItem
        ? defaultCustomizationQuantities(customizingItem.toppings, customizingItem.customization_groups ?? [])
        : {};
    const customizingItemRef = useRef<MenuItem | null>(null);
    const editingOrderLineRef = useRef<OrderLine | null>(null);
    const recorderRef = useRef<MediaRecorder | null>(null);
    const streamRef = useRef<MediaStream | null>(null);
    const audioContextRef = useRef<AudioContext | null>(null);
    const silenceMonitorRef = useRef<number | null>(null);
    const listeningRef = useRef(false);
    const listeningSessionRef = useRef(0);
    const audioSessionRef = useRef<number | null>(null);
    const orderVersionRef = useRef(0);
    const orderChannelRef = useRef<BroadcastChannel | null>(null);
    const customizationSelectionsRef = useRef<Record<string, string[]>>({});
    const customizationQuantitiesRef = useRef<CustomizationQuantities>({});
    const preservedCustomizationAdditionsRef = useRef<string[]>([]);
    const pendingCustomizationRef = useRef<{
        itemId: number;
        itemNumber: number;
        choices: string[];
        removals: string[];
    } | null>(null);

    const subtotal = orderItems.reduce((total, line) => total + Number(line.price) * line.quantity, 0);
    const tax = subtotal * taxRate;
    const total = subtotal + tax;
    const customizationIsValid =
        customizingItem?.customization_groups?.every((group, index) => {
            const count = group.options.filter((option) =>
                isQuantityOption(option)
                    ? (customizationQuantities[option.name] ??
                          defaultQuantityValues[option.name] ??
                          quantityMinimum(option)) > 0
                    : (customizationSelections[String(index)]?.includes(option.name) ?? false),
            ).length;
            const minimum = group.required ? Math.max(group.min_selections, 1) : group.min_selections;
            return count >= minimum && (group.max_selections === null || count <= group.max_selections);
        }) ?? true;
    const layout = menuLayout(menu.layout);
    const theme: MenuTheme = {
        ...menuFontStyle(menu.other_panel_font),
        '--menu-primary': safeColor(menu.primary_color, '#C2410C'),
        '--menu-accent': safeColor(menu.accent_color, '#FFEDD5'),
        '--menu-background': safeColor(menu.background_color, '#FAFAFA'),
        '--menu-surface': safeColor(menu.surface_color, '#FFFFFF'),
        '--menu-category-text': safeColor(menu.category_text_color, '#18181B'),
        '--menu-item-name-text': safeColor(menu.item_name_text_color, '#18181B'),
    };
    const rotationDisplay = rotationMode ? rotationDisplays[rotationIndex] : undefined;
    const visibleMenuItems = rotationDisplay
        ? menuItems.filter((item) =>
              rotationDisplay.item_ids !== null
                  ? rotationDisplay.item_ids.includes(item.id)
                  : rotationDisplay.categories.includes(item.category),
          )
        : menuItems;
    const activeCategoryOrder = rotationDisplay?.category_order ?? categoryOrder;
    const categoryOrderIndexes = new Map(activeCategoryOrder.map((category, index) => [category, index]));
    const menuCategories = [...new Set(visibleMenuItems.map((item) => item.category).filter(Boolean))].sort(
        (left, right) => {
            const leftIndex = categoryOrderIndexes.get(left);
            const rightIndex = categoryOrderIndexes.get(right);
            if (leftIndex !== undefined || rightIndex !== undefined) {
                if (leftIndex === undefined) return 1;
                if (rightIndex === undefined) return -1;
                if (leftIndex !== rightIndex) return leftIndex - rightIndex;
            }
            return compareMenuText(left, right);
        },
    );
    const activeCategory = menuCategories.includes(selectedCategory) ? selectedCategory : (menuCategories[0] ?? '');
    const displayedItems = categorical
        ? visibleMenuItems.filter((item) => item.category === activeCategory)
        : visibleMenuItems;
    const menuSectionKeys = [...new Set(displayedItems.map((item) => menuSectionKey(item.category, item.kind)))].sort(
        (left, right) => {
            const leftIndex = categoryOrderIndexes.get(left);
            const rightIndex = categoryOrderIndexes.get(right);
            if (leftIndex !== undefined || rightIndex !== undefined) {
                if (leftIndex === undefined) return 1;
                if (rightIndex === undefined) return -1;
                if (leftIndex !== rightIndex) return leftIndex - rightIndex;
            }
            return compareMenuText(menuSectionTitle(left), menuSectionTitle(right));
        },
    );
    const itemNumbersById = new Map(orderMenuItems.map((item) => [item.id, item.item_number]));
    const menuSections = menuSectionKeys.map((key) => ({
        key,
        title: menuSectionTitle(key),
        groups: groupMenuItems(displayedItems.filter((item) => menuSectionKey(item.category, item.kind) === key)).sort(
            (left, right) =>
                compareOrderInGroup(left.orderInGroup, right.orderInGroup) ||
                compareMenuText(left.name, right.name) ||
                compareMenuText(left.details, right.details),
        ),
    }));
    useEffect(
        () => () => {
            listeningRef.current = false;
            listeningSessionRef.current += 1;
            if (recorderRef.current) {
                recorderRef.current.onstop = null;
                recorderRef.current.ondataavailable = null;
                if (recorderRef.current.state === 'recording') recorderRef.current.stop();
            }
            stopAudioInput();
        },
        [],
    );

    useEffect(() => {
        if (!rotationMode || rotationDisplays.length === 0 || customizingItem) return;

        const timer = window.setInterval(
            () => {
                const nextIndex = (rotationIndexRef.current + 1) % rotationDisplays.length;
                rotationIndexRef.current = nextIndex;
                setRotationIndex(nextIndex);

                if (nextIndex !== 0 || rotationRefreshInProgressRef.current) return;

                rotationRefreshInProgressRef.current = true;
                setRotationRefreshError('');
                router.reload({
                    onError: () => setRotationRefreshError('The menu refresh was rejected by the server.'),
                    onHttpException: (response) =>
                        setRotationRefreshError(`The menu refresh failed with HTTP ${response.status}.`),
                    onNetworkError: (refreshError) =>
                        setRotationRefreshError(`The menu refresh failed: ${refreshError.message}`),
                    onSuccess: () => setRotationRefreshError(''),
                    onFinish: () => {
                        rotationRefreshInProgressRef.current = false;
                    },
                });
            },
            Math.max(1, rotationIntervalSeconds) * 1000,
        );

        return () => window.clearInterval(timer);
    }, [customizingItem, rotationMode, rotationDisplays.length, rotationIntervalSeconds]);

    useEffect(() => {
        setOrderItems(initialOrder);
    }, [initialOrder]);

    useEffect(() => {
        if (speechOnly && voiceServicesEnabled) void startRecording();
    }, [speechOnly, voiceServicesEnabled]);

    useEffect(() => {
        if (activeTab !== 'order') return;

        let active = true;
        let requestInFlight = false;
        let refreshAfterInFlight = false;

        async function refreshOrder() {
            if (requestInFlight) return;
            requestInFlight = true;
            const version = orderVersionRef.current;
            try {
                const result = await getJson<CommandResponse<OrderLine>>(`${menuPath}/order/state`);
                if (active && version === orderVersionRef.current) {
                    setOrderItems(result.items);
                    setError('');
                }
            } catch (reason) {
                if (active && version === orderVersionRef.current) {
                    setError(`Order sync failed: ${errorMessage(reason)}`);
                }
            } finally {
                requestInFlight = false;
                if (active && refreshAfterInFlight) {
                    refreshAfterInFlight = false;
                    void refreshOrder();
                }
            }
        }

        const channel =
            typeof BroadcastChannel === 'undefined' ? null : new BroadcastChannel(`burgerjoint-order:${menuPath}`);
        orderChannelRef.current = channel;
        if (channel) {
            channel.onmessage = () => {
                orderVersionRef.current += 1;
                if (requestInFlight) refreshAfterInFlight = true;
                else void refreshOrder();
            };
        }

        void refreshOrder();
        const interval = window.setInterval(() => void refreshOrder(), 1000);
        return () => {
            active = false;
            window.clearInterval(interval);
            channel?.close();
            if (orderChannelRef.current === channel) orderChannelRef.current = null;
        };
    }, [activeTab, menuPath]);

    async function sendOrder(
        text: string,
        speakResponse = false,
        editLine: OrderLine | null = null,
        customizationComplete = false,
    ): Promise<boolean> {
        const pendingCustomization = pendingCustomizationRef.current;
        if (
            !pendingCustomization &&
            isSubmitOrderCommand(applyCompletePhraseCorrection(text, completePhraseCorrections))
        ) {
            return submitOrder(speakResponse);
        }

        const customizationUtterance = splitCustomizationDone(text);
        if (pendingCustomization && isCustomizationCancelCommand(text)) {
            cancelCustomization();
            setError('');
            setOrderCommand('');
            if (speakResponse) await speak('Customization canceled. No changes were saved.', false);
            return false;
        }
        if (pendingCustomization && customizationUtterance.done && !customizationUtterance.choicesText) {
            return addCustomizedItem(speakResponse);
        }
        if (pendingCustomization && !text.toLowerCase().startsWith(`add #${pendingCustomization.itemNumber}`)) {
            const item =
                customizingItemRef.current ??
                orderMenuItems.find((menuItem) => menuItem.id === pendingCustomization.itemId);
            if (!item) throw new Error('The menu item for this customization could not be loaded.');
            if (!customizingItemRef.current) {
                customizingItemRef.current = item;
                setCustomizingItem(item);
            }

            const quantityRequest = parseCustomizationQuantityRequest(
                customizationUtterance.choicesText,
                item.customization_groups ?? [],
                customizationQuantitiesRef.current,
                defaultCustomizationQuantities(item.toppings, item.customization_groups ?? []),
            );
            if (quantityRequest) {
                updateCustomizationQuantity(quantityRequest.option.name, quantityRequest.quantity, item);
                setError('');
                if (customizationUtterance.done) return addCustomizedItem(speakResponse);
                const message = hasSingleCustomizationOption(item)
                    ? `${quantityRequest.option.name} set to ${quantityRequest.quantity}.`
                    : `${quantityRequest.option.name} set to ${quantityRequest.quantity}. Say more changes or say Done.`;
                if (speakResponse) await speak(message, false);
                return false;
            }
            if (
                /^(?:\d+|zero|one|two|three|four|five|six|seven|eight|nine|ten|increase|decrease|less|set)\b/i.test(
                    customizationUtterance.choicesText,
                ) ||
                /\b(?:times?|x|to)\s+(?:\d+|zero|one|two|three|four|five|six|seven|eight|nine|ten)\b/i.test(
                    customizationUtterance.choicesText,
                )
            ) {
                const message =
                    'That quantity is outside the configured range, or the option is not configured for quantity selection.';
                setError(message);
                if (speakResponse) await speak(message, false);
                return false;
            }

            const removalText = parseCustomizationRemoval(customizationUtterance.choicesText);
            if (removalText) {
                const removalResolution = matchCustomizationChoices(item, removalText);
                const removalNames = new Set(removalResolution.choices.map((choice) => choice.name));
                const nextSelections = { ...customizationSelectionsRef.current };
                let removedCount = 0;
                for (const [groupIndex] of (item.customization_groups ?? []).entries()) {
                    const key = String(groupIndex);
                    const selected = nextSelections[key] ?? [];
                    const remaining = selected.filter((name) => {
                        if (!removalNames.has(name)) return true;
                        removedCount += 1;
                        return false;
                    });
                    nextSelections[key] = remaining;
                }

                const removalTerms = splitModifierChoicePhrases(removalText).map(normalizeCustomizationSpeech);
                const remainingAdditions = preservedCustomizationAdditionsRef.current.filter((addition) => {
                    const normalized = normalizeCustomizationSpeech(addition);
                    const shouldRemove = removalTerms.some(
                        (term) =>
                            normalized === term ||
                            editDistance(normalized, term) <= customizationSpeechDistanceLimit(term.length),
                    );
                    if (shouldRemove) removedCount += 1;
                    return !shouldRemove;
                });
                preservedCustomizationAdditionsRef.current = remainingAdditions;
                setOtherCustomizationAdditions(remainingAdditions);

                if (removalResolution.ambiguous.length || removedCount === 0) {
                    applyCustomizationSelections(nextSelections, item);
                    const message = removalResolution.ambiguous.length
                        ? `I could not tell which you meant: ${removalResolution.ambiguous.map((choice) => choice.options.join(' or ')).join('; ')}.`
                        : `I couldn't find ${removalText} among this item's options.`;
                    setError(message);
                    if (speakResponse) await speak(message, false);
                    return false;
                }

                applyCustomizationSelections(nextSelections, item);
                setError('');
                if (customizationUtterance.done) return addCustomizedItem(speakResponse);
                const message = hasSingleCustomizationOption(item)
                    ? `${removalText} removed.`
                    : `${removalText} removed. Say more changes or say Done.`;
                if (speakResponse) await speak(message, false);
                return false;
            }

            const resolution = matchCustomizationChoices(item, customizationUtterance.choicesText);
            const nextSelections = { ...customizationSelectionsRef.current };
            const acceptedNames: string[] = [];
            for (const [groupIndex, group] of (item.customization_groups ?? []).entries()) {
                const key = String(groupIndex);
                const current = nextSelections[key] ?? [];
                const incoming = resolution.choices
                    .filter((choice) => choice.groupIndex === groupIndex)
                    .sort((left, right) => left.position - right.position)
                    .map((choice) => choice.name);
                if (incoming.length === 0) continue;

                const merged =
                    group.max_selections === 1
                        ? [incoming[incoming.length - 1]!]
                        : [...new Set([...current, ...incoming])];
                nextSelections[key] = group.max_selections === null ? merged : merged.slice(0, group.max_selections);
                acceptedNames.push(...nextSelections[key].filter((name) => incoming.includes(name)));
            }

            const unrecognizedAdditions = editingOrderLineRef.current
                ? splitModifierChoicePhrases(customizationUtterance.choicesText).filter((phrase) => {
                      const phraseResolution = matchCustomizationChoices(item, phrase);
                      return phraseResolution.choices.length === 0 && phraseResolution.ambiguous.length === 0;
                  })
                : [];
            if (
                resolution.choices.length === 0 &&
                resolution.ambiguous.length === 0 &&
                customizationUtterance.choicesText &&
                unrecognizedAdditions.length === 0
            ) {
                const doneHint = hasSingleCustomizationOption(item) ? '' : ' or say Done';
                const message = `I didn't recognize "${text}" as an available option. Please say the option name${doneHint}.`;
                setError(message);
                if (speakResponse) await speak(message, false);
                return false;
            }
            if (unrecognizedAdditions.length > 0) {
                const current = preservedCustomizationAdditionsRef.current;
                const newAdditions = [...new Set(unrecognizedAdditions)].filter(
                    (name) =>
                        !current.some(
                            (existing) => normalizeCustomizationSpeech(existing) === normalizeCustomizationSpeech(name),
                        ),
                );
                preservedCustomizationAdditionsRef.current = [...current, ...newAdditions];
                setOtherCustomizationAdditions(preservedCustomizationAdditionsRef.current);
                acceptedNames.push(...newAdditions);
            }

            applyCustomizationSelections(nextSelections, item);
            setError('');
            const selectedMessage = hasSingleCustomizationOption(item)
                ? acceptedNames.length
                    ? `${acceptedNames.join(', ')} selected.`
                    : 'No additional options were selected.'
                : acceptedNames.length
                  ? `${acceptedNames.join(', ')} selected. You can say more options or say Done.`
                  : 'No additional options were selected. You can say another option or say Done.';
            const ambiguityMessage = resolution.ambiguous.length
                ? ` I could not tell which you meant: ${resolution.ambiguous.map((choice) => choice.options.join(' or ')).join('; ')}.`
                : '';
            if (resolution.ambiguous.length) setError(ambiguityMessage.trim());
            const autoComplete =
                acceptedNames.length > 0 &&
                allCustomizationGroupsAtMaximum(item, nextSelections, customizationQuantitiesRef.current);
            if ((customizationUtterance.done || autoComplete) && !resolution.ambiguous.length) {
                return addCustomizedItem(speakResponse);
            }
            if (speakResponse) await speak(`${selectedMessage}${ambiguityMessage}`, false);
            return false;
        }

        if (!pendingCustomization) {
            const editTarget = parseOrderItemEditCommand(text);
            if (editTarget) {
                let currentOrderItems = orderItems;
                const version = ++orderVersionRef.current;
                try {
                    const latestOrder = await getJson<CommandResponse<OrderLine>>(`${menuPath}/order/state`);
                    if (version !== orderVersionRef.current) return false;
                    currentOrderItems = latestOrder.items;
                    setOrderItems(latestOrder.items);
                } catch (reason) {
                    const message = errorMessage(reason);
                    setError(message);
                    if (speakResponse) await speak(message, false);
                    return false;
                }

                const matchingLines = currentOrderItems.filter((line) =>
                    editTarget.kind === 'number'
                        ? itemNumbersById.get(line.item_id) === editTarget.value
                        : itemNameMatchesEditTarget(line, editTarget.value),
                );
                const editedItem = matchingLines[0]
                    ? orderMenuItems.find((menuItem) => menuItem.id === matchingLines[0]!.item_id)
                    : undefined;
                const completionInstruction =
                    editedItem && hasSingleCustomizationOption(editedItem)
                        ? ''
                        : ' Say the options you want, then say Done.';
                const message =
                    matchingLines.length === 1
                        ? `Editing ${matchingLines[0]!.name}.${completionInstruction}`
                        : matchingLines.length === 0
                          ? `There is no matching item in your order for ${editTarget.kind === 'number' ? `number ${editTarget.value}` : editTarget.value}.`
                          : `More than one item matches ${editTarget.kind === 'number' ? `number ${editTarget.value}` : editTarget.value}. Use the Edit button beside the item you want.`;
                if (matchingLines.length === 1) editOrderItem(matchingLines[0]!);
                else setError(message);
                if (speakResponse) await speak(message, false);
                return false;
            }
        }

        const version = ++orderVersionRef.current;
        const command = text;
        setBusy(true);
        setError('');
        try {
            const result = await postCommand<OrderLine>(
                `${menuPath}/order/command`,
                command,
                editLine,
                customizationComplete,
            );
            if (version !== orderVersionRef.current) return result.action !== 'noop';
            if (result.action === 'customize') {
                const item = orderMenuItems.find((menuItem) => menuItem.id === result.customizationItemId);
                if (!item) throw new Error('The requested menu item is not available on this screen.');

                if (customizingItemRef.current?.id !== item.id) customizeItem(item);
                pendingCustomizationRef.current = {
                    itemId: item.id,
                    itemNumber: item.item_number,
                    choices:
                        customizingItemRef.current?.id === item.id
                            ? (pendingCustomizationRef.current?.choices ?? [])
                            : [],
                    removals:
                        customizingItemRef.current?.id === item.id
                            ? (pendingCustomizationRef.current?.removals ?? [])
                            : [],
                };
                const completionInstruction = hasSingleCustomizationOption(item)
                    ? ''
                    : ' You can say options one at a time or all at once, then say Done.';
                const prompt = `${customizationPrompt(item, result.missingCustomizationGroups ?? [])}${completionInstruction}`;
                setError(prompt);
                if (speakResponse) await speak(prompt, false);
                return false;
            }
            if (result.action !== 'noop') orderChannelRef.current?.postMessage('order-updated');
            setOrderItems(result.items);
            if (result.action === 'clear' && result.orderId) {
                setOrderNotice(`Order #${result.orderId} was cancelled and saved to history.`);
            } else if (result.action !== 'noop') {
                setOrderNotice('');
            }
            if (result.action === 'noop') {
                const message = editLine
                    ? `I couldn't match one or more additions for ${editLine.name}. Try another option.`
                    : `I heard "${text}", but couldn't match it to a menu item. Try saying the item name or number.`;
                setError(message);
                if (speakResponse) await speak(message, false);
                return false;
            }
            setOrderCommand('');
            if (customizingItemRef.current || editingOrderLineRef.current) cancelCustomization();
            if (speakResponse) await speak(orderAcknowledgment(result.action, result.orderId), false);
            return true;
        } catch (reason) {
            const message = errorMessage(reason);
            setError(message);
            if (speakResponse) await speak(message, false);
            return false;
        } finally {
            setBusy(false);
        }
    }

    function customizeItem(item: MenuItem) {
        customizingItemRef.current = item;
        editingOrderLineRef.current = null;
        setEditingOrderLine(null);
        setCustomizingItem(item);
        applyCustomizationQuantities(defaultCustomizationQuantities(item.toppings, item.customization_groups ?? []));
        preservedCustomizationAdditionsRef.current = [];
        setOtherCustomizationAdditions([]);
        pendingCustomizationRef.current = {
            itemId: item.id,
            itemNumber: item.item_number,
            choices: [],
            removals: [],
        };
        applyCustomizationSelections(defaultCustomizationSelections(item), item);
    }

    function editOrderItem(line: OrderLine) {
        const item = orderMenuItems.find((menuItem) => menuItem.id === line.item_id);
        if (!item) return;
        const groups = item.customization_groups ?? [];
        const defaults = defaultCustomizationSelections(item);

        const selections = Object.fromEntries(
            groups.map((group, index) => {
                const defaultNames = defaults[String(index)] ?? [];
                const selectedNames = new Set(defaultNames.filter((name) => !line.remove.includes(name)));
                for (const option of group.options) {
                    if (line.add.includes(option.name) && !isQuantityOption(option)) {
                        selectedNames.add(option.name);
                    }
                }
                return [
                    String(index),
                    group.options
                        .filter((option) => !isQuantityOption(option) && selectedNames.has(option.name))
                        .map((option) => option.name),
                ];
            }),
        );
        const quantities = {
            ...defaultCustomizationQuantities(item.toppings, groups),
            ...line.customization_quantities,
        };
        for (const option of groups.flatMap((group) => group.options).filter(isQuantityOption)) {
            if (line.customization_quantities?.[option.name] !== undefined) continue;
            if (isBeefPattyCustomizationName(option.name) && line.patty_count != null) {
                quantities[option.name] = line.patty_count;
                continue;
            }
            const legacyChange =
                line.add.filter((name) => normalizeCustomizationName(name) === normalizeCustomizationName(option.name))
                    .length -
                line.remove.filter(
                    (name) => normalizeCustomizationName(name) === normalizeCustomizationName(option.name),
                ).length;
            if (legacyChange !== 0) {
                const defaultQuantity = quantities[option.name] ?? quantityMinimum(option);
                quantities[option.name] = Math.max(
                    quantityMinimum(option),
                    Math.min(quantityMaximum(option), defaultQuantity + legacyChange),
                );
            }
        }
        const groupOptionNames = new Set(groups.flatMap((group) => group.options.map((option) => option.name)));
        preservedCustomizationAdditionsRef.current = line.add.filter((name) => !groupOptionNames.has(name));
        setOtherCustomizationAdditions(preservedCustomizationAdditionsRef.current);
        customizingItemRef.current = item;
        editingOrderLineRef.current = line;
        setEditingOrderLine(line);
        setCustomizingItem(item);
        applyCustomizationQuantities(quantities);
        pendingCustomizationRef.current = {
            itemId: item.id,
            itemNumber: item.item_number,
            choices: [...preservedCustomizationAdditionsRef.current],
            removals: [],
        };
        applyCustomizationSelections(selections, item);
    }

    function applyCustomizationQuantities(quantities: CustomizationQuantities) {
        customizationQuantitiesRef.current = quantities;
        setCustomizationQuantities(quantities);
    }

    function updateCustomizationQuantity(optionName: string, quantity: number, item = customizingItemRef.current) {
        const option = item?.customization_groups
            ?.flatMap((group) => group.options)
            .find((candidate) => candidate.name === optionName && isQuantityOption(candidate));
        if (!option || quantity < quantityMinimum(option) || quantity > quantityMaximum(option)) return;
        applyCustomizationQuantities({
            ...customizationQuantitiesRef.current,
            [optionName]: quantity,
        });
    }

    function updateCustomization(groupIndex: number, optionName: string, checked: boolean) {
        const group = customizingItemRef.current?.customization_groups?.[groupIndex];
        if (!group) return;

        const key = String(groupIndex);
        const selected = customizationSelectionsRef.current[key] ?? [];
        const quantitySelected = group.options.filter(
            (option) =>
                isQuantityOption(option) &&
                (customizationQuantitiesRef.current[option.name] ??
                    defaultQuantityValues[option.name] ??
                    quantityMinimum(option)) > 0,
        ).length;
        let next: string[];
        if (group.max_selections === 1) {
            next = checked ? (quantitySelected > 0 ? selected : [optionName]) : [];
        } else if (checked) {
            next =
                group.max_selections !== null && selected.length + quantitySelected >= group.max_selections
                    ? selected
                    : [...selected, optionName];
        } else {
            next = selected.filter((name) => name !== optionName);
        }
        applyCustomizationSelections({ ...customizationSelectionsRef.current, [key]: next });
    }

    function updateOtherCustomizationAddition(name: string, checked: boolean) {
        const current = preservedCustomizationAdditionsRef.current;
        preservedCustomizationAdditionsRef.current = checked
            ? [...new Set([...current, name])]
            : current.filter((addition) => addition !== name);
        setOtherCustomizationAdditions(preservedCustomizationAdditionsRef.current);
        applyCustomizationSelections(customizationSelectionsRef.current);
    }

    function applyCustomizationSelections(selections: Record<string, string[]>, item = customizingItemRef.current) {
        customizationSelectionsRef.current = selections;
        setCustomizationSelections(selections);
        if (item && pendingCustomizationRef.current?.itemId === item.id) {
            const changes = customizationSelectionChanges(item, selections);
            pendingCustomizationRef.current = {
                ...pendingCustomizationRef.current,
                choices: [...preservedCustomizationAdditionsRef.current, ...changes.additions],
                removals: changes.removals,
            };
        }
    }

    async function addCustomizedItem(speakResponse = false): Promise<boolean> {
        const item = customizingItemRef.current;
        if (!item) return false;
        const pending = pendingCustomizationRef.current;
        const choices = [...(pending?.choices ?? [])];
        const defaults = defaultCustomizationQuantities(item.toppings, item.customization_groups ?? []);
        const quantityChoices = (item.customization_groups ?? [])
            .flatMap((group) => group.options)
            .filter(isQuantityOption)
            .flatMap((option) => {
                const count =
                    customizationQuantitiesRef.current[option.name] ?? defaults[option.name] ?? quantityMinimum(option);
                return count === (defaults[option.name] ?? quantityMinimum(option)) ? [] : [`${count} ${option.name}`];
            });
        choices.push(...quantityChoices);
        const modifiers = [
            choices.length ? `with ${choices.join(' and ')}` : '',
            pending?.removals.length ? `without ${pending.removals.join(' and ')}` : '',
        ].filter(Boolean);
        const command = `add #${item.item_number}${modifiers.length ? ` ${modifiers.join(' ')}` : ''}`;
        return sendOrder(command, speakResponse, editingOrderLineRef.current, true);
    }

    function cancelCustomization() {
        customizingItemRef.current = null;
        editingOrderLineRef.current = null;
        setCustomizingItem(null);
        setEditingOrderLine(null);
        customizationQuantitiesRef.current = {};
        setCustomizationQuantities({});
        preservedCustomizationAdditionsRef.current = [];
        setOtherCustomizationAdditions([]);
        customizationSelectionsRef.current = {};
        setCustomizationSelections({});
        pendingCustomizationRef.current = null;
    }

    async function sendList(text: string, speakResponse = false) {
        setBusy(true);
        setError('');
        try {
            const result = await postCommand<ShoppingListLine>(`${menuPath}/list/command`, text);
            if (result.action === 'noop') {
                const message = `I heard "${text}", but couldn't match it to a shopping-list item. Try saying the item name.`;
                setError(message);
                if (speakResponse) await speak(message, false);
                return;
            }
            setListItems(result.items);
            setListCommand('');
            if (speakResponse) await speak(listAcknowledgment(result.action), false);
        } catch (reason) {
            const message = errorMessage(reason);
            setError(message);
            if (speakResponse) await speak(message, false);
        } finally {
            setBusy(false);
        }
    }

    async function clearOrder() {
        const version = ++orderVersionRef.current;
        setBusy(true);
        setError('');
        try {
            const result = await postJson<CommandResponse<OrderLine>>(`${menuPath}/order/clear`, {});
            orderChannelRef.current?.postMessage('order-updated');
            if (version === orderVersionRef.current) {
                setOrderItems(result.items);
                setOrderNotice(
                    result.orderId
                        ? `Order #${result.orderId} was cancelled and saved to history.`
                        : 'Your order is cleared.',
                );
            }
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    async function submitOrder(speakResponse = false): Promise<boolean> {
        const version = ++orderVersionRef.current;
        setBusy(true);
        setError('');
        try {
            const result = await postJson<CommandResponse<OrderLine>>(`${menuPath}/order/submit`, {});
            if (!result.orderId) throw new Error('The submitted order did not include an order ID.');
            orderChannelRef.current?.postMessage('order-updated');
            if (version === orderVersionRef.current) {
                setOrderItems(result.items);
                setOrderNotice(`Order #${result.orderId} has been submitted and saved to history.`);
                setOrderCommand('');
            }
            if (speakResponse) await speak(`Order number ${result.orderId} has been submitted.`, false);
            return true;
        } catch (reason) {
            const message = errorMessage(reason);
            setError(message);
            if (speakResponse) await speak(message, false);
            return false;
        } finally {
            setBusy(false);
        }
    }

    async function clearList() {
        setBusy(true);
        setError('');
        try {
            const result = await postJson<CommandResponse<ShoppingListLine>>(`${menuPath}/list/clear`, {});
            setListItems(result.items);
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    async function transcribe(blob: Blob, fileName: string) {
        if (!voiceServicesEnabled) {
            setError('Voice services are disabled.');
            return;
        }

        setBusy(true);
        setError('');
        try {
            const text = stripTranscriptionArtifacts(await transcribeAudio(blob, fileName));
            if (!text || isNonSpeechTranscription(text)) {
                return;
            }
            setHeard(text);
            if (isMainMenuCommand(text)) {
                router.visit('/');
                return;
            }
            if (isSpeechOnlyViewCommand(text)) {
                if (!speechOnly) router.visit(`${menuPath}/speakorder`);
                return;
            }
            if (activeTab === 'order') {
                await sendOrder(text, true);
            } else {
                await sendList(text, true);
            }
        } catch (reason) {
            setError(errorMessage(reason));
        } finally {
            setBusy(false);
        }
    }

    async function startRecording() {
        if (!voiceServicesEnabled) {
            setError('Voice services are disabled.');
            return;
        }

        setError('');
        if (listeningRef.current) return;
        const sessionId = listeningSessionRef.current + 1;
        listeningSessionRef.current = sessionId;
        listeningRef.current = true;
        setRecording(true);

        try {
            const stream = await navigator.mediaDevices.getUserMedia({
                audio: { channelCount: 1, noiseSuppression: true, echoCancellation: true },
            });
            if (!listeningRef.current || sessionId !== listeningSessionRef.current) {
                stream.getTracks().forEach((track) => track.stop());
                return;
            }

            streamRef.current = stream;
            audioSessionRef.current = sessionId;
            const audioContext = new AudioContext();
            audioContextRef.current = audioContext;
            await audioContext.resume();
            if (!listeningRef.current || sessionId !== listeningSessionRef.current) {
                stopAudioInput(sessionId);
                return;
            }

            const analyser = audioContext.createAnalyser();
            analyser.fftSize = 1024;
            audioContext.createMediaStreamSource(stream).connect(analyser);
            function startSegment() {
                if (
                    !listeningRef.current ||
                    sessionId !== listeningSessionRef.current ||
                    !streamRef.current ||
                    audioSessionRef.current !== sessionId
                ) {
                    stopAudioInput(sessionId);
                    return;
                }

                try {
                    const recorder = new MediaRecorder(streamRef.current);
                    const chunks: Blob[] = [];
                    const samples = new Uint8Array(analyser.fftSize);
                    const startedAt = Date.now();
                    let lastVoiceAt: number | null = null;
                    let speechDetected = false;

                    recorder.ondataavailable = (event) => {
                        if (event.data.size > 0) chunks.push(event.data);
                    };
                    recorder.onstop = () => {
                        if (silenceMonitorRef.current !== null) {
                            window.clearInterval(silenceMonitorRef.current);
                            silenceMonitorRef.current = null;
                        }
                        if (recorderRef.current === recorder) recorderRef.current = null;

                        if (speechDetected && chunks.length > 0) {
                            const blob = new Blob(chunks, { type: recorder.mimeType });
                            void transcribe(blob, 'voice-command.wav').finally(() => {
                                if (listeningRef.current && sessionId === listeningSessionRef.current) startSegment();
                                else stopAudioInput(sessionId);
                            });
                        } else if (listeningRef.current && sessionId === listeningSessionRef.current) {
                            startSegment();
                        } else {
                            stopAudioInput(sessionId);
                        }
                    };

                    recorder.start();
                    recorderRef.current = recorder;
                    silenceMonitorRef.current = window.setInterval(() => {
                        if (recorder.state !== 'recording') return;

                        analyser.getByteTimeDomainData(samples);
                        const energy = samples.reduce((total, sample) => {
                            const amplitude = (sample - 128) / 128;
                            return total + amplitude * amplitude;
                        }, 0);
                        const rms = Math.sqrt(energy / samples.length);
                        const now = Date.now();

                        if (rms >= 0.02) {
                            speechDetected = true;
                            lastVoiceAt = now;
                        }

                        if (
                            now - startedAt >= voiceMaxSegmentDurationMs ||
                            (lastVoiceAt !== null && now - lastVoiceAt >= voiceSilenceTimeoutMs)
                        ) {
                            recorder.stop();
                        }
                    }, voiceSilencePollIntervalMs);
                } catch (reason) {
                    if (sessionId !== listeningSessionRef.current) {
                        stopAudioInput(sessionId);
                        return;
                    }
                    listeningRef.current = false;
                    setRecording(false);
                    stopAudioInput(sessionId);
                    setError(errorMessage(reason));
                }
            }

            startSegment();
        } catch (reason) {
            if (sessionId !== listeningSessionRef.current) {
                stopAudioInput(sessionId);
                return;
            }
            listeningRef.current = false;
            setRecording(false);
            stopAudioInput(sessionId);
            setError(errorMessage(reason));
        }
    }

    function stopRecording() {
        const sessionId = listeningSessionRef.current;
        listeningRef.current = false;
        listeningSessionRef.current += 1;
        setRecording(false);
        if (silenceMonitorRef.current !== null) {
            window.clearInterval(silenceMonitorRef.current);
            silenceMonitorRef.current = null;
        }
        const recorder = recorderRef.current;
        if (recorder) {
            if (recorder.state === 'recording') recorder.stop();
        } else {
            stopAudioInput(sessionId);
        }
    }

    function stopAudioInput(sessionId?: number) {
        if (sessionId !== undefined && audioSessionRef.current !== sessionId) return;
        if (silenceMonitorRef.current !== null) {
            window.clearInterval(silenceMonitorRef.current);
            silenceMonitorRef.current = null;
        }
        streamRef.current?.getTracks().forEach((track) => track.stop());
        streamRef.current = null;
        if (audioContextRef.current && audioContextRef.current.state !== 'closed') {
            void audioContextRef.current.close();
        }
        audioContextRef.current = null;
        recorderRef.current = null;
        audioSessionRef.current = null;
    }

    async function speak(text: string, clearPreviousError = true) {
        if (!voiceServicesEnabled) {
            if (clearPreviousError) setError('Voice services are disabled.');
            return;
        }

        if (clearPreviousError) setError('');
        try {
            const response = await fetch('/api/speak', {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    Accept: 'audio/wav',
                },
                body: JSON.stringify({ text }),
            });
            if (!response.ok) {
                const payload = (await response.json()) as { error?: string };
                throw new Error(payload.error ?? 'Speech synthesis failed.');
            }
            const audioUrl = URL.createObjectURL(await response.blob());
            const audio = new Audio(audioUrl);
            const inputStream = streamRef.current;
            const enabledAudioTracks = inputStream?.getAudioTracks().filter((track) => track.enabled) ?? [];
            try {
                enabledAudioTracks.forEach((track) => {
                    track.enabled = false;
                });
                await new Promise<void>((resolve, reject) => {
                    const onEnded = () => {
                        audio.removeEventListener('error', onError);
                        resolve();
                    };
                    const onError = () => {
                        audio.removeEventListener('ended', onEnded);
                        reject(new Error('Speech playback failed.'));
                    };
                    audio.addEventListener('ended', onEnded, { once: true });
                    audio.addEventListener('error', onError, { once: true });
                    void audio.play().catch((reason) => {
                        audio.removeEventListener('ended', onEnded);
                        audio.removeEventListener('error', onError);
                        reject(reason);
                    });
                });
            } finally {
                if (streamRef.current === inputStream) {
                    enabledAudioTracks.forEach((track) => {
                        if (track.readyState === 'live') track.enabled = true;
                    });
                }
                audio.pause();
                URL.revokeObjectURL(audioUrl);
            }
        } catch (reason) {
            const message = errorMessage(reason);
            setError((current) => (current ? `${current} Spoken response failed: ${message}` : message));
        }
    }

    return (
        <main
            ref={pageRef}
            data-menu-layout={layout}
            data-display-mode={rotationMode ? 'rotation' : speechOnly ? 'speech' : displayOnly ? 'menu' : 'touch'}
            data-display-scale={menu.speech_display_scale}
            data-display-density={compactDisplayGrid ? 'compact' : 'regular'}
            data-rotation-screen={rotationDisplay?.id}
            style={theme}
            className={`bj-kiosk-viewport bj-menu-theme bj-responsive-menu relative flex h-dvh min-h-0 w-full flex-col ${pageHeaderVisible && !speechOnly ? 'gap-4' : 'gap-1'} overflow-hidden px-3 py-3 text-zinc-900 sm:px-4 ${rotationMode ? 'pt-6' : ''} ${pageHeaderVisible && !speechOnly && layout === 'compact' ? 'lg:gap-3' : ''}`}
        >
            <KioskFitWarning visible={hasOverflow} />
            {rotationMode && rotationDisplay && (
                <span className="pointer-events-none absolute right-3 top-2 z-10 rounded bg-white/70 px-1 py-0.5 text-[10px] leading-none text-zinc-700">
                    Screen {rotationDisplay.id}
                </span>
            )}
            {!speechOnly && !displayOnly && (
                <div className={`flex shrink-0 ${pageHeaderVisible ? 'items-center gap-3' : 'h-8 justify-end'}`}>
                    <header
                        id="page-header"
                        hidden={!pageHeaderVisible}
                        className="flex min-w-0 flex-1 flex-wrap items-center justify-between gap-4"
                    >
                        <div>
                            <p className="bj-theme-primary-text text-sm font-semibold uppercase tracking-[0.2em]">
                                {restaurant.name}
                            </p>
                            <Link
                                href="/"
                                className="bj-theme-primary-text mt-1 inline-block min-h-11 py-2 text-sm underline"
                            >
                                Choose a different restaurant or menu
                            </Link>
                        </div>
                        <nav className="flex flex-wrap gap-2" aria-label="Main navigation">
                            <Link
                                href={`${menuPath}/order`}
                                className={`flex min-h-11 items-center rounded-lg px-4 py-2 font-semibold ${activeTab === 'order' ? 'bj-theme-primary' : 'bj-theme-accent'}`}
                            >
                                Order
                            </Link>
                            <Link
                                href={`${menuPath}/list`}
                                className={`flex min-h-11 items-center rounded-lg px-4 py-2 font-semibold ${activeTab === 'list' ? 'bj-theme-primary' : 'bj-theme-accent'}`}
                            >
                                Shopping list
                            </Link>
                            {voiceServicesEnabled && (
                                <Link
                                    href={`${menuPath}/speakorder`}
                                    className="bj-theme-accent flex min-h-11 items-center rounded-lg px-4 py-2 font-semibold"
                                >
                                    Speech-only view
                                </Link>
                            )}
                        </nav>
                    </header>
                    <button
                        type="button"
                        aria-label={pageHeaderVisible ? 'Hide page header' : 'Show page header'}
                        aria-expanded={pageHeaderVisible}
                        aria-controls="page-header"
                        title={pageHeaderVisible ? 'Hide page header' : 'Show page header'}
                        onClick={() => setPageHeaderVisible((visible) => !visible)}
                        className="bj-theme-accent grid min-h-8 min-w-8 shrink-0 place-items-center rounded-lg border"
                    >
                        <svg
                            aria-hidden="true"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="2"
                            className="h-4 w-4"
                        >
                            <path
                                strokeLinecap="round"
                                strokeLinejoin="round"
                                d={pageHeaderVisible ? 'm18 15-6-6-6 6' : 'm6 9 6 6 6-6'}
                            />
                        </svg>
                    </button>
                </div>
            )}

            {error && !displayOnly && (
                <p role="alert" className="shrink-0 rounded-lg bg-red-50 p-3 text-red-800">
                    {error}
                </p>
            )}
            {rotationMode && rotationRefreshError && (
                <p role="alert" className="shrink-0 rounded-lg bg-red-50 p-3 text-red-800">
                    {rotationRefreshError}
                </p>
            )}

            <section
                className={`grid min-h-0 flex-1 gap-4 ${hasOrderPanel ? 'grid-rows-[minmax(0,0.4fr)_minmax(0,0.6fr)]' : 'grid-rows-1'} ${hasOrderPanel ? (compactDisplayGrid ? 'md:grid-cols-[minmax(20rem,0.36fr)_minmax(0,1fr)] md:grid-rows-1' : 'lg:grid-cols-[minmax(20rem,0.36fr)_minmax(0,1fr)] lg:grid-rows-1') : 'grid-cols-1'}`}
            >
                {hasOrderPanel && (
                    <div data-kiosk-fit-check className="min-h-0 overflow-hidden space-y-4">
                        {activeTab === 'order' ? (
                            <section
                                style={menuFontStyle(menu.order_panel_font)}
                                className="bj-theme-border bj-theme-surface rounded-2xl border p-5 shadow-sm"
                            >
                                <div className="flex items-center justify-between gap-3">
                                    <h2 className="text-xl font-bold">Your order</h2>
                                    {!displayOnly && (
                                        <div className="flex flex-wrap gap-2">
                                            <button
                                                type="button"
                                                disabled={busy || orderItems.length === 0}
                                                onClick={() => void clearOrder()}
                                                className="min-h-11 rounded-lg border border-zinc-300 px-3 py-2 text-sm font-semibold disabled:opacity-50"
                                            >
                                                Cancel Order
                                            </button>
                                            <button
                                                type="button"
                                                disabled={busy || orderItems.length === 0}
                                                onClick={() => void submitOrder()}
                                                className="min-h-11 rounded-lg bg-emerald-700 px-3 py-2 text-sm font-semibold text-white hover:bg-emerald-800 disabled:opacity-50"
                                            >
                                                {busy ? 'Working…' : 'Pay Now'}
                                            </button>
                                        </div>
                                    )}
                                </div>
                                {orderNotice && (
                                    <p role="status" className="mt-3 rounded-lg bg-emerald-50 p-3 text-emerald-800">
                                        {orderNotice}
                                    </p>
                                )}
                                {orderItems.length === 0 ? (
                                    <p className="mt-4 text-zinc-600">
                                        {speechOnly
                                            ? 'Speak the item name or menu number to start your order.'
                                            : 'Add something from the menu, or try “add two #3”.'}
                                    </p>
                                ) : (
                                    <ul className="mt-4 divide-y divide-zinc-200">
                                        {orderItems.map((line, index) => {
                                            const item = orderMenuItems.find(
                                                (menuItem) => menuItem.id === line.item_id,
                                            );
                                            const quantitySummary = formatLineQuantitySummary(line);
                                            return (
                                                <li
                                                    key={`${line.item_id}-${line.add.join()}-${line.remove.join()}-${JSON.stringify(line.customization_quantities ?? {})}-${line.patty_count ?? ''}-${index}`}
                                                    className="flex items-start justify-between gap-4 py-3"
                                                >
                                                    <div>
                                                        <p className="font-semibold">
                                                            <span className="rounded-sm bg-green-100 px-1 py-0.5 text-green-900">
                                                                #{itemNumbersById.get(line.item_id) ?? line.item_id}
                                                            </span>{' '}
                                                            - {line.quantity} × {line.name}
                                                            {line.size ? ` (${line.size})` : ''}
                                                        </p>
                                                        {(quantitySummary ||
                                                            line.add.length > 0 ||
                                                            line.remove.length > 0) && (
                                                            <p className="text-sm text-zinc-600">
                                                                {quantitySummary}
                                                                {quantitySummary &&
                                                                    (line.add.length > 0 || line.remove.length > 0) &&
                                                                    ' · '}
                                                                {line.add.length > 0 && `Add: ${line.add.join(', ')}`}
                                                                {line.add.length > 0 && line.remove.length > 0 && ' · '}
                                                                {line.remove.length > 0 &&
                                                                    `Without: ${line.remove.join(', ')}`}
                                                            </p>
                                                        )}
                                                    </div>
                                                    <div className="text-right">
                                                        <p>{money(Number(line.price) * line.quantity)}</p>
                                                        {!speechOnly && !displayOnly && (
                                                            <>
                                                                {orderMenuItems.some(
                                                                    (item) => item.id === line.item_id,
                                                                ) ? (
                                                                    <button
                                                                        type="button"
                                                                        disabled={busy}
                                                                        onClick={() => editOrderItem(line)}
                                                                        className="mr-3 min-h-11 text-sm underline"
                                                                    >
                                                                        Edit options
                                                                    </button>
                                                                ) : null}
                                                                <button
                                                                    type="button"
                                                                    disabled={busy}
                                                                    onClick={() => {
                                                                        const quantityModifiers = item
                                                                            ? formatLineQuantityModifiers(line, item)
                                                                            : [];
                                                                        const quantityModifier =
                                                                            quantityModifiers.length
                                                                                ? ` with ${quantityModifiers.join(' and ')}`
                                                                                : '';
                                                                        void sendOrder(
                                                                            `remove ${line.name}${line.size ? ` ${line.size}` : ''}${quantityModifier}`,
                                                                        );
                                                                    }}
                                                                    className="min-h-11 text-sm text-red-700 underline"
                                                                >
                                                                    Remove one
                                                                </button>
                                                            </>
                                                        )}
                                                    </div>
                                                </li>
                                            );
                                        })}
                                    </ul>
                                )}
                                <dl className="mt-4 space-y-1 border-t border-zinc-200 pt-3 text-right">
                                    <div className="flex justify-between">
                                        <dt>Subtotal</dt>
                                        <dd>{money(subtotal)}</dd>
                                    </div>
                                    <div className="flex justify-between text-zinc-600">
                                        <dt>Tax ({(taxRate * 100).toFixed(0)}%)</dt>
                                        <dd>{money(tax)}</dd>
                                    </div>
                                    <div className="flex justify-between border-t border-zinc-200 pt-2 font-bold">
                                        <dt>Total</dt>
                                        <dd>{money(total)}</dd>
                                    </div>
                                </dl>
                            </section>
                        ) : (
                            <section className="bj-theme-border bj-theme-surface rounded-2xl border p-5 shadow-sm">
                                <div className="flex items-center justify-between gap-3">
                                    <div>
                                        <h2 className="text-xl font-bold">Shopping list</h2>
                                        <p className="text-sm text-zinc-600">
                                            Items are saved in your browser session.
                                        </p>
                                    </div>
                                    <button
                                        type="button"
                                        disabled={busy || listItems.length === 0}
                                        onClick={() => void clearList()}
                                        className="min-h-11 rounded-lg border border-zinc-300 px-3 py-2 text-sm font-semibold disabled:opacity-50"
                                    >
                                        Clear
                                    </button>
                                </div>
                                {listItems.length === 0 ? (
                                    <p className="mt-4 text-zinc-600">Your list is empty. Try “add two tomatoes”.</p>
                                ) : (
                                    <ul className="mt-4 divide-y divide-zinc-200">
                                        {listItems.map((line) => (
                                            <li
                                                key={line.name}
                                                className="flex items-center justify-between gap-4 py-3"
                                            >
                                                <span>
                                                    {line.quantity} × {line.name}
                                                </span>
                                                <button
                                                    type="button"
                                                    disabled={busy}
                                                    onClick={() => void sendList(`remove ${line.name}`)}
                                                    className="min-h-11 text-sm text-red-700 underline"
                                                >
                                                    Remove
                                                </button>
                                            </li>
                                        ))}
                                    </ul>
                                )}
                            </section>
                        )}

                        {speechOnly && voiceServicesEnabled && (
                            <section className="bj-theme-border bj-theme-surface rounded-2xl border p-5 shadow-sm">
                                <h2 className="text-lg font-bold">Voice ordering</h2>
                                <p role="status" className="mt-2 text-sm text-zinc-600">
                                    {recording
                                        ? busy
                                            ? 'Listening while your last command is processed.'
                                            : 'Listening. Speak naturally; pauses submit each command.'
                                        : 'Starting microphone…'}
                                </p>
                                {!recording && error && (
                                    <button
                                        type="button"
                                        disabled={busy}
                                        onClick={() => void startRecording()}
                                        className="bj-theme-primary mt-3 min-h-11 rounded-lg px-4 py-2 font-semibold disabled:opacity-50"
                                    >
                                        Retry microphone
                                    </button>
                                )}
                                {heard && <p className="mt-2 text-sm text-zinc-600">Last heard: {heard}</p>}
                            </section>
                        )}

                        {!speechOnly && !displayOnly && (
                            <section className="bj-theme-border bj-theme-surface rounded-2xl border p-5 shadow-sm">
                                <h2 className="text-lg font-bold">Command</h2>
                                <form
                                    className="mt-3 flex flex-col gap-3 sm:flex-row"
                                    onSubmit={(event) => {
                                        event.preventDefault();
                                        if (activeTab === 'order') void sendOrder(orderCommand);
                                        else void sendList(listCommand);
                                    }}
                                >
                                    <input
                                        value={activeTab === 'order' ? orderCommand : listCommand}
                                        onChange={(event) =>
                                            activeTab === 'order'
                                                ? setOrderCommand(event.target.value)
                                                : setListCommand(event.target.value)
                                        }
                                        placeholder={
                                            activeTab === 'order'
                                                ? 'e.g. add two #3 with ketchup'
                                                : 'e.g. add two tomatoes'
                                        }
                                        aria-label="Text command"
                                        className="min-w-0 flex-1 rounded-lg border border-zinc-300 px-3 py-2"
                                    />
                                    <button
                                        disabled={busy}
                                        className="bj-theme-primary min-h-11 rounded-lg px-5 py-2 font-semibold disabled:opacity-50"
                                    >
                                        {busy ? 'Working…' : 'Send'}
                                    </button>
                                </form>

                                {voiceServicesEnabled && (
                                    <div className="mt-4 flex flex-wrap items-center gap-3">
                                        <button
                                            type="button"
                                            disabled={busy && !recording}
                                            onClick={() => (recording ? stopRecording() : void startRecording())}
                                            className={`min-h-11 rounded-lg px-4 py-2 font-semibold text-white disabled:opacity-50 ${recording ? 'bg-red-700' : 'bg-emerald-700'}`}
                                        >
                                            {recording ? 'Stop listening' : 'Start voice command'}
                                        </button>
                                        <span className="text-sm text-zinc-600">
                                            {recording
                                                ? 'Listening continuously; each pause submits a command. Click Stop listening when finished.'
                                                : 'Start listening, speak naturally, and stop when finished.'}
                                        </span>
                                        <label className="text-sm font-medium">
                                            Upload audio
                                            <input
                                                className="ml-2 max-w-56 text-sm"
                                                type="file"
                                                accept="audio/*"
                                                disabled={busy}
                                                onChange={(event) => {
                                                    const file = event.target.files?.[0];
                                                    if (file) void transcribe(file, file.name);
                                                    event.currentTarget.value = '';
                                                }}
                                            />
                                        </label>
                                        {heard && <span className="text-sm text-zinc-600">Heard: {heard}</span>}
                                    </div>
                                )}
                            </section>
                        )}

                        {voiceServicesEnabled && !speechOnly && !displayOnly && (
                            <section className="bj-theme-border bj-theme-surface rounded-2xl border p-5 shadow-sm">
                                <h2 className="text-lg font-bold">Speak a response</h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Piper generates speech locally using the configured voice model.
                                </p>
                                <button
                                    type="button"
                                    disabled={busy}
                                    onClick={() =>
                                        void speak(
                                            activeTab === 'order'
                                                ? `Your order total is ${total.toFixed(2)} dollars.`
                                                : `You have ${listItems.length} items on your shopping list.`,
                                        )
                                    }
                                    className="mt-3 rounded-lg bg-zinc-800 px-4 py-2 font-semibold text-white disabled:opacity-50"
                                >
                                    Read {activeTab === 'order' ? 'order total' : 'shopping list'}
                                </button>
                            </section>
                        )}
                    </div>
                )}

                <aside
                    data-kiosk-fit-check
                    className={`bj-theme-border bj-theme-surface min-h-0 overflow-hidden rounded-2xl border shadow-sm ${rotationMode ? 'flex flex-col' : ''} ${displayOnly ? 'p-3' : 'p-2'}`}
                >
                    {categorical && (
                        <nav aria-label="Menu categories" className="mb-3">
                            <h3 className="mb-2 font-semibold">Categories</h3>
                            <div className="flex flex-wrap gap-2">
                                {menuCategories.map((category) => (
                                    <button
                                        key={category}
                                        type="button"
                                        aria-pressed={category === activeCategory}
                                        onClick={() => setSelectedCategory(category)}
                                        className={`min-h-11 rounded-lg px-4 py-2 font-semibold ${
                                            category === activeCategory ? 'bj-theme-primary' : 'bj-theme-accent'
                                        }`}
                                    >
                                        {category}
                                    </button>
                                ))}
                            </div>
                        </nav>
                    )}
                    <div className={`grid min-h-0 gap-1 ${rotationMode ? 'flex-1 auto-rows-fr' : ''} ${itemColumns}`}>
                        {menuSections.map(({ key, title, groups }, index) => {
                            const sectionGrid = menuSectionGridClass(
                                groups.length,
                                menu.item_columns,
                                usesSpeechLayout,
                                index > 0 ? menuSections[index - 1].groups.length : undefined,
                                index < menuSections.length - 1 ? menuSections[index + 1].groups.length : undefined,
                            );

                            return (
                                <section
                                    key={key}
                                    className={`${compactDisplayGrid ? 'contents' : sectionGrid.span} min-w-0 ${displayOnly ? 'bj-menu-category' : ''}`}
                                >
                                    <h3
                                        className={`${compactDisplayGrid ? 'hidden' : ''} bj-menu-category-heading bj-theme-divider mb-1 border-b pb-0.5 font-semibold capitalize`}
                                    >
                                        {title}
                                    </h3>
                                    <ul
                                        className={
                                            compactDisplayGrid ? 'contents' : `grid gap-0.5 ${sectionGrid.columns}`
                                        }
                                    >
                                        {groups.map((group) => {
                                            const imageItem = group.items.find(
                                                (item) => item.image_filename && item.image_display_size !== 'off',
                                            );
                                            const usesBackgroundImage = Boolean(
                                                imageItem?.image_filename && imageItem.image_as_background,
                                            );

                                            return (
                                                <li
                                                    key={group.key}
                                                    className={`bj-menu-item-tile bj-theme-border bj-theme-surface flex h-full min-h-0 min-w-0 flex-col rounded-lg border ${usesBackgroundImage ? 'bj-menu-item-background' : ''}`}
                                                    style={
                                                        usesBackgroundImage && imageItem?.image_filename
                                                            ? {
                                                                  backgroundImage: `linear-gradient(180deg, rgb(0 0 0 / 0.2), rgb(0 0 0 / 0.62)), url("${menuItemImageUrl(restaurant.slug, imageItem.image_filename)}")`,
                                                                  backgroundPosition: 'center, center',
                                                                  backgroundRepeat: 'no-repeat, no-repeat',
                                                                  backgroundSize: 'cover, cover',
                                                              }
                                                            : undefined
                                                    }
                                                >
                                                    {compactDisplayGrid && (
                                                        <p className="bj-menu-category-heading mb-0.5 text-[10px] font-semibold uppercase leading-3 tracking-wide">
                                                            {title}
                                                        </p>
                                                    )}
                                                    {imageItem?.image_filename && !usesBackgroundImage && (
                                                        <img
                                                            src={menuItemImageUrl(
                                                                restaurant.slug,
                                                                imageItem.image_filename,
                                                            )}
                                                            alt={group.name}
                                                            loading="lazy"
                                                            decoding="async"
                                                            style={{
                                                                width: imageItem.image_display_size,
                                                                height: imageItem.image_display_size,
                                                            }}
                                                            className="mb-1 max-w-full self-center rounded object-cover"
                                                        />
                                                    )}
                                                    <p
                                                        className={`bj-menu-item-name break-words font-medium ${compactDisplayGrid ? 'line-clamp-2' : ''}`}
                                                        title={group.name}
                                                    >
                                                        {group.name}
                                                    </p>
                                                    {group.details && !compactDisplayGrid && (
                                                        <p
                                                            className="bj-menu-item-details break-words text-zinc-600"
                                                            title={group.details}
                                                        >
                                                            {group.details}
                                                        </p>
                                                    )}
                                                    <div
                                                        className={`mt-auto flex gap-1 pt-1 ${usesSpeechLayout && !compactDisplayGrid ? 'flex-col' : 'flex-wrap'}`}
                                                    >
                                                        {group.items.map((item) =>
                                                            activeTab === 'order' &&
                                                            !displayOnly &&
                                                            (!speechOnly || item.customization_groups?.length) ? (
                                                                <button
                                                                    key={item.id}
                                                                    type="button"
                                                                    disabled={busy}
                                                                    onClick={() =>
                                                                        item.customization_groups?.length
                                                                            ? customizeItem(item)
                                                                            : void sendOrder(`add #${item.item_number}`)
                                                                    }
                                                                    aria-label={`${item.customization_groups?.length ? 'Customize' : 'Add'} #${item.item_number} ${item.size ? `${item.size} ` : ''}${group.name}`}
                                                                    title={`${item.customization_groups?.length ? 'Customize' : 'Add'} #${item.item_number} ${item.size ? `${item.size} ` : ''}${group.name}`}
                                                                    className={`bj-menu-item-label ${usesBackgroundImage ? 'text-white' : 'bj-theme-accent'} flex min-w-14 items-center justify-between gap-1 rounded-md px-1 py-0.5 font-semibold disabled:opacity-50 ${usesSpeechLayout && !compactDisplayGrid ? 'w-full' : 'flex-1'}`}
                                                                    style={
                                                                        usesBackgroundImage &&
                                                                        menu.item_label_background_mode === 'color'
                                                                            ? {
                                                                                  backgroundColor: colorWithOpacity(
                                                                                      menu.item_label_background_color,
                                                                                      0.6,
                                                                                  ),
                                                                              }
                                                                            : undefined
                                                                    }
                                                                >
                                                                    {(menu.display_item_number || item.size) && (
                                                                        <span className="min-w-0">
                                                                            {menu.display_item_number &&
                                                                                `#${item.item_number}`}
                                                                            {item.size &&
                                                                                `${menu.display_item_number ? ' ' : ''}${item.size}`}
                                                                        </span>
                                                                    )}
                                                                    <span className="shrink-0">
                                                                        {money(Number(item.price))}
                                                                    </span>
                                                                </button>
                                                            ) : (
                                                                <span
                                                                    key={item.id}
                                                                    title={`${item.size ? `${item.size} ` : ''}${money(Number(item.price))}`}
                                                                    className={`bj-menu-item-label ${usesBackgroundImage ? 'text-white' : 'bj-theme-accent'} flex min-w-14 items-center justify-between gap-1 rounded-md px-1 py-0.5 font-semibold ${usesSpeechLayout && !compactDisplayGrid ? 'w-full' : 'flex-1'}`}
                                                                    style={
                                                                        usesBackgroundImage &&
                                                                        menu.item_label_background_mode === 'color'
                                                                            ? {
                                                                                  backgroundColor: colorWithOpacity(
                                                                                      menu.item_label_background_color,
                                                                                      0.6,
                                                                                  ),
                                                                              }
                                                                            : undefined
                                                                    }
                                                                >
                                                                    {(menu.display_item_number || item.size) && (
                                                                        <span className="min-w-0">
                                                                            {menu.display_item_number &&
                                                                                `#${item.item_number}`}
                                                                            {item.size &&
                                                                                `${menu.display_item_number ? ' ' : ''}${item.size}`}
                                                                        </span>
                                                                    )}
                                                                    <span className="shrink-0">
                                                                        {money(Number(item.price))}
                                                                    </span>
                                                                </span>
                                                            ),
                                                        )}
                                                    </div>
                                                </li>
                                            );
                                        })}
                                    </ul>
                                </section>
                            );
                        })}
                    </div>
                </aside>
            </section>
            {customizingItem && !displayOnly && (
                <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4">
                    <section
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="customization-title"
                        data-kiosk-fit-check
                        className="bj-theme-surface bj-theme-border max-h-[85dvh] w-full max-w-xl overflow-hidden rounded-2xl border p-5 shadow-xl"
                        style={{
                            zoom: customizationGroupScale,
                            maxHeight: `${85 / customizationGroupScale}dvh`,
                        }}
                    >
                        <div className="flex items-start justify-between gap-4">
                            <div>
                                <h2 id="customization-title" className="text-xl font-bold">
                                    {editingOrderLine ? 'Edit' : 'Customize'} {customizingItem.name}
                                </h2>
                                <p className="mt-1 text-sm text-zinc-600">
                                    Included options are preselected. Set quantities for countable options; prices
                                    adjust from the included amount.
                                    {!hasSingleCustomizationOption(customizingItem) &&
                                        ' Say Done when you are finished.'}
                                </p>
                            </div>
                            <button
                                type="button"
                                disabled={busy || !customizationIsValid}
                                onClick={() => void addCustomizedItem()}
                                className="min-h-11 rounded-lg border px-3 py-2 font-semibold disabled:opacity-50"
                            >
                                Done
                            </button>
                        </div>
                        <div className="mt-4 space-y-4">
                            {(customizingItem.customization_groups ?? []).map((group, groupIndex) => (
                                <fieldset key={`${group.name}-${groupIndex}`} className="rounded-lg border p-3">
                                    <legend className="px-1 font-semibold">{group.name}</legend>
                                    <div className="grid gap-2 sm:grid-cols-2">
                                        {moveNoneOptionsLast(group.options).map((option) => {
                                            if (isQuantityOption(option)) {
                                                const minimum = quantityMinimum(option);
                                                const maximum = Math.max(minimum, quantityMaximum(option));
                                                const baseQuantity = defaultQuantityValues[option.name] ?? minimum;
                                                const selectedQuantity =
                                                    customizationQuantities[option.name] ?? baseQuantity;
                                                const priceChange =
                                                    (selectedQuantity - baseQuantity) * option.price_delta_cents;
                                                return (
                                                    <div
                                                        key={option.name}
                                                        className="flex min-h-11 items-center gap-3 rounded-md border px-3 py-2"
                                                    >
                                                        <label
                                                            htmlFor={`customization-quantity-${groupIndex}-${normalizeCustomizationName(option.name).replace(/\s+/g, '-')}`}
                                                            className="flex-1 font-medium"
                                                        >
                                                            {option.name}
                                                        </label>
                                                        <select
                                                            id={`customization-quantity-${groupIndex}-${normalizeCustomizationName(option.name).replace(/\s+/g, '-')}`}
                                                            aria-label={`${option.name} quantity`}
                                                            value={selectedQuantity}
                                                            onChange={(event) =>
                                                                updateCustomizationQuantity(
                                                                    option.name,
                                                                    Number(event.currentTarget.value),
                                                                )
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
                                                customizationSelections[String(groupIndex)]?.includes(option.name) ??
                                                false;
                                            const included =
                                                defaultCustomizations[String(groupIndex)]?.includes(option.name) ??
                                                false;
                                            return (
                                                <label
                                                    key={option.name}
                                                    className="flex min-h-11 items-center gap-2 rounded-md border px-3 py-2"
                                                >
                                                    <input
                                                        type={group.max_selections === 1 ? 'radio' : 'checkbox'}
                                                        name={`customization-${groupIndex}`}
                                                        checked={selected}
                                                        onChange={(event) =>
                                                            updateCustomization(
                                                                groupIndex,
                                                                option.name,
                                                                event.currentTarget.checked,
                                                            )
                                                        }
                                                    />
                                                    <span className="flex-1">{option.name}</span>
                                                    {included ? (
                                                        <span className="text-sm text-zinc-600">Included</span>
                                                    ) : option.price_delta_cents > 0 ? (
                                                        <span className="text-sm text-zinc-600">
                                                            +{money(option.price_delta_cents / 100)}
                                                        </span>
                                                    ) : null}
                                                </label>
                                            );
                                        })}
                                    </div>
                                </fieldset>
                            ))}
                            {editingOrderLine && otherCustomizationAdditions.length > 0 && (
                                <fieldset className="rounded-lg border p-3">
                                    <legend className="px-1 font-semibold">Other additions</legend>
                                    <div className="grid gap-2 sm:grid-cols-2">
                                        {otherCustomizationAdditions.map((addition) => (
                                            <label
                                                key={addition}
                                                className="flex min-h-11 items-center gap-2 rounded-md border px-3 py-2"
                                            >
                                                <input
                                                    type="checkbox"
                                                    checked
                                                    onChange={(event) =>
                                                        updateOtherCustomizationAddition(
                                                            addition,
                                                            event.currentTarget.checked,
                                                        )
                                                    }
                                                />
                                                <span>{addition}</span>
                                            </label>
                                        ))}
                                    </div>
                                </fieldset>
                            )}
                            {editingOrderLine &&
                                otherCustomizationAdditions.length === 0 &&
                                !hasSingleCustomizationOption(customizingItem) && (
                                    <p className="text-sm text-zinc-600">
                                        Say the additions you want to make or remove, then say Done.
                                    </p>
                                )}
                        </div>
                        <div className="mt-5 flex flex-wrap justify-end gap-3">
                            <button
                                type="button"
                                onClick={cancelCustomization}
                                className="min-h-11 rounded-lg border px-4 py-2 font-semibold"
                            >
                                Cancel
                            </button>
                            <button
                                type="button"
                                disabled={busy || !customizationIsValid}
                                onClick={() => void addCustomizedItem()}
                                className="bj-theme-primary min-h-11 rounded-lg px-4 py-2 font-semibold disabled:opacity-50"
                            >
                                {busy ? 'Saving…' : 'Done'}
                            </button>
                        </div>
                    </section>
                </div>
            )}
        </main>
    );
}

interface MenuItemGroup {
    key: string;
    name: string;
    details: string;
    orderInGroup: number | null;
    items: MenuItem[];
}

function groupMenuItems(items: MenuItem[]): MenuItemGroup[] {
    const groups = new Map<string, MenuItemGroup>();

    for (const item of items) {
        const details = item.description?.trim() || item.toppings.join(', ');
        const key = JSON.stringify(item.size ? ['size', item.name, details] : ['item', item.id]);
        const group = groups.get(key);
        if (group) {
            group.items.push(item);
            if (
                item.order_in_group !== null &&
                (group.orderInGroup === null || item.order_in_group < group.orderInGroup)
            ) {
                group.orderInGroup = item.order_in_group;
            }
        } else {
            groups.set(key, { key, name: item.name, details, orderInGroup: item.order_in_group, items: [item] });
        }
    }

    return [...groups.values()].map((group) => ({
        ...group,
        items: group.items.sort((a, b) => a.id - b.id),
    }));
}

type AcknowledgmentResponses = readonly [string, ...string[]];

function randomAcknowledgment(responses: AcknowledgmentResponses): string {
    return responses[Math.floor(Math.random() * responses.length)] ?? responses[0];
}

function orderAcknowledgment(action: string, orderId?: number): string {
    if (action === 'clear') {
        return orderId
            ? `Order number ${orderId} was cancelled and saved to history.`
            : randomAcknowledgment(['Your order is cleared.', 'Okay, I have cleared your order.']);
    }
    if (action === 'submitted') {
        return orderId ? `Order number ${orderId} has been submitted.` : 'Your order has been submitted.';
    }
    if (action === 'update') {
        return randomAcknowledgment(['Your order item has been updated.', 'Okay, I have saved those changes.']);
    }
    if (action === 'remove') {
        return randomAcknowledgment([
            'Okay, I have removed that from your order.',
            'Got it. I have taken that off your order.',
            'Done, it is removed.',
        ]);
    }
    return randomAcknowledgment([
        'Okay, I have added that to your order.',
        'Got it. That is in your order.',
        'Sure, adding that now.',
    ]);
}

function listAcknowledgment(action: string): string {
    if (action === 'clear') {
        return randomAcknowledgment(['Your shopping list is cleared.', 'Okay, I have cleared your list.']);
    }
    if (action === 'remove') {
        return randomAcknowledgment([
            'Okay, I have removed that from your list.',
            'Got it. That is off your shopping list.',
            'Done, I have taken that off.',
        ]);
    }
    return randomAcknowledgment([
        'Okay, I have added that to your list.',
        'Got it. That is on your shopping list.',
        'Sure, adding that now.',
    ]);
}

function menuLayout(layout: string): MenuLayout {
    return layout === 'compact' || layout === 'cards' ? layout : 'classic';
}

function itemColumnClass(columns: number, speechOnly = false, compactDisplayGrid = false): string {
    switch (columns) {
        case 2:
            return compactDisplayGrid
                ? 'grid-cols-1 sm:grid-cols-2 md:grid-cols-2'
                : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-2';
        case 4:
            return speechOnly || compactDisplayGrid
                ? 'grid-cols-1 sm:grid-cols-2 md:grid-cols-4'
                : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-4';
        case 5:
            return speechOnly || compactDisplayGrid
                ? 'grid-cols-1 sm:grid-cols-2 md:grid-cols-5'
                : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-5';
        case 6:
            return speechOnly || compactDisplayGrid
                ? 'grid-cols-1 sm:grid-cols-2 md:grid-cols-6'
                : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-6';
        default:
            return compactDisplayGrid
                ? 'grid-cols-1 sm:grid-cols-2 md:grid-cols-3'
                : 'grid-cols-1 sm:grid-cols-2 xl:grid-cols-3';
    }
}

type MenuSectionGridBreakpoint = 'base' | 'sm' | 'md' | 'xl';
type MenuSectionColumnClasses = { span: string; columns: string };

const menuSectionColumnClasses: Record<MenuSectionGridBreakpoint, Record<number, MenuSectionColumnClasses>> = {
    base: {
        1: { span: 'col-span-1', columns: 'grid-cols-1' },
    },
    sm: {
        1: { span: 'sm:col-span-1', columns: 'sm:grid-cols-1' },
        2: { span: 'sm:col-span-2', columns: 'sm:grid-cols-2' },
        3: { span: 'sm:col-span-3', columns: 'sm:grid-cols-3' },
        4: { span: 'sm:col-span-4', columns: 'sm:grid-cols-4' },
        5: { span: 'sm:col-span-5', columns: 'sm:grid-cols-5' },
        6: { span: 'sm:col-span-6', columns: 'sm:grid-cols-6' },
    },
    md: {
        1: { span: 'md:col-span-1', columns: 'md:grid-cols-1' },
        2: { span: 'md:col-span-2', columns: 'md:grid-cols-2' },
        3: { span: 'md:col-span-3', columns: 'md:grid-cols-3' },
        4: { span: 'md:col-span-4', columns: 'md:grid-cols-4' },
        5: { span: 'md:col-span-5', columns: 'md:grid-cols-5' },
        6: { span: 'md:col-span-6', columns: 'md:grid-cols-6' },
    },
    xl: {
        1: { span: 'xl:col-span-1', columns: 'xl:grid-cols-1' },
        2: { span: 'xl:col-span-2', columns: 'xl:grid-cols-2' },
        3: { span: 'xl:col-span-3', columns: 'xl:grid-cols-3' },
        4: { span: 'xl:col-span-4', columns: 'xl:grid-cols-4' },
        5: { span: 'xl:col-span-5', columns: 'xl:grid-cols-5' },
        6: { span: 'xl:col-span-6', columns: 'xl:grid-cols-6' },
    },
};

function menuSectionGridClass(
    groupCount: number,
    columns: number,
    speechLayout: boolean,
    previousGroupCount?: number,
    nextGroupCount?: number,
) {
    const smallCount = Math.max(1, Math.min(groupCount, 2));
    const wideBreakpoint = speechLayout && columns >= 4 ? 'md' : 'xl';
    const base = menuSectionColumnClasses.base[1];
    const smallSpan = menuSectionSpan(groupCount, 2, previousGroupCount, nextGroupCount);
    const wideSpan = menuSectionSpan(groupCount, columns, previousGroupCount, nextGroupCount);
    const small = menuSectionColumnClasses.sm[smallSpan];
    const smallGrid = menuSectionColumnClasses.sm[smallCount];
    const wide = menuSectionColumnClasses[wideBreakpoint][wideSpan];
    const wideGrid = menuSectionColumnClasses[wideBreakpoint][Math.min(groupCount, wideSpan)];

    return {
        span: `${base.span} ${small.span} ${wide.span}`,
        columns: `${base.columns} ${smallGrid.columns} ${wideGrid.columns}`,
    };
}

function menuSectionSpan(groupCount: number, columns: number, previousGroupCount?: number, nextGroupCount?: number) {
    const span = Math.max(1, Math.min(groupCount, columns));
    const nextSpan = nextGroupCount === undefined ? 0 : Math.min(nextGroupCount, columns);

    if (
        previousGroupCount !== undefined &&
        previousGroupCount >= columns &&
        nextGroupCount !== undefined &&
        span + nextSpan > columns
    ) {
        return Math.max(1, columns - nextSpan);
    }

    return span;
}

function isMainMenuCommand(text: string): boolean {
    const normalized = text
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, ' ')
        .trim();
    return [
        'go to main menu',
        'go to the main menu',
        'go to no menu',
        'go back to main menu',
        'go back to the main menu',
        'return to main menu',
        'return to the main menu',
    ].includes(normalized);
}

function isSpeechOnlyViewCommand(text: string): boolean {
    const normalized = text
        .toLowerCase()
        .replace(/[^a-z0-9]+/g, ' ')
        .trim();
    return [
        'go to speech only view',
        'go to the speech only view',
        'switch to speech only view',
        'open speech only view',
        'speech only view',
    ].includes(normalized);
}

function safeColor(value: string, fallback: string): string {
    return /^#[\da-f]{6}$/i.test(value) ? value : fallback;
}

function colorWithOpacity(value: string, opacity: number): string {
    const color = safeColor(value, '#000000');
    const red = Number.parseInt(color.slice(1, 3), 16);
    const green = Number.parseInt(color.slice(3, 5), 16);
    const blue = Number.parseInt(color.slice(5, 7), 16);
    return `rgba(${red}, ${green}, ${blue}, ${opacity})`;
}

function customizationPrompt(item: MenuItem, missingGroupNames: string[]): string {
    const groupsToPrompt = (item.customization_groups ?? []).filter(
        (group) =>
            missingGroupNames.includes(group.name) ||
            (missingGroupNames.length === 0 && (group.required || group.min_selections > 0)) ||
            group.read_options_aloud,
    );
    if (groupsToPrompt.length === 0) return `Which options would you like for ${item.name}?`;

    return groupsToPrompt
        .map((group) => {
            const options = group.read_options_aloud
                ? ` The available choices are ${group.options.map((option) => option.name).join(', ')}.`
                : '';
            return `Which ${group.name.toLowerCase()} would you like for ${item.name}?${options}`;
        })
        .join(' ');
}

function hasSingleCustomizationOption(item: MenuItem): boolean {
    return (item.customization_groups ?? []).reduce((count, group) => count + group.options.length, 0) === 1;
}

function allCustomizationGroupsAtMaximum(
    item: MenuItem,
    selections: Record<string, string[]>,
    quantities: CustomizationQuantities,
): boolean {
    const groups = item.customization_groups ?? [];
    return (
        groups.length > 0 &&
        groups.every((group, index) => {
            const selectedCount = group.options.filter((option) =>
                isQuantityOption(option)
                    ? (quantities[option.name] ??
                          defaultCustomizationQuantities(item.toppings, groups)[option.name] ??
                          quantityMinimum(option)) > 0
                    : (selections[String(index)]?.includes(option.name) ?? false),
            ).length;
            return group.max_selections !== null && selectedCount >= group.max_selections;
        })
    );
}

interface CustomizationSpeechChoice {
    groupIndex: number;
    name: string;
    position: number;
    span: number;
    score: number;
}

interface CustomizationChoiceResolution {
    choices: CustomizationSpeechChoice[];
    ambiguous: { options: string[] }[];
}

function defaultCustomizationSelections(item: MenuItem): Record<string, string[]> {
    const groups = item.customization_groups ?? [];
    const selections = Object.fromEntries(groups.map((_, index) => [String(index), [] as string[]]));
    for (const topping of item.toppings) {
        const phrase = parseCustomizationQuantityText(topping).optionText;
        const matchedOption = matchCustomizationOption(phrase, groups);
        if (matchedOption && isQuantityOption(matchedOption.option)) continue;

        const resolution = matchCustomizationChoices(item, phrase);
        if (resolution.ambiguous.length || resolution.choices.length !== 1) continue;

        const choice = resolution.choices[0]!;
        const selected = selections[String(choice.groupIndex)]!;
        if (!selected.includes(choice.name)) selected.push(choice.name);
    }
    return selections;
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

function matchCustomizationChoices(item: MenuItem, text: string): CustomizationChoiceResolution {
    const words = normalizeCustomizationSpeech(text).split(' ').filter(Boolean);
    const candidates: CustomizationSpeechChoice[] = [];

    for (const [groupIndex, group] of (item.customization_groups ?? []).entries()) {
        for (const option of group.options) {
            let best: CustomizationSpeechChoice | null = null;
            const aliases = [...new Set([option.name, ...option.aliases].map(normalizeCustomizationSpeech))];
            for (const alias of aliases) {
                const aliasWords = alias.split(' ').filter(Boolean);
                const aliasLimit = customizationSpeechDistanceLimit(alias.length);
                const windowSizes = new Set([aliasWords.length]);
                if (aliasWords.length > 1) windowSizes.add(aliasWords.length - 1);
                for (const size of windowSizes) {
                    if (size < 1) continue;
                    for (let start = 0; start + size <= words.length; start += 1) {
                        const phrase = words.slice(start, start + size).join(' ');
                        const score = editDistance(phrase, alias);
                        if (score <= aliasLimit) {
                            const candidate = { groupIndex, name: option.name, position: start, span: size, score };
                            if (
                                !best ||
                                candidate.score < best.score ||
                                (candidate.score === best.score && candidate.span > best.span)
                            ) {
                                best = candidate;
                            }
                        }
                    }

                    if (aliasWords.length > 1 && size === aliasWords.length - 1) {
                        for (let start = 0; start + size <= words.length; start += 1) {
                            const phrase = words.slice(start, start + size).join(' ');
                            for (const aliasWord of aliasWords) {
                                const score = editDistance(phrase, aliasWord) + 2;
                                if (score <= customizationSpeechDistanceLimit(aliasWord.length) + 2) {
                                    const candidate = {
                                        groupIndex,
                                        name: option.name,
                                        position: start,
                                        span: size,
                                        score,
                                    };
                                    if (
                                        !best ||
                                        candidate.score < best.score ||
                                        (candidate.score === best.score && candidate.span > best.span)
                                    ) {
                                        best = candidate;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if (best) candidates.push(best);
        }
    }

    candidates.sort((left, right) => left.position - right.position || left.score - right.score);
    const choices: CustomizationSpeechChoice[] = [];
    const ambiguous: { options: string[] }[] = [];
    let index = 0;
    while (index < candidates.length) {
        const cluster = [candidates[index]!];
        let end = cluster[0]!.position + cluster[0]!.span;
        index += 1;
        while (index < candidates.length && candidates[index]!.position < end) {
            cluster.push(candidates[index]!);
            end = Math.max(end, candidates[index]!.position + candidates[index]!.span);
            index += 1;
        }

        const score = Math.min(...cluster.map((candidate) => candidate.score));
        const bestScore = cluster.filter((candidate) => candidate.score === score);
        const span = Math.max(...bestScore.map((candidate) => candidate.span));
        const best = bestScore.filter((candidate) => candidate.span === span);
        const distinctOptions = [...new Set(best.map((candidate) => candidate.name))];
        if (distinctOptions.length === 1) choices.push(best[0]!);
        else ambiguous.push({ options: distinctOptions });
    }

    return { choices, ambiguous };
}

function normalizeCustomizationSpeech(text: string): string {
    return text
        .toLowerCase()
        .replace(/[^a-z0-9\s]/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

function splitCustomizationDone(text: string): { choicesText: string; done: boolean } {
    const normalized = normalizeCustomizationSpeech(text.replace(/[,;]/g, ' and '));
    const donePhrases = [
        'i am done',
        'i m done',
        'im done',
        'all done',
        'that is all',
        'that s all',
        'thats all',
        'finished',
        'done',
    ];
    for (const phrase of donePhrases) {
        if (normalized === phrase) return { choicesText: '', done: true };
        if (!normalized.endsWith(` ${phrase}`)) continue;

        const choicesText = normalized
            .slice(0, -phrase.length)
            .trim()
            .replace(/\b(?:and|then)$/, '')
            .replace(/^(?:(?:okay|ok|yes|yeah|please|and|then|done)(?:\s+|$))+/, '')
            .trim();
        return { choicesText, done: true };
    }

    return { choicesText: normalized, done: false };
}

function customizationSpeechDistanceLimit(length: number): number {
    if (length <= 4) return 0;
    if (length <= 8) return 1;
    return 2;
}

function editDistance(left: string, right: string): number {
    const previous = Array.from({ length: right.length + 1 }, (_, index) => index);
    for (let leftIndex = 1; leftIndex <= left.length; leftIndex += 1) {
        let diagonal = previous[0]!;
        previous[0] = leftIndex;
        for (let rightIndex = 1; rightIndex <= right.length; rightIndex += 1) {
            const above = previous[rightIndex]!;
            previous[rightIndex] = Math.min(
                previous[rightIndex]! + 1,
                previous[rightIndex - 1]! + 1,
                diagonal + (left[leftIndex - 1] === right[rightIndex - 1] ? 0 : 1),
            );
            diagonal = above;
        }
    }
    return previous[right.length]!;
}

function isCustomizationCancelCommand(text: string): boolean {
    const normalized = text
        .toLowerCase()
        .replace(/[^a-z0-9\s]/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();

    return [
        'cancel',
        'close',
        'dismiss',
        'never mind',
        'nevermind',
        'cancel customization',
        'close customization',
    ].includes(normalized);
}

type OrderItemEditTarget = { kind: 'number'; value: number } | { kind: 'name'; value: string };

function parseOrderItemEditCommand(text: string): OrderItemEditTarget | null {
    const normalized = normalizeCustomizationSpeech(text.replace(/#(\d+)/g, ' $1 '));
    const match = normalized.match(
        /^(?:edit|change|modify|customize)(?: or (?:edit|change|modify|customize))?\s+(.+)$/,
    );
    if (!match) return null;

    const target = match[1]!.replace(/^(?:(?:the|order|menu|item|number)\s+)+/, '').trim();
    if (!target) return null;
    const number = Number(target);
    if (Number.isInteger(number) && number > 0) return { kind: 'number', value: number };

    const spokenNumbers: Record<string, number> = {
        one: 1,
        two: 2,
        three: 3,
        four: 4,
        five: 5,
        six: 6,
        seven: 7,
        eight: 8,
        nine: 9,
        ten: 10,
    };
    if (spokenNumbers[target]) return { kind: 'number', value: spokenNumbers[target]! };
    return { kind: 'name', value: target };
}

function itemNameMatchesEditTarget(line: OrderLine, target: string): boolean {
    const normalizedTarget = normalizeCustomizationSpeech(target);
    const itemName = normalizeCustomizationSpeech(line.name);
    const itemNameAndSize = normalizeCustomizationSpeech(`${line.name} ${line.size ?? ''}`);
    return (
        itemName === normalizedTarget ||
        itemNameAndSize === normalizedTarget ||
        itemName.includes(normalizedTarget) ||
        normalizedTarget.includes(itemName)
    );
}

function splitModifierChoicePhrases(text: string): string[] {
    return text
        .split(/\s+(?:and|then)\s+/)
        .map((phrase) =>
            normalizeCustomizationSpeech(phrase).replace(/^(?:i would like|i want|please|add|with)\s+/, ''),
        )
        .filter(Boolean);
}

function isSubmitOrderCommand(text: string): boolean {
    return /^(?:pay now|submit order|place order)$/.test(normalizeCustomizationSpeech(text));
}

function applyCompletePhraseCorrection(text: string, corrections: CompletePhraseCorrection[]): string {
    const normalizedText = normalizeCustomizationSpeech(text);
    const correction = corrections.find(
        ({ heardPhrase }) => normalizeCustomizationSpeech(heardPhrase) === normalizedText,
    );
    return correction?.replacementPhrase ?? text;
}

function parseCustomizationRemoval(text: string): string | null {
    const match = normalizeCustomizationSpeech(text).match(/^(?:remove|without|hold|no)\s+(.+)$/);
    return match?.[1]?.replace(/^the\s+/, '') ?? null;
}

async function postCommand<T>(
    url: string,
    text: string,
    editLine: OrderLine | null = null,
    customizationComplete = false,
): Promise<CommandResponse<T>> {
    return postJson<CommandResponse<T>>(url, {
        text,
        ...(customizationComplete ? { customization_complete: true } : {}),
        ...(editLine
            ? {
                  edit_line: {
                      item_id: editLine.item_id,
                      size: editLine.size,
                      add: editLine.add,
                      remove: editLine.remove,
                      customization_quantities: editLine.customization_quantities ?? {},
                      patty_count: editLine.patty_count ?? null,
                  },
              }
            : {}),
    });
}

async function postJson<T>(url: string, body: unknown): Promise<T> {
    const token = document.querySelector<HTMLMetaElement>('meta[name="csrf-token"]')?.content;
    const response = await fetch(url, {
        method: 'POST',
        credentials: 'same-origin',
        headers: {
            Accept: 'application/json',
            'Content-Type': 'application/json',
            ...(token ? { 'X-CSRF-TOKEN': token } : {}),
        },
        body: JSON.stringify(body),
    });
    const payload = (await response.json()) as T & { error?: string };
    if (!response.ok) {
        throw new Error(payload.error ?? `Request failed (${response.status}).`);
    }
    return payload;
}

async function getJson<T>(url: string): Promise<T> {
    const response = await fetch(url, {
        credentials: 'same-origin',
        headers: { Accept: 'application/json' },
    });
    const payload = (await response.json()) as T & { error?: string };
    if (!response.ok) {
        throw new Error(payload.error ?? `Request failed (${response.status}).`);
    }
    return payload;
}

function money(value: number): string {
    return new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(value);
}

function errorMessage(reason: unknown): string {
    return reason instanceof Error ? reason.message : 'Something went wrong.';
}
