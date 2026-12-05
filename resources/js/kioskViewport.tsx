import { useEffect, useRef, useState } from 'react';

export function useKioskViewport() {
    const pageRef = useRef<HTMLElement>(null);
    const [hasOverflow, setHasOverflow] = useState(false);

    useEffect(() => {
        const page = pageRef.current;
        if (!page) return;

        let frame = 0;
        const measure = () => {
            cancelAnimationFrame(frame);
            frame = requestAnimationFrame(() => {
                const fitAreas = [page, ...page.querySelectorAll<HTMLElement>('[data-kiosk-fit-check]')];
                const overflowing = fitAreas.some(
                    (element) =>
                        element.scrollHeight > element.clientHeight + 1 ||
                        element.scrollWidth > element.clientWidth + 1,
                );
                setHasOverflow((current) => (current === overflowing ? current : overflowing));
            });
        };
        const resizeObserver = new ResizeObserver(measure);
        const observeFitAreas = () => {
            resizeObserver.observe(page);
            page.querySelectorAll<HTMLElement>('[data-kiosk-fit-check]').forEach((element) => {
                resizeObserver.observe(element);
            });
        };
        const mutationObserver = new MutationObserver(() => {
            observeFitAreas();
            measure();
        });

        observeFitAreas();
        mutationObserver.observe(page, { attributes: true, childList: true, characterData: true, subtree: true });
        window.addEventListener('resize', measure);
        measure();

        return () => {
            cancelAnimationFrame(frame);
            window.removeEventListener('resize', measure);
            mutationObserver.disconnect();
            resizeObserver.disconnect();
        };
    }, []);

    return { pageRef, hasOverflow };
}

export function KioskFitWarning({ visible }: { visible: boolean }) {
    if (!visible) return null;

    return (
        <p
            role="alert"
            className="pointer-events-none fixed inset-x-2 bottom-2 z-[100] rounded-lg border border-amber-700 bg-amber-100 px-3 py-2 text-center text-sm font-semibold text-amber-950 shadow-lg"
        >
            Some content does not fit this screen. Ask an administrator to reduce the screen assignment or split it
            across screens.
        </p>
    );
}
