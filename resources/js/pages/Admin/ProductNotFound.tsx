import { Head } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';

interface Props {
    userName: string;
    userRole: string;
}

export default function ProductNotFound({ userName, userRole }: Props) {
    return (
        <>
            <Head title="Producto No Encontrado" />
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 p-5 text-center">
                    <h1 className="text-2xl font-bold">Producto No Encontrado</h1>
                    <a
                        href="/admin/products"
                        className="mt-5 inline-block w-full cursor-pointer bg-amber-400 px-10 py-3 text-center text-xl font-bold text-black lg:w-auto"
                    >
                        Ir a Productos
                    </a>
                </main>
            </div>
        </>
    );
}
