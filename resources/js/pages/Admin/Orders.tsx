import { Head } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';

interface Props {
    userName: string;
    userRole: string;
}

export default function Orders({ userName, userRole }: Props) {
    return (
        <>
            <Head title="Administrar Ordenes" />
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 p-5">
                    <h1 className="text-2xl my-10">Administrar Ordenes</h1>
                    <p className="text-center">No hay ordenes Pendientes</p>
                </main>
            </div>
        </>
    );
}
