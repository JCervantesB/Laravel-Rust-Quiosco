import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import { createRoot } from 'react-dom/client';

import { Toaster } from './components/Toaster';
import { CartProvider } from './context/CartContext';

if (typeof document !== 'undefined') {
    const host = document.createElement('div');
    host.id = 'quiosco-toasts';
    document.body.appendChild(host);
    createRoot(host).render(<Toaster />);
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    setup({ el, App, props }) {
        if (el) {
            createRoot(el).render(
                <CartProvider>
                    <App {...props} />
                </CartProvider>,
            );
        }
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
