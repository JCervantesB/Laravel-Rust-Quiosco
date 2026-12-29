import { Head } from '@inertiajs/react';

export default function CategoryNotFound() {
    return (
        <>
            <Head title="Categoría no encontrada" />
            <div className="flex min-h-screen flex-col items-center justify-center gap-5 bg-gray-100 p-5">
                <h1 className="text-3xl font-black">Categoría no encontrada</h1>
                <a href="/order/cafe" className="rounded bg-amber-400 px-6 py-3 font-bold">
                    Volver al quiosco
                </a>
            </div>
        </>
    );
}
