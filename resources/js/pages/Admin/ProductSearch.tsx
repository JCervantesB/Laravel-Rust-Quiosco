import { Head } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';
import { ProductSearchForm } from '../../components/ProductSearchForm';
import { ProductsTable, type AdminProduct } from '../../components/ProductsTable';

interface Props {
    userName: string;
    userRole: string;
    search: string;
    products: AdminProduct[];
    errors: Record<string, string[]>;
}

export default function ProductSearch({ userName, userRole, search, products, errors }: Props) {
    return (
        <>
            <Head title={`Resultados de búsqueda: ${search}`} />
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 p-5">
                    <h1 className="text-2xl font-bold">Resultados de búsqueda: {search}</h1>
                    <div className="mt-5 flex justify-end">
                        <ProductSearchForm errors={errors} />
                    </div>
                    {products.length === 0 ? (
                        <p className="mt-20 text-center text-lg">No hay resultados</p>
                    ) : (
                        <ProductsTable products={products} />
                    )}
                </main>
            </div>
        </>
    );
}
