import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

interface Restaurant {
    id: number;
    name: string;
    slug: string;
    tax_rate: string | number;
    active: boolean;
}

interface Props {
    restaurants: Restaurant[];
    can_create_restaurant: boolean;
    can_manage_users: boolean;
}

export default function Index({ restaurants, can_create_restaurant, can_manage_users }: Props) {
    const form = useForm({
        name: '',
        slug: '',
        tax_rate: '0.0800',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/admin/restaurants');
    }

    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">Administration</p>
                    <h1 className="mt-2 text-3xl font-bold">Restaurants</h1>
                </div>
                <div className="flex flex-wrap gap-3">
                    {can_manage_users && (
                        <Link
                            href="/admin/users"
                            className="flex min-h-11 items-center rounded-md border border-zinc-300 px-4 font-semibold"
                        >
                            Manage users
                        </Link>
                    )}
                    <button
                        type="button"
                        onClick={() => router.post('/logout')}
                        className="min-h-11 rounded-md border border-zinc-300 px-4 font-semibold"
                    >
                        Sign out
                    </button>
                </div>
            </header>

            {can_create_restaurant && (
                <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                    <h2 className="text-xl font-bold">Create restaurant</h2>
                    <form onSubmit={submit} className="mt-4 grid gap-4 sm:grid-cols-2">
                        <div>
                            <label htmlFor="name" className="block text-sm font-medium">
                                Restaurant name
                            </label>
                            <input
                                id="name"
                                required
                                maxLength={255}
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                            />
                            {form.errors.name && <p className="mt-1 text-sm text-red-700">{form.errors.name}</p>}
                        </div>
                        <div>
                            <label htmlFor="slug" className="block text-sm font-medium">
                                URL slug
                            </label>
                            <input
                                id="slug"
                                required
                                maxLength={255}
                                pattern="[A-Za-z0-9_-]+"
                                value={form.data.slug}
                                onChange={(event) => form.setData('slug', event.target.value)}
                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                                placeholder="example-burgers"
                            />
                            {form.errors.slug && <p className="mt-1 text-sm text-red-700">{form.errors.slug}</p>}
                        </div>
                        <div>
                            <label htmlFor="tax_rate" className="block text-sm font-medium">
                                Tax rate (decimal, e.g. 0.0825)
                            </label>
                            <input
                                id="tax_rate"
                                type="number"
                                min="0"
                                max="1"
                                step="0.0001"
                                required
                                value={form.data.tax_rate}
                                onChange={(event) => form.setData('tax_rate', event.target.value)}
                                className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                            />
                            {form.errors.tax_rate && (
                                <p className="mt-1 text-sm text-red-700">{form.errors.tax_rate}</p>
                            )}
                        </div>
                        <div className="flex items-end">
                            <button
                                type="submit"
                                disabled={form.processing}
                                className="min-h-11 w-full rounded-md bg-orange-700 px-4 font-semibold text-white disabled:opacity-50"
                            >
                                {form.processing ? 'Creating…' : 'Create restaurant'}
                            </button>
                        </div>
                    </form>
                </section>
            )}

            <section>
                <h2 className="text-xl font-bold">Existing restaurants</h2>
                {restaurants.length === 0 ? (
                    <p className="mt-3 rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                        No restaurants yet.
                    </p>
                ) : (
                    <ul className="mt-4 divide-y divide-zinc-200 rounded-xl border border-orange-200 bg-white">
                        {restaurants.map((restaurant) => (
                            <li key={restaurant.id} className="flex flex-wrap items-center justify-between gap-3 p-4">
                                <div>
                                    <h3 className="font-semibold">{restaurant.name}</h3>
                                    <p className="text-sm text-zinc-600">/{restaurant.slug}</p>
                                </div>
                                <div className="flex flex-wrap gap-4">
                                    <Link
                                        href={`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/orders`}
                                        className="font-semibold text-orange-800 underline"
                                    >
                                        Recent orders
                                    </Link>
                                    <Link
                                        href={`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus`}
                                        className="font-semibold text-orange-800 underline"
                                    >
                                        Manage menus
                                    </Link>
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </section>
        </main>
    );
}
