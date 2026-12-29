import { Head, useForm } from '@inertiajs/react';

import { AdminLayout } from '../../components/AdminLayout';
import { ProductForm, type CategoryOption } from '../../components/ProductForm';
import type { AdminProduct } from '../../components/ProductsTable';

interface Props {
    userName: string;
    userRole: string;
    mode: 'create' | 'edit';
    product: AdminProduct | null;
    categories: CategoryOption[];
    errors: Record<string, string[]>;
    status?: string | null;
}

export default function ProductFormPage({ userName, userRole, mode, product, categories, errors, status }: Props) {
    const back = useForm({});

    return (
        <>
            <Head title={mode === 'create' ? 'Nuevo Producto' : `Editar Producto: ${product?.name}`} />
            <AdminLayout userName={userName} userRole={userRole}>
                <h1 className="text-2xl font-bold">
                    {mode === 'create' ? 'Nuevo Producto' : `Editar Producto: ${product?.name}`}
                </h1>
                {mode === 'edit' && (
                    <button
                        type="button"
                        className="mt-5 w-full cursor-pointer bg-amber-400 px-10 py-3 text-center text-xl font-bold lg:w-auto"
                        onClick={() => back.get('/admin/products')}
                    >
                        Volver
                    </button>
                )}
                <ProductForm mode={mode} product={product} categories={categories} errors={errors} status={status} />
            </AdminLayout>
        </>
    );
}
