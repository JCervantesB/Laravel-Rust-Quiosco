import { Head, usePoll } from '@inertiajs/react';

import { LatestOrderItem } from '../../components/LatestOrderItem';
import type { ReadyOrder } from '../../types';

interface Props {
    orders?: ReadyOrder[] | null;
}

export default function Ready({ orders }: Props) {
    usePoll(1000, { only: ['orders'] });

    return (
        <>
            <Head title="Ordenes Listas" />
            <div className="min-h-screen bg-gray-100">
                {orders === undefined || orders === null ? (
                    <p>Cargando...</p>
                ) : (
                    <>
                        <h1 className="mt-20 text-center text-6xl font-black">Ordenes Listas</h1>
                        <div className="mt-10 flex justify-center">
                            <img src="/logo.svg" alt="Logo" className="h-24" />
                        </div>
                        {orders.length === 0 ? (
                            <p className="my-10 text-center">No hay ordenes listas</p>
                        ) : (
                            <div className="mx-auto mt-10 grid max-w-5xl grid-cols-2 gap-5">
                                {orders.map((order) => (
                                    <LatestOrderItem key={order.id} order={order} />
                                ))}
                            </div>
                        )}
                    </>
                )}
            </div>
        </>
    );
}
