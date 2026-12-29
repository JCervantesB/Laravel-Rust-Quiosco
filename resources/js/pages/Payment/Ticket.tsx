import { useEffect } from 'react';
import { Head, router } from '@inertiajs/react';

import { formatCurrency } from '../../utils';

const REDIRECT_DELAY_MS = 8000;

interface TicketView {
    ticket_number: string;
    name: string;
    total: number;
    method: string;
    status: string;
}

interface Props {
    ticket: TicketView;
}

export default function Ticket({ ticket }: Props) {
    const prefix = ticket.ticket_number.slice(0, 5);
    const digits = ticket.ticket_number.slice(5);

    // Tras mostrar el ticket (asumiendo que se imprimió), volver al inicio del quiosco.
    useEffect(() => {
        const timer = window.setTimeout(() => {
            router.visit('/', { replace: true });
        }, REDIRECT_DELAY_MS);
        return () => window.clearTimeout(timer);
    }, []);

    return (
        <>
            <Head title="Ticket" />
            <div className="flex min-h-screen items-center justify-center bg-gray-100 p-5">
                <div className="w-full max-w-xl space-y-5 rounded-2xl bg-white p-8 text-center shadow-md">
                    <h1 className="text-2xl font-black">Pedido Realizado Correctamente</h1>
                    <p className="text-2xl font-bold text-slate-600">Ticket #{prefix}</p>
                    <p className="text-6xl font-black text-amber-500">{digits}</p>
                    <p className="font-bold">Nombre: {ticket.name}</p>
                    <p className="font-bold">Total a pagar: {formatCurrency(ticket.total)}</p>
                    <p className="font-bold">Método: {ticket.method}</p>
                    <p>Conserva este número para recoger tu pedido</p>
                </div>
            </div>
        </>
    );
}
