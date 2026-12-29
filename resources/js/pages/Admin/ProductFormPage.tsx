import { Head, useForm } from '@inertiajs/react';

import { AdminSidebar } from '../../components/AdminSidebar';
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
            <div className="flex min-h-screen flex-col md:flex-row bg-gray-100">
                <AdminSidebar userName={userName} userRole={userRole} />
                <main className="flex-1 p-5">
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
                    <ProductForm
                        mode={mode}
                        product={product}
                        categories={categories}
                        errors={errors}
                        status={status}
                    />
                </main>
            </div>
        </>
    );
}
