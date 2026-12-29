import { Head } from '@inertiajs/react';

import { AdminLayout } from '../../components/AdminLayout';
import { ProductSearchForm } from '../../components/ProductSearchForm';
import { ProductsPagination } from '../../components/ProductsPagination';
import { ProductsTable, type AdminProduct } from '../../components/ProductsTable';

interface Props {
    userName: string;
    userRole: string;
    products: AdminProduct[];
    page: number;
    totalPages: number;
    totalProducts: number;
    status?: string | null;
    errors: Record<string, string[]>;
}

export default function Products({
    userName,
    userRole,
    products,
    page,
    totalPages,
    totalProducts,
    status,
    errors,
}: Props) {
    return (
        <>
            <Head title="Administrar Productos" />
            <AdminLayout userName={userName} userRole={userRole}>
                <h1 className="text-2xl font-bold">Administrar Productos</h1>
                {status && <p className="mt-3 rounded bg-green-100 p-3 text-green-800">{status}</p>}
                <div className="mt-5 flex flex-col gap-5 lg:flex-row lg:justify-between">
                    <a
                        href="/admin/products/new"
                        className="w-full cursor-pointer bg-amber-400 px-10 py-3 text-center text-xl font-bold lg:w-auto"
                    >
                        Crear Producto
                    </a>
                    <ProductSearchForm errors={errors} />
                </div>
                <ProductsTable products={products} />
                <ProductsPagination page={page} totalPages={totalPages} />
                <p className="text-center text-sm text-gray-600">{totalProducts} productos</p>
            </AdminLayout>
        </>
    );
}
