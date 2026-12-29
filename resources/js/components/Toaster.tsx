import { useEffect, useState } from 'react';

const TOAST_EVENT = 'quiosco:toast';

interface ToastMessage {
    id: number;
    message: string;
}

/** Muestra un toast por cada mensaje (REQ-TR-02), sin agruparlos. */
export function toast(message: string): void {
    window.dispatchEvent(new CustomEvent<string>(TOAST_EVENT, { detail: message }));
}

export function Toaster() {
    const [messages, setMessages] = useState<ToastMessage[]>([]);

    useEffect(() => {
        const onToast = (event: Event) => {
            const message = (event as CustomEvent<string>).detail;
            const id = Date.now() + Math.random();
            setMessages((current) => [...current, { id, message }]);
            window.setTimeout(() => {
                setMessages((current) => current.filter((item) => item.id !== id));
            }, 4000);
        };
        window.addEventListener(TOAST_EVENT, onToast);
        return () => window.removeEventListener(TOAST_EVENT, onToast);
    }, []);

    return (
        <div className="fixed top-4 right-4 z-50 flex flex-col gap-2">
            {messages.map(({ id, message }) => (
                <div key={id} className="rounded bg-red-600 px-4 py-2 text-white shadow">
                    {message}
                </div>
            ))}
        </div>
    );
}
