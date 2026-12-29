import { Head } from '@inertiajs/react';

import { OrderSidebar, type CategoryItem } from '../../components/OrderSidebar';
import { OrderSummary } from '../../components/OrderSummary';
import { ProductCard, type CatalogProduct } from '../../components/ProductCard';

interface Props {
    categories: CategoryItem[];
    activeSlug: string;
    categoryName: string;
    products: CatalogProduct[];
}

export default function Category({ categories, activeSlug, categoryName, products }: Props) {
    return (
        <>
            <Head title={categoryName} />
            <div className="flex min-h-screen flex-col md:flex-row">
                <OrderSidebar categories={categories} activeSlug={activeSlug} />
                <main className="p-5 md:h-screen md:flex-1 md:overflow-y-scroll">
                    <h1 className="my-10 text-2xl">Elige y personaliza tu pedido a continuación</h1>
                    {products.length === 0 ? (
                        <p>No hay productos en esta categoría</p>
                    ) : (
                        <div className="grid grid-cols-1 items-start gap-4 xl:grid-cols-2 2xl:grid-cols-4">
                            {products.map((product) => (
                                <ProductCard key={product.id} product={product} />
                            ))}
                        </div>
                    )}
                </main>
                <OrderSummary />
            </div>
        </>
    );
}
