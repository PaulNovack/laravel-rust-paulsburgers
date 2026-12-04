import { Link, router } from '@inertiajs/react';

interface OrderLine {
    item_id: number;
    name: string;
    size: string | null;
    quantity: number;
    price: string | number;
    add: string[];
    remove: string[];
    customization_quantities?: Record<string, number>;
    patty_count?: number | null;
}

interface HistoricalOrder {
    id: number;
    menu_name: string;
    status: 'submitted' | 'cancelled';
    items: OrderLine[];
    created_at: string;
}

interface Props {
    restaurant: {
        name: string;
        slug: string;
    };
    orders: HistoricalOrder[];
}

export default function Orders({ restaurant, orders }: Props) {
    const menusUrl = `/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus`;

    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">Order history</p>
                    <h1 className="mt-2 text-3xl font-bold">{restaurant.name}</h1>
                    <p className="mt-2 text-zinc-600">Showing the 100 most recent orders.</p>
                </div>
                <button
                    type="button"
                    onClick={() => router.post('/logout')}
                    className="min-h-11 rounded-md border border-zinc-300 px-4 font-semibold"
                >
                    Sign out
                </button>
            </header>

            {orders.length === 0 ? (
                <p className="rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                    No submitted or cancelled orders yet.
                </p>
            ) : (
                <ul className="space-y-4">
                    {orders.map((order) => (
                        <li key={order.id} className="rounded-xl border border-orange-200 bg-white p-5 shadow-sm">
                            <div className="flex flex-wrap items-start justify-between gap-3">
                                <div>
                                    <h2 className="text-xl font-bold">Order #{order.id}</h2>
                                    <p className="mt-1 text-sm text-zinc-600">
                                        {order.menu_name} · {order.created_at.replace('T', ' ').replace('Z', ' UTC')}
                                    </p>
                                </div>
                                <span
                                    className={`rounded-full px-3 py-1 text-sm font-semibold ${
                                        order.status === 'submitted'
                                            ? 'bg-emerald-100 text-emerald-800'
                                            : 'bg-zinc-100 text-zinc-700'
                                    }`}
                                >
                                    {order.status === 'submitted' ? 'Submitted' : 'Cancelled'}
                                </span>
                            </div>
                            <ul className="mt-4 divide-y divide-zinc-200">
                                {order.items.map((line, index) => (
                                    <li key={`${line.item_id}-${line.size ?? 'regular'}-${index}`} className="py-3">
                                        <div className="flex justify-between gap-4">
                                            <span>
                                                {line.quantity} × {line.name}
                                                {line.size ? ` (${line.size})` : ''}
                                            </span>
                                            <span className="shrink-0">
                                                {money(Number(line.price) * line.quantity)}
                                            </span>
                                        </div>
                                        {(formatQuantitySummary(line) ||
                                            line.add.length > 0 ||
                                            line.remove.length > 0) && (
                                            <p className="mt-1 text-sm text-zinc-600">
                                                {[
                                                    formatQuantitySummary(line),
                                                    line.add.length > 0 ? `Add: ${line.add.join(', ')}` : '',
                                                    line.remove.length > 0 ? `No: ${line.remove.join(', ')}` : '',
                                                ]
                                                    .filter(Boolean)
                                                    .join(' · ')}
                                            </p>
                                        )}
                                    </li>
                                ))}
                            </ul>
                        </li>
                    ))}
                </ul>
            )}

            <div className="flex flex-wrap gap-4">
                <Link href={menusUrl} className="font-semibold text-orange-800 underline">
                    Manage menus
                </Link>
                <Link href="/admin/restaurants" className="font-semibold text-orange-800 underline">
                    Back to restaurants
                </Link>
            </div>
        </main>
    );
}

function formatQuantitySummary(line: OrderLine): string {
    const quantities = Object.entries(line.customization_quantities ?? {}).map(
        ([name, quantity]) => `${name}: ${quantity}`,
    );
    if (
        line.patty_count != null &&
        !Object.keys(line.customization_quantities ?? {}).some((name) => /beef.*padd|beef.*patt/i.test(name))
    ) {
        quantities.push(`Beef patties: ${line.patty_count}`);
    }
    return quantities.join(', ');
}

function money(amount: number): string {
    return new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(amount);
}
