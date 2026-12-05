export function menuSectionKey(category: string, kind: string): string {
    return category === 'food' || category === 'drink' ? kind : category;
}

export function menuSectionTitle(key: string): string {
    if (key === 'burger') return 'Burgers';
    if (key === 'side') return 'Sides';
    if (key === 'drink') return 'Drinks';
    return key;
}

export function compareMenuText(left: string, right: string): number {
    return left.localeCompare(right, 'en', { sensitivity: 'base', numeric: true });
}

export function compareOrderInGroup(left: number | null | undefined, right: number | null | undefined): number {
    if (left == null) return right == null ? 0 : 1;
    if (right == null) return -1;
    return left - right;
}

export function moveNoneOptionsLast<T extends { name: string }>(options: readonly T[]): T[] {
    return [
        ...options.filter((option) => option.name.trim().toLowerCase() !== 'none'),
        ...options.filter((option) => option.name.trim().toLowerCase() === 'none'),
    ];
}
