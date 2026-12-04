import { Link } from '@inertiajs/react';

import VoiceNavigation from '../../components/VoiceNavigation';

interface MenuChoice {
    name: string;
    slug: string;
}

interface RestaurantChoice {
    name: string;
    slug: string;
    menus: MenuChoice[];
}

interface Props {
    restaurants: RestaurantChoice[];
    voiceSilenceTimeoutMs: number;
    voiceSilencePollIntervalMs: number;
    voiceMaxSegmentDurationMs: number;
}

export default function Index({
    restaurants,
    voiceSilenceTimeoutMs,
    voiceSilencePollIntervalMs,
    voiceMaxSegmentDurationMs,
}: Props) {
    return (
        <main className="mx-auto min-h-screen max-w-5xl space-y-8 px-4 py-10 text-zinc-900">
            <header>
                <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">
                    Restaurants and Menus
                </p>
                <h1 className="mt-2 text-3xl font-bold">Choose a restaurant and menu</h1>
                <Link href="/admin/restaurants" className="mt-3 inline-block font-semibold text-orange-800 underline">
                    Admin sign in
                </Link>
            </header>

            <VoiceNavigation
                restaurants={restaurants}
                voiceSilenceTimeoutMs={voiceSilenceTimeoutMs}
                voiceSilencePollIntervalMs={voiceSilencePollIntervalMs}
                voiceMaxSegmentDurationMs={voiceMaxSegmentDurationMs}
            />

            {restaurants.length === 0 ? (
                <p className="rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                    No active restaurants or menus are available.
                </p>
            ) : (
                <div className="grid gap-5 sm:grid-cols-2">
                    {restaurants.map((restaurant) => (
                        <section
                            key={restaurant.slug}
                            className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm"
                        >
                            <h2 className="text-xl font-bold">{restaurant.name}</h2>
                            {restaurant.menus.length === 0 ? (
                                <p className="mt-3 text-sm text-zinc-600">No active menus are available.</p>
                            ) : (
                                <ul className="mt-4 space-y-2">
                                    {restaurant.menus.map((menu) => (
                                        <li key={menu.slug}>
                                            <Link
                                                href={`/restaurants/${encodeURIComponent(restaurant.slug)}/menus/${encodeURIComponent(menu.slug)}`}
                                                className="font-semibold text-orange-800 underline"
                                            >
                                                {menu.name}
                                            </Link>
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </section>
                    ))}
                </div>
            )}
        </main>
    );
}
