import { useState } from 'react';
import { Head, useForm } from '@inertiajs/react';

import { toast } from '../../components/Toaster';
import { useCart } from '../../context/CartContext';
import { formatCurrency } from '../../utils';

interface PaymentLine {
    id: number;
    name: string;
    price: number;
    quantity: number;
    subtotal: number;
}

interface PaymentView {
    reference: string;
    name: string;
    items: PaymentLine[];
    total: number;
    method: string;
    status: string;
    failed: boolean;
}

interface Props {
    payment: PaymentView;
    errors?: Record<string, string[]>;
}

export default function Show({ payment, errors: pageErrors }: Props) {
    const { clearOrder } = useCart();
    const [method, setMethod] = useState(payment.method);
    const form = useForm({
        reference: payment.reference,
        name: payment.name,
        items: JSON.stringify(payment.items.map(({ id, quantity }) => ({ id, quantity }))),
        method,
    });

    const submit = (event: React.FormEvent) => {
        event.preventDefault();
        form.setData('method', method);
        form.post('/payNow', {
            onSuccess: () => {
                clearOrder();
                toast('Pedido Realizado Correctamente');
            },
            onError: (errors) => {
                const messages = Object.values(errors).flat();
                if (messages.some((message) => message === 'Pago no disponible o ya utilizado')) {
                    toast('Pago fallido, intenta de nuevo');
                    return;
                }
                messages.forEach((message) => toast(message));
            },
        });
    };

    const errors = { ...pageErrors, ...form.errors };

    return (
        <>
            <Head title="Pagar" />
            <div className="flex min-h-screen items-center justify-center bg-gray-100 p-5">
                <form onSubmit={submit} className="w-full max-w-xl space-y-5 rounded-2xl bg-white p-8 shadow-md">
                    <h1 className="text-2xl font-black">Pagar</h1>
                    <p className="font-bold">Nombre: {payment.name}</p>
                    <ul className="space-y-1">
                        {payment.items.map((item) => (
                            <li key={item.id}>
                                ({item.quantity}) {item.name} — {formatCurrency(item.subtotal)}
                            </li>
                        ))}
                    </ul>
                    <p className="text-2xl">
                        Total a pagar: <span className="font-bold">{formatCurrency(payment.total)}</span>
                    </p>
                    <div className="space-y-2">
                        <label className="flex items-center gap-2">
                            <input
                                type="radio"
                                name="method"
                                value="TARJETA"
                                checked={method === 'TARJETA'}
                                onChange={() => setMethod('TARJETA')}
                            />
                            Pago con Tarjeta
                        </label>
                        <label className="flex items-center gap-2">
                            <input
                                type="radio"
                                name="method"
                                value="EFECTIVO"
                                checked={method === 'EFECTIVO'}
                                onChange={() => setMethod('EFECTIVO')}
                            />
                            Efectivo en mostrador
                        </label>
                    </div>
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="mt-5 w-full cursor-pointer bg-indigo-600 p-3 text-center uppercase font-bold text-white hover:bg-indigo-800"
                    >
                        Pagar ahora
                    </button>
                    {payment.failed && (
                        <p className="rounded bg-red-100 p-3 font-bold text-red-700">Pago fallido, intenta de nuevo</p>
                    )}
                    {Object.values(errors)
                        .flat()
                        .map((message, index) => (
                            <p key={index} className="text-red-600">
                                {message}
                            </p>
                        ))}
                    <p className="text-xs text-gray-500">Referencia: {payment.reference}</p>
                </form>
            </div>
        </>
    );
}
