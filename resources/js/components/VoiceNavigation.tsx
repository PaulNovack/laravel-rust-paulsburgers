import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import { isNonSpeechTranscription, transcribeAudio } from '../voice';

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

interface Destination {
    restaurant: RestaurantChoice;
    menu: MenuChoice;
    aliases: string[];
}

interface DestinationMatch {
    destinations: Destination[];
}

const restaurantVoiceAliases: Record<string, string[]> = {
    'pauls-burgers': [],
    'nonas-italian-grill': ['nona', 'nona italian grill', 'nonus italian grill'],
};

export default function VoiceNavigation({
    restaurants,
    voiceSilenceTimeoutMs,
    voiceSilencePollIntervalMs,
    voiceMaxSegmentDurationMs,
}: Props) {
    const [status, setStatus] = useState('Starting voice selection...');
    const [heard, setHeard] = useState('');
    const pendingRestaurant = useRef<RestaurantChoice | null>(null);
    const pendingSpeechOnly = useRef(false);

    useEffect(() => {
        let active = true;
        let stream: MediaStream | null = null;
        let audioContext: AudioContext | null = null;
        let recorder: MediaRecorder | null = null;
        let silenceMonitor: number | null = null;

        async function startListening() {
            try {
                stream = await navigator.mediaDevices.getUserMedia({
                    audio: { channelCount: 1, noiseSuppression: true, echoCancellation: true },
                });
                if (!active) {
                    stream.getTracks().forEach((track) => track.stop());
                    return;
                }

                audioContext = new AudioContext();
                await audioContext.resume();
                if (!active) return;

                const analyser = audioContext.createAnalyser();
                analyser.fftSize = 1024;
                audioContext.createMediaStreamSource(stream).connect(analyser);
                setStatus('Listening. Say “Go to” followed by a restaurant or menu name.');

                function startSegment() {
                    if (!active || !stream) return;

                    try {
                        const segmentRecorder = new MediaRecorder(stream);
                        const chunks: Blob[] = [];
                        const samples = new Uint8Array(analyser.fftSize);
                        const startedAt = Date.now();
                        let lastVoiceAt: number | null = null;
                        let speechDetected = false;

                        segmentRecorder.ondataavailable = (event) => {
                            if (event.data.size > 0) chunks.push(event.data);
                        };
                        segmentRecorder.onstop = () => {
                            if (silenceMonitor !== null) {
                                window.clearInterval(silenceMonitor);
                                silenceMonitor = null;
                            }
                            if (recorder === segmentRecorder) recorder = null;

                            if (speechDetected && chunks.length > 0) {
                                const blob = new Blob(chunks, { type: segmentRecorder.mimeType });
                                void transcribeAudio(blob, 'voice-navigation.wav')
                                    .then((text) => {
                                        if (active && text && !isNonSpeechTranscription(text)) handleTranscript(text);
                                    })
                                    .catch((reason: unknown) => {
                                        if (active) setStatus(errorMessage(reason));
                                    })
                                    .finally(() => {
                                        if (active) startSegment();
                                    });
                            } else if (active) {
                                startSegment();
                            }
                        };

                        segmentRecorder.start();
                        recorder = segmentRecorder;
                        silenceMonitor = window.setInterval(() => {
                            if (segmentRecorder.state !== 'recording') return;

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
                                segmentRecorder.stop();
                            }
                        }, voiceSilencePollIntervalMs);
                    } catch (reason) {
                        if (active) setStatus(errorMessage(reason));
                    }
                }

                startSegment();
            } catch (reason) {
                if (active) setStatus(errorMessage(reason));
            }
        }

        function handleTranscript(text: string) {
            setHeard(text);
            const command = navigationQuery(text);
            if (pendingSpeechOnly.current) {
                pendingSpeechOnly.current = false;
                chooseDestination(command ?? normalizeVoiceText(text));
                return;
            }

            if (command) {
                pendingRestaurant.current = null;
                if (isSpeechOnlyViewCommand(command)) {
                    pendingSpeechOnly.current = true;
                    setStatus('Say “Go to” followed by a restaurant or menu name to open Speech Only View.');
                    return;
                }
                chooseDestination(command);
                return;
            }

            const pending = pendingRestaurant.current;
            if (pending) {
                chooseMenu(text, pending);
                return;
            }

            setStatus('Say “Go to” followed by a restaurant or menu name.');
        }

        function chooseDestination(query: string) {
            const destinations = restaurantDestinations(restaurants);
            const match = closestDestinations(query, destinations);
            if (!match) {
                setStatus(`I heard “${query}”, but couldn't match it to a restaurant or menu.`);
                return;
            }

            if (match.destinations.length === 1) {
                navigateTo(match.destinations[0]);
                return;
            }

            const restaurant = match.destinations[0].restaurant;
            if (match.destinations.every((destination) => destination.restaurant.slug === restaurant.slug)) {
                pendingRestaurant.current = restaurant;
                setStatus(
                    `I found ${restaurant.name}. Say the menu name: ${restaurant.menus.map((menu) => menu.name).join(', ')}.`,
                );
                return;
            }

            setStatus('More than one restaurant or menu matched. Say both the restaurant and menu name.');
        }

        function chooseMenu(text: string, restaurant: RestaurantChoice) {
            const query = normalizeVoiceText(text).replace(/^the /, '');
            const destinations = restaurant.menus.map((menu) => ({
                restaurant,
                menu,
                aliases: [menu.name],
            }));
            const match = closestDestinations(query, destinations);
            if (match?.destinations.length === 1) {
                pendingRestaurant.current = null;
                navigateTo(match.destinations[0]);
                return;
            }

            setStatus(`Choose a menu for ${restaurant.name}: ${restaurant.menus.map((menu) => menu.name).join(', ')}.`);
        }

        function navigateTo(destination: Destination) {
            setStatus(`Opening ${destination.restaurant.name} — ${destination.menu.name}.`);
            router.visit(
                `/restaurants/${encodeURIComponent(destination.restaurant.slug)}/menus/${encodeURIComponent(destination.menu.slug)}/speakorder`,
            );
        }

        void startListening();

        return () => {
            active = false;
            pendingRestaurant.current = null;
            pendingSpeechOnly.current = false;
            if (silenceMonitor !== null) window.clearInterval(silenceMonitor);
            if (recorder) {
                recorder.onstop = null;
                recorder.ondataavailable = null;
                if (recorder.state === 'recording') recorder.stop();
            }
            stream?.getTracks().forEach((track) => track.stop());
            if (audioContext && audioContext.state !== 'closed') void audioContext.close();
        };
    }, [restaurants, voiceMaxSegmentDurationMs, voiceSilencePollIntervalMs, voiceSilenceTimeoutMs]);

    return (
        <section className="rounded-2xl border border-orange-200 bg-white p-5 shadow-sm" aria-live="polite">
            <p className="text-sm font-semibold uppercase tracking-wide text-orange-700">Voice selection</p>
            <p className="mt-2 text-zinc-800">{status}</p>
            {heard && <p className="mt-1 text-sm text-zinc-600">Heard: {heard}</p>}
        </section>
    );
}

function restaurantDestinations(restaurants: RestaurantChoice[]): Destination[] {
    return restaurants.flatMap((restaurant) =>
        restaurant.menus.map((menu) => ({
            restaurant,
            menu,
            aliases: [
                restaurant.name,
                ...(restaurantVoiceAliases[restaurant.slug] ?? []),
                menu.name,
                `${restaurant.name} ${menu.name}`,
            ],
        })),
    );
}

function closestDestinations(query: string, destinations: Destination[]): DestinationMatch | null {
    const normalizedQuery = normalizeVoiceText(query);
    if (normalizedQuery.length < 4 || destinations.length === 0) return null;

    const ranked = destinations
        .map((destination) => {
            const aliasMatches = destination.aliases.map((alias) => ({
                alias: normalizeVoiceText(alias),
                distance: phraseDistance(normalizedQuery, normalizeVoiceText(alias)),
            }));
            const closest = aliasMatches.reduce((best, candidate) =>
                candidate.distance < best.distance ? candidate : best,
            );
            return { destination, ...closest };
        })
        .sort((left, right) => left.distance - right.distance);
    const best = ranked[0];
    if (
        best.distance > Math.min(8, Math.max(2, Math.floor(Math.max(normalizedQuery.length, best.alias.length) * 0.4)))
    ) {
        return null;
    }

    return {
        destinations: ranked
            .filter((candidate) => candidate.distance === best.distance)
            .map((candidate) => candidate.destination),
    };
}

function navigationQuery(text: string): string | null {
    const normalized = normalizeVoiceText(text);
    const match = normalized.match(/^(?:please )?(?:go back to|go to|navigate to|open|select)(?: the)? (.+)$/);
    return match?.[1] ?? null;
}

function isSpeechOnlyViewCommand(query: string): boolean {
    return ['speech only view', 'speech only'].includes(normalizeVoiceText(query));
}

function normalizeVoiceText(text: string): string {
    return text
        .toLowerCase()
        .replace(/['’]/g, '')
        .replace(/[^a-z0-9]+/g, ' ')
        .trim();
}

function phraseDistance(spoken: string, candidate: string): number {
    if (spoken === candidate) return 0;
    if (spoken.includes(candidate) || candidate.includes(spoken)) return 1;

    const spokenWords = spoken.split(' ').sort();
    const candidateWords = candidate.split(' ').sort();
    if (spokenWords.join(' ') === candidateWords.join(' ')) return 1;

    const previous = Array.from({ length: candidate.length + 1 }, (_, index) => index);
    for (let row = 1; row <= spoken.length; row += 1) {
        let previousDiagonal = previous[0];
        previous[0] = row;
        for (let column = 1; column <= candidate.length; column += 1) {
            const previousCell = previous[column];
            previous[column] = Math.min(
                previous[column] + 1,
                previous[column - 1] + 1,
                previousDiagonal + Number(spoken[row - 1] !== candidate[column - 1]),
            );
            previousDiagonal = previousCell;
        }
    }
    return previous[candidate.length];
}

function errorMessage(reason: unknown): string {
    return reason instanceof Error ? reason.message : 'Something went wrong.';
}
