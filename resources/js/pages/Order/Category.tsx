import { Head } from '@inertiajs/react';

import { OrderSidebar, type CategoryItem } from '../../components/OrderSidebar';

interface Props {
    categories: CategoryItem[];
    activeSlug: string;
    categoryName: string;
}

export default function Category({ categories, activeSlug, categoryName }: Props) {
    return (
        <>
            <Head title={categoryName} />
            <div className="flex min-h-screen flex-col md:flex-row">
                <OrderSidebar categories={categories} activeSlug={activeSlug} />
                <main className="flex-1 p-5 md:h-screen md:overflow-y-scroll">
                    <h1 className="text-4xl font-black">{categoryName}</h1>
                    <p className="mt-5">No hay productos en esta categoría</p>
                </main>
            </div>
        </>
    );
}
