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
    status: 'submitted' | 'completed' | 'cancelled';
    items: OrderLine[];
    created_at: string;
}

interface Props {
    restaurant: {
        name: string;
        slug: string;
    };
    orders: HistoricalOrder[];
    statusFilter: 'all' | 'submitted' | 'completed' | 'cancelled';
}

export default function Orders({ restaurant, orders, statusFilter }: Props) {
    const menusUrl = `/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus`;
    const ordersUrl = `/admin/restaurants/${encodeURIComponent(restaurant.slug)}/orders`;
    const filters = [
        ['all', 'All'],
        ['submitted', 'Submitted'],
        ['completed', 'Completed'],
        ['cancelled', 'Cancelled'],
    ] as const;

    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">Order history</p>
                    <h1 className="mt-2 text-3xl font-bold">{restaurant.name}</h1>
                    <p className="mt-2 text-zinc-600">Showing up to 100 most recent orders for the selected status.</p>
                </div>
                <button
                    type="button"
                    onClick={() => router.post('/logout')}
                    className="min-h-11 rounded-md border border-zinc-300 px-4 font-semibold"
                >
                    Sign out
                </button>
            </header>

            <nav aria-label="Filter orders by status" className="flex flex-wrap gap-2">
                {filters.map(([status, label]) => (
                    <Link
                        key={status}
                        href={status === 'all' ? ordersUrl : `${ordersUrl}?status=${status}`}
                        aria-current={statusFilter === status ? 'page' : undefined}
                        className={`flex min-h-11 items-center rounded-md border px-4 font-semibold ${
                            statusFilter === status
                                ? 'border-orange-700 bg-orange-700 text-white'
                                : 'border-zinc-300 bg-white text-zinc-800'
                        }`}
                    >
                        {label}
                    </Link>
                ))}
            </nav>

            {orders.length === 0 ? (
                <p className="rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                    No orders found for this status.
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
                                            : order.status === 'completed'
                                              ? 'bg-blue-100 text-blue-800'
                                              : 'bg-zinc-100 text-zinc-700'
                                    }`}
                                >
                                    {order.status[0].toUpperCase() + order.status.slice(1)}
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
                            {order.status === 'submitted' && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(
                                            `${ordersUrl}/${order.id}/complete${
                                                statusFilter === 'all' ? '' : `?status=${statusFilter}`
                                            }`,
                                        )
                                    }
                                    className="mt-4 min-h-11 rounded-md bg-emerald-700 px-4 font-semibold text-white hover:bg-emerald-800"
                                >
                                    Mark as Completed
                                </button>
                            )}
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
