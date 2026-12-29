import { Head } from '@inertiajs/react';

import { AdminLayout } from '../../components/AdminLayout';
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
            <AdminLayout userName={userName} userRole={userRole}>
                <h1 className="text-2xl font-bold">Resultados de búsqueda: {search}</h1>
                <div className="mt-5 flex justify-end">
                    <ProductSearchForm errors={errors} />
                </div>
                {products.length === 0 ? (
                    <p className="mt-20 text-center text-lg">No hay resultados</p>
                ) : (
                    <ProductsTable products={products} />
                )}
            </AdminLayout>
        </>
    );
}
