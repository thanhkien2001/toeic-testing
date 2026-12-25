import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';

declare global {
    interface Window {
        gtag?: (...args: unknown[]) => void;
    }
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#C84B28',
        showSpinner: false,
    },
});

if (typeof window !== 'undefined') {
    let isFirstVisit = true;
    router.on('navigate', (event) => {
        if (isFirstVisit) {
            isFirstVisit = false;
            return;
        }
        if (typeof window.gtag === 'function') {
            window.gtag('event', 'page_view', {
                page_path: event.detail.page.url,
                page_location: window.location.href,
                page_title: document.title,
            });
        }
    });
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
