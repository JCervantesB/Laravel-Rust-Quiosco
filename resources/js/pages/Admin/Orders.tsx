import { Head, usePoll } from '@inertiajs/react';

import { AdminLayout } from '../../components/AdminLayout';
import { OrderCard } from '../../components/OrderCard';
import type { AdminOrderWithProducts } from '../../types';

interface Props {
    userName: string;
    userRole: string;
    orders?: AdminOrderWithProducts[] | null;
}

export default function Orders({ userName, userRole, orders }: Props) {
    usePoll(1000, { only: ['orders'] });

    return (
        <>
            <Head title="Administrar Ordenes" />
            <AdminLayout userName={userName} userRole={userRole}>
                <h1 className="my-10 text-2xl">Administrar Ordenes</h1>
                {orders === undefined || orders === null ? (
                    <p>Cargando...</p>
                ) : orders.length === 0 ? (
                    <p className="text-center">No hay ordenes Pendientes</p>
                ) : (
                    <div className="mt-5 grid grid-cols-1 gap-5 lg:grid-cols-2 2xl:grid-cols-3">
                        {orders.map((order) => (
                            <OrderCard key={order.id} order={order} />
                        ))}
                    </div>
                )}
            </AdminLayout>
        </>
    );
}
