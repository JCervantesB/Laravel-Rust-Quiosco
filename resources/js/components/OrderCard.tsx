import { useForm } from '@inertiajs/react';

import type { AdminOrderWithProducts } from '../types';
import { formatCurrency } from '../utils';

interface Props {
    order: AdminOrderWithProducts;
}

export function OrderCard({ order }: Props) {
    const form = useForm({ order_id: String(order.id) });

    return (
        <div className="bg-white p-5 shadow">
            <p className="text-2xl font-medium text-gray-900">Cliente: {order.name}</p>
            <p className="mt-5 text-lg font-medium">Productos Ordenados:</p>
            <dl>
                {order.orderProducts.map((item) => (
                    <div key={item.id} className="border-t border-gray-200 pt-4">
                        <dt>
                            ({item.quantity}) {item.product.name}
                        </dt>
                    </div>
                ))}
            </dl>
            <p className="mt-5 text-lg">Total a Pagar: {formatCurrency(order.total)}</p>
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.post('/admin/orders/complete');
                }}
            >
                <input type="hidden" name="order_id" value={order.id} />
                <button
                    type="submit"
                    disabled={form.processing}
                    className="w-full mt-5 cursor-pointer bg-indigo-600 p-3 text-center uppercase font-bold text-white hover:bg-indigo-800"
                >
                    Marcar Orden Completada
                </button>
            </form>
        </div>
    );
}
