import { formatCurrency } from '../utils';
import { router } from '@inertiajs/react';

export interface AdminProduct {
    id: number;
    name: string;
    price: number;
    image: string;
    category_id: number;
    category_name: string;
    available: boolean;
    unavailable_reason?: string | null;
}

interface Props {
    products: AdminProduct[];
    showDelete?: boolean;
}

export function ProductsTable({ products, showDelete = true }: Props) {
    return (
        <div className="mt-20 rounded-2xl bg-white p-5 shadow-md">
            <table className="min-w-full divide-y divide-gray-300">
                <thead>
                    <tr className="text-left">
                        <th className="p-2">Producto</th>
                        <th className="p-2">Precio</th>
                        <th className="p-2">Categoría</th>
                        <th className="p-2">Disponible</th>
                        <th className="p-2">Acciones</th>
                    </tr>
                </thead>
                <tbody className="divide-y divide-gray-200">
                    {products.map((product) => (
                        <tr key={product.id}>
                            <td className="p-2 font-medium">{product.name}</td>
                            <td className="p-2">{formatCurrency(product.price)}</td>
                            <td className="p-2">{product.category_name}</td>
                            <td className="p-2">
                                <button
                                    type="button"
                                    className={`cursor-pointer rounded px-2 py-1 text-sm font-bold ${product.available ? 'bg-green-100 text-green-800' : 'bg-red-100 text-red-800'}`}
                                    onClick={() =>
                                        router.patch(`/admin/products/${product.id}/toggle`, {
                                            available: !product.available,
                                        })
                                    }
                                >
                                    {product.available ? 'Disponible' : 'No disponible'}
                                </button>
                            </td>
                            <td className="p-2 flex gap-3">
                                <a
                                    href={`/admin/products/${product.id}/edit`}
                                    className="text-indigo-600 hover:text-indigo-800"
                                >
                                    Editar<span className="sr-only">, {product.name}</span>
                                </a>
                                {showDelete && (
                                    <button
                                        type="button"
                                        className="text-red-600 hover:text-red-800"
                                        onClick={() => router.delete(`/admin/products/${product.id}`)}
                                    >
                                        Eliminar
                                    </button>
                                )}
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}
