import { Link, router, useForm } from '@inertiajs/react';
import { type FormEvent } from 'react';

interface Restaurant {
    id: number;
    name: string;
    slug: string;
}

interface ManagedUser {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
    restaurant_ids: number[];
}

interface Props {
    users: ManagedUser[];
    restaurants: Restaurant[];
}

function CreateRestaurantAdmin({ restaurants }: { restaurants: Restaurant[] }) {
    const form = useForm({
        name: '',
        email: '',
        password: '',
        restaurant_ids: [] as number[],
    });

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post('/admin/users');
    }

    function toggleRestaurant(id: number) {
        const selected = form.data.restaurant_ids.includes(id)
            ? form.data.restaurant_ids.filter((selectedId) => selectedId !== id)
            : [...form.data.restaurant_ids, id];
        form.setData('restaurant_ids', selected);
    }

    return (
        <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm">
            <h2 className="text-xl font-bold">Create restaurant admin</h2>
            <p className="mt-1 text-sm text-zinc-600">
                The account can manage menus only for the restaurants selected here.
            </p>
            <form onSubmit={submit} className="mt-4 grid gap-4 sm:grid-cols-2">
                <div>
                    <label htmlFor="name" className="block text-sm font-medium">
                        Name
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
                    <label htmlFor="email" className="block text-sm font-medium">
                        Email
                    </label>
                    <input
                        id="email"
                        type="email"
                        autoComplete="email"
                        required
                        maxLength={255}
                        value={form.data.email}
                        onChange={(event) => form.setData('email', event.target.value)}
                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                    />
                    {form.errors.email && <p className="mt-1 text-sm text-red-700">{form.errors.email}</p>}
                </div>
                <div className="sm:col-span-2">
                    <label htmlFor="password" className="block text-sm font-medium">
                        Initial password (at least 12 characters)
                    </label>
                    <input
                        id="password"
                        type="password"
                        autoComplete="new-password"
                        minLength={12}
                        maxLength={72}
                        required
                        value={form.data.password}
                        onChange={(event) => form.setData('password', event.target.value)}
                        className="mt-1 min-h-11 w-full rounded-md border border-zinc-300 px-3"
                    />
                    {form.errors.password && <p className="mt-1 text-sm text-red-700">{form.errors.password}</p>}
                </div>
                <fieldset className="sm:col-span-2">
                    <legend className="text-sm font-medium">Restaurant access</legend>
                    {restaurants.length === 0 ? (
                        <p className="mt-2 text-sm text-zinc-600">Create a restaurant before adding an admin.</p>
                    ) : (
                        <div className="mt-2 grid gap-2 sm:grid-cols-2">
                            {restaurants.map((restaurant) => (
                                <label key={restaurant.id} className="flex items-center gap-2 rounded-md border p-3">
                                    <input
                                        type="checkbox"
                                        checked={form.data.restaurant_ids.includes(restaurant.id)}
                                        onChange={() => toggleRestaurant(restaurant.id)}
                                        className="size-4 accent-orange-700"
                                    />
                                    <span>
                                        {restaurant.name}
                                        <span className="ml-1 text-sm text-zinc-500">({restaurant.slug})</span>
                                    </span>
                                </label>
                            ))}
                        </div>
                    )}
                    {form.errors.restaurant_ids && (
                        <p className="mt-1 text-sm text-red-700">{form.errors.restaurant_ids}</p>
                    )}
                </fieldset>
                <button
                    type="submit"
                    disabled={form.processing || restaurants.length === 0}
                    className="min-h-11 rounded-md bg-orange-700 px-4 font-semibold text-white disabled:opacity-50 sm:col-span-2"
                >
                    {form.processing ? 'Creating…' : 'Create restaurant admin'}
                </button>
            </form>
        </section>
    );
}

function RestaurantAssignments({ user, restaurants }: { user: ManagedUser; restaurants: Restaurant[] }) {
    const form = useForm({ restaurant_ids: user.restaurant_ids });

    function toggleRestaurant(id: number) {
        const selected = form.data.restaurant_ids.includes(id)
            ? form.data.restaurant_ids.filter((selectedId) => selectedId !== id)
            : [...form.data.restaurant_ids, id];
        form.setData('restaurant_ids', selected);
    }

    function submit(event: FormEvent<HTMLFormElement>) {
        event.preventDefault();
        form.post(`/admin/users/${user.id}/restaurants`, { preserveScroll: true });
    }

    return (
        <li className="p-4">
            <div className="flex flex-wrap items-start justify-between gap-3">
                <div>
                    <h3 className="font-semibold">{user.name}</h3>
                    <p className="text-sm text-zinc-600">{user.email}</p>
                </div>
                {user.is_admin && (
                    <span className="rounded-full bg-orange-100 px-3 py-1 text-sm font-semibold text-orange-900">
                        All-restaurant admin
                    </span>
                )}
            </div>
            {!user.is_admin && (
                <form onSubmit={submit} className="mt-4">
                    <fieldset>
                        <legend className="text-sm font-medium">Restaurant access</legend>
                        {restaurants.length === 0 ? (
                            <p className="mt-2 text-sm text-zinc-600">No restaurants available.</p>
                        ) : (
                            <div className="mt-2 grid gap-2 sm:grid-cols-2">
                                {restaurants.map((restaurant) => (
                                    <label
                                        key={restaurant.id}
                                        className="flex items-center gap-2 rounded-md border p-3"
                                    >
                                        <input
                                            type="checkbox"
                                            checked={form.data.restaurant_ids.includes(restaurant.id)}
                                            onChange={() => toggleRestaurant(restaurant.id)}
                                            className="size-4 accent-orange-700"
                                        />
                                        <span>
                                            {restaurant.name}
                                            <span className="ml-1 text-sm text-zinc-500">({restaurant.slug})</span>
                                        </span>
                                    </label>
                                ))}
                            </div>
                        )}
                    </fieldset>
                    <div className="mt-3 flex flex-wrap items-center gap-3">
                        <button
                            type="submit"
                            disabled={form.processing}
                            className="min-h-10 rounded-md bg-orange-700 px-4 font-semibold text-white disabled:opacity-50"
                        >
                            {form.processing ? 'Saving…' : 'Save restaurant access'}
                        </button>
                        <p className="text-sm text-zinc-600">
                            {form.data.restaurant_ids.length === 0
                                ? 'No restaurant access'
                                : `${form.data.restaurant_ids.length} restaurant${form.data.restaurant_ids.length === 1 ? '' : 's'} selected`}
                        </p>
                    </div>
                </form>
            )}
        </li>
    );
}

export default function Index({ users, restaurants }: Props) {
    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header className="flex flex-wrap items-start justify-between gap-4">
                <div>
                    <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">Administration</p>
                    <h1 className="mt-2 text-3xl font-bold">User access</h1>
                </div>
                <div className="flex flex-wrap gap-3">
                    <Link
                        href="/admin/restaurants"
                        className="flex min-h-11 items-center rounded-md border border-zinc-300 px-4 font-semibold"
                    >
                        Restaurants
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

            <CreateRestaurantAdmin restaurants={restaurants} />

            <section>
                <h2 className="text-xl font-bold">Existing accounts</h2>
                {users.length === 0 ? (
                    <p className="mt-3 rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                        No user accounts yet.
                    </p>
                ) : (
                    <ul className="mt-4 divide-y divide-zinc-200 rounded-xl border border-orange-200 bg-white">
                        {users.map((user) => (
                            <RestaurantAssignments key={user.id} user={user} restaurants={restaurants} />
                        ))}
                    </ul>
                )}
            </section>
        </main>
    );
}
