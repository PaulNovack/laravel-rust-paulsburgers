import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

interface Restaurant {
    name: string;
    slug: string;
}

interface Menu {
    id: number;
    name: string;
    slug: string;
    active: boolean;
}

interface Props {
    restaurant: Restaurant;
    menus: Menu[];
}

export default function Menus({ restaurant, menus }: Props) {
    const form = useForm({
        name: '',
        slug: '',
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post(`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus`);
    }

    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">
                        Menu administration
                    </p>
                    <h1 className="mt-2 text-3xl font-bold">{restaurant.name}</h1>
                </div>
                <div className="flex flex-wrap gap-3">
                    <Link
                        href={`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/orders`}
                        className="flex min-h-11 items-center rounded-md border border-zinc-300 px-4 font-semibold"
                    >
                        Recent orders
                    </Link>
                    <button
                        type="button"
                        onClick={() => router.post('/logout')}
                        className="min-h-11 rounded-md border border-zinc-300 px-4 font-semibold"
                    >
                        Sign out
                    </button>
                </div>
            </header>

            <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
                <h2 className="text-xl font-bold">Create menu</h2>
                <p className="mt-1 text-sm text-zinc-600">New menus use the app’s standard theme and start active.</p>
                <form onSubmit={submit} className="mt-4 grid gap-4 sm:grid-cols-2">
                    <div>
                        <label htmlFor="name" className="block text-sm font-medium">
                            Menu name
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
                            placeholder="dinner-menu"
                        />
                        {form.errors.slug && <p className="mt-1 text-sm text-red-700">{form.errors.slug}</p>}
                    </div>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="min-h-11 rounded-md bg-orange-700 px-4 font-semibold text-white disabled:opacity-50 sm:col-span-2"
                    >
                        {form.processing ? 'Creating…' : 'Create menu'}
                    </button>
                </form>
            </section>

            <section>
                <h2 className="text-xl font-bold">Menus</h2>
                {menus.length === 0 ? (
                    <p className="mt-3 rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                        No menus yet. Create one above.
                    </p>
                ) : (
                    <ul className="mt-4 divide-y divide-zinc-200 rounded-xl border border-orange-200 bg-white">
                        {menus.map((menu) => (
                            <li key={menu.id} className="flex flex-wrap items-center justify-between gap-3 p-4">
                                <div>
                                    <h3 className="font-semibold">{menu.name}</h3>
                                    <p className="text-sm text-zinc-600">/{menu.slug}</p>
                                </div>
                                <div className="flex flex-wrap items-center gap-4">
                                    <Link
                                        href={`/admin/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${menu.id}/edit`}
                                        className="font-semibold text-orange-800 underline"
                                    >
                                        Open menu
                                    </Link>
                                    <Link
                                        href={`/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}`}
                                        className="text-sm font-medium text-zinc-700 underline"
                                    >
                                        View menu
                                    </Link>
                                    <Link
                                        href={`/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}/rotate`}
                                        target="_blank"
                                        rel="noreferrer"
                                        className="text-sm font-medium text-zinc-700 underline"
                                    >
                                        Rotation page
                                    </Link>
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </section>

            <Link href="/admin/restaurants" className="inline-block font-semibold text-orange-800 underline">
                Back to restaurants
            </Link>
        </main>
    );
}
