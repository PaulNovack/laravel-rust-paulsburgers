import { Link } from '@inertiajs/react';

import VoiceNavigation from '../../components/VoiceNavigation';
import { KioskFitWarning, useKioskViewport } from '../../kioskViewport';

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
    voiceServicesEnabled: boolean;
    voiceSilenceTimeoutMs: number;
    voiceSilencePollIntervalMs: number;
    voiceMaxSegmentDurationMs: number;
}

export default function Index({
    restaurants,
    voiceServicesEnabled,
    voiceSilenceTimeoutMs,
    voiceSilencePollIntervalMs,
    voiceMaxSegmentDurationMs,
}: Props) {
    const { pageRef, hasOverflow } = useKioskViewport();

    return (
        <main
            ref={pageRef}
            className="bj-kiosk-viewport mx-auto flex w-full max-w-screen-2xl flex-col gap-4 px-4 py-4 text-zinc-900"
        >
            <KioskFitWarning visible={hasOverflow} />
            <header data-kiosk-fit-check className="shrink-0">
                <p className="text-sm font-semibold uppercase tracking-[0.2em] text-orange-700">
                    Restaurants and Menus
                </p>
                <h1 className="mt-2 text-3xl font-bold">Choose a restaurant and menu</h1>
                <Link href="/admin/restaurants" className="mt-3 inline-block font-semibold text-orange-800 underline">
                    Admin sign in
                </Link>
            </header>

            {voiceServicesEnabled && (
                <div data-kiosk-fit-check className="shrink-0">
                    <VoiceNavigation
                        restaurants={restaurants}
                        voiceSilenceTimeoutMs={voiceSilenceTimeoutMs}
                        voiceSilencePollIntervalMs={voiceSilencePollIntervalMs}
                        voiceMaxSegmentDurationMs={voiceMaxSegmentDurationMs}
                    />
                </div>
            )}

            {restaurants.length === 0 ? (
                <p data-kiosk-fit-check className="rounded-xl border border-orange-200 bg-white p-5 text-zinc-700">
                    No active restaurants or menus are available.
                </p>
            ) : (
                <div data-kiosk-fit-check className="grid min-h-0 flex-1 gap-4 overflow-hidden sm:grid-cols-2">
                    {restaurants.map((restaurant) => (
                        <section
                            key={restaurant.slug}
                            data-kiosk-fit-check
                            className="min-h-0 overflow-hidden rounded-2xl border border-orange-200 bg-white p-4 shadow-sm"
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
