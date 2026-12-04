export interface QuantityCustomizationOption {
    name: string;
    aliases?: string[];
    allow_multiple?: boolean;
    min_quantity?: number;
    max_quantity?: number;
}

export interface QuantityCustomizationGroup {
    options: QuantityCustomizationOption[];
}

export type CustomizationQuantities = Record<string, number>;

export function isQuantityOption(option: QuantityCustomizationOption): boolean {
    return option.allow_multiple === true;
}

export function quantityMinimum(option: QuantityCustomizationOption): number {
    return option.min_quantity ?? 0;
}

export function quantityMaximum(option: QuantityCustomizationOption): number {
    return option.max_quantity ?? 1;
}

export function defaultCustomizationQuantities(
    toppings: string[],
    groups: QuantityCustomizationGroup[],
): CustomizationQuantities {
    const quantities: CustomizationQuantities = {};
    for (const option of groups.flatMap((group) => group.options).filter(isQuantityOption)) {
        quantities[option.name] = quantityMinimum(option);
    }

    for (const topping of toppings) {
        const parsed = parseCustomizationQuantityText(topping);
        const match = matchCustomizationOption(parsed.optionText, groups);
        if (!match || !isQuantityOption(match.option)) continue;
        const quantity = parsed.quantity ?? 1;
        if (quantity < quantityMinimum(match.option) || quantity > quantityMaximum(match.option)) continue;
        quantities[match.option.name] = Math.max(
            quantities[match.option.name] ?? quantityMinimum(match.option),
            quantity,
        );
    }

    return quantities;
}

export function matchCustomizationOption(
    text: string,
    groups: QuantityCustomizationGroup[],
): { groupIndex: number; option: QuantityCustomizationOption } | null {
    const phrase = normalizeCustomizationName(text);
    if (!phrase) return null;
    const phraseVariants = customizationNameVariants(phrase);

    const candidates = groups.flatMap((group, groupIndex) =>
        group.options.map((option) => {
            const score = [option.name, ...(option.aliases ?? [])]
                .flatMap(customizationNameVariants)
                .flatMap((alias) =>
                    phraseVariants.map((phraseVariant) => customizationPhraseDistance(phraseVariant, alias)),
                )
                .reduce((best, current) => Math.min(best, current), Number.MAX_SAFE_INTEGER);
            return { groupIndex, option, score };
        }),
    );
    const threshold = phrase.length <= 4 ? 0 : phrase.length <= 8 ? 1 : 2;
    const bestScore = candidates
        .map((candidate) => candidate.score)
        .filter((score) => score <= threshold)
        .sort((left, right) => left - right)[0];
    if (bestScore === undefined) return null;

    const best = candidates.filter((candidate) => candidate.score === bestScore);
    const first = best[0];
    if (
        !first ||
        best.some(
            (candidate) =>
                normalizeCustomizationName(candidate.option.name) !== normalizeCustomizationName(first.option.name),
        )
    ) {
        return null;
    }
    return first;
}

export function parseCustomizationQuantityRequest(
    text: string,
    groups: QuantityCustomizationGroup[],
    currentQuantities: CustomizationQuantities,
    defaultQuantities: CustomizationQuantities,
): { option: QuantityCustomizationOption; quantity: number } | null {
    const parsed = parseCustomizationQuantityText(text);
    const action = /^(increase|add|more)\b/.test(parsed.optionText)
        ? 'increase'
        : /^(decrease|less)\b/.test(parsed.optionText)
          ? 'decrease'
          : /^(remove|without|hold|no)\b/.test(parsed.optionText)
            ? 'remove'
            : /^(set)\b/.test(parsed.optionText)
              ? 'set'
              : null;
    const optionText = parsed.optionText.replace(
        /^(?:increase|add|more|decrease|less|remove|without|hold|no|set)\s+/,
        '',
    );
    const match = matchCustomizationOption(optionText, groups);
    if (!match || !isQuantityOption(match.option)) return null;

    const option = match.option;
    const defaultQuantity = defaultQuantities[option.name] ?? quantityMinimum(option);
    const currentQuantity = currentQuantities[option.name] ?? defaultQuantity;
    let quantity = parsed.quantity ?? currentQuantity + 1;
    if (action === 'increase' && parsed.quantity === null) quantity = currentQuantity + 1;
    if (action === 'decrease' && parsed.quantity === null) quantity = currentQuantity - 1;
    if (action === 'remove') quantity = quantityMinimum(option);
    if (quantity < quantityMinimum(option) || quantity > quantityMaximum(option)) return null;
    return { option, quantity };
}

export function normalizeCustomizationName(name: string): string {
    return name
        .toLowerCase()
        .replace(/[^a-z0-9\s]/g, ' ')
        .replace(/\s+/g, ' ')
        .trim();
}

export function parseCustomizationQuantityText(text: string): { optionText: string; quantity: number | null } {
    let phrase = normalizeCustomizationName(text);
    let quantity: number | null = null;
    const action = phrase.match(/^(?:increase|add|more|decrease|less|remove|without|hold|no|set)\s+/);
    const prefix = action?.[0] ?? '';
    if (prefix) phrase = phrase.slice(prefix.length);

    const words: Record<string, number> = {
        zero: 0,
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
    const numberPattern = '(zero|one|two|three|four|five|six|seven|eight|nine|ten|\\d+)';
    const leading = phrase.match(new RegExp(`^${numberPattern}\\s+(.+)$`));
    const trailing = phrase.match(new RegExp(`^(.+?)\\s+(?:times?|x)\\s+${numberPattern}$`));
    const target = phrase.match(new RegExp(`^(.+?)\\s+to\\s+${numberPattern}$`));
    const number = (word: string): number | null => {
        const named = words[word];
        if (named !== undefined) return named;
        const parsed = Number(word);
        return Number.isInteger(parsed) && parsed >= 0 ? parsed : null;
    };

    if (leading) {
        quantity = number(leading[1]!);
        phrase = leading[2]!;
    } else if (trailing) {
        quantity = number(trailing[2]!);
        phrase = trailing[1]!;
    } else if (target) {
        quantity = number(target[2]!);
        phrase = target[1]!;
    }

    return { optionText: `${prefix}${phrase}`.trim(), quantity };
}

function editDistance(left: string, right: string): number {
    const previous = Array.from({ length: right.length + 1 }, (_, index) => index);
    for (let row = 1; row <= left.length; row += 1) {
        let diagonal = previous[0]!;
        previous[0] = row;
        for (let column = 1; column <= right.length; column += 1) {
            const above = previous[column]!;
            previous[column] = Math.min(
                previous[column]! + 1,
                previous[column - 1]! + 1,
                diagonal + (left[row - 1] === right[column - 1] ? 0 : 1),
            );
            diagonal = above;
        }
    }
    return previous[right.length]!;
}

function customizationPhraseDistance(phrase: string, alias: string): number {
    if (phrase === alias || phrase.includes(alias) || alias.includes(phrase)) return 0;
    const phraseWords = phrase.split(' ');
    const aliasWords = alias.split(' ');
    let best = editDistance(phrase, alias);
    for (
        let size = Math.max(1, aliasWords.length - 1);
        size <= Math.min(phraseWords.length, aliasWords.length + 1);
        size += 1
    ) {
        for (let start = 0; start + size <= phraseWords.length; start += 1) {
            best = Math.min(best, editDistance(phraseWords.slice(start, start + size).join(' '), alias));
        }
    }
    return best;
}

function customizationNameVariants(name: string): string[] {
    const normalized = normalizeCustomizationName(name);
    const singularized = normalized
        .split(' ')
        .map((word) => {
            if (word.length > 4 && word.endsWith('ies')) return `${word.slice(0, -3)}y`;
            if (word.length > 3 && word.endsWith('s') && !/(ss|us|is)$/.test(word)) return word.slice(0, -1);
            return word;
        })
        .join(' ');

    return [...new Set([normalized, singularized])];
}
