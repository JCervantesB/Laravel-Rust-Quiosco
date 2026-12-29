import { Head, router } from '@inertiajs/react';

import { AdminLayout } from '../../components/AdminLayout';
import type { AdminOrderWithProducts } from '../../types';
import { formatCurrency } from '../../utils';

interface Props {
    userName: string;
    userRole: string;
    orders: AdminOrderWithProducts[];
}

export default function OrdersHistory({ userName, userRole, orders }: Props) {
    return (
        <>
            <Head title="Historial de Ordenes" />
            <AdminLayout userName={userName} userRole={userRole}>
                <h1 className="my-10 text-2xl font-bold">Historial de Ordenes</h1>
                {orders.length === 0 ? (
                    <p className="text-center">No hay ordenes en el historial</p>
                ) : (
                    <table className="w-full bg-white text-left">
                        <thead>
                            <tr className="border-b">
                                <th className="p-2">Fecha</th>
                                <th className="p-2">Ticket</th>
                                <th className="p-2">Cliente</th>
                                <th className="p-2">Total</th>
                                <th className="p-2">Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {orders.map((order) => (
                                <tr key={order.id} className="border-b">
                                    <td className="p-2">{order.date}</td>
                                    <td className="p-2">Ticket #{order.ticketNumber}</td>
                                    <td className="p-2">{order.name}</td>
                                    <td className="p-2">{formatCurrency(order.total)}</td>
                                    <td className="p-2">
                                        {order.deliveredAt ? (
                                            'Entregada'
                                        ) : order.status ? (
                                            <button
                                                type="button"
                                                className="cursor-pointer bg-indigo-600 px-3 py-2 font-bold text-white hover:bg-indigo-800"
                                                onClick={() =>
                                                    router.post('/admin/orders/deliver', {
                                                        order_id: String(order.id),
                                                    })
                                                }
                                            >
                                                Marcar Orden Entregada
                                            </button>
                                        ) : (
                                            'Pendiente'
                                        )}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </AdminLayout>
        </>
    );
}
