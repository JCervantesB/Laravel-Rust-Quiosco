import { useCart } from '../context/CartContext';
import { formatCurrency, getImagePath } from '../utils';

export interface CatalogProduct {
    id: number;
    name: string;
    price: number;
    image: string;
    category_id: number;
    available: boolean;
}

interface Props {
    product: CatalogProduct;
}

export function ProductCard({ product }: Props) {
    const { addToOrder } = useCart();

    return (
        <div className="relative overflow-hidden rounded-2xl bg-white shadow-md transition-shadow hover:shadow-lg">
            {!product.available && (
                <span className="absolute z-10 m-3 inline-block rounded bg-red-600 px-3 py-1 text-sm font-bold text-white">
                    No disponible
                </span>
            )}
            <img
                src={getImagePath(product.image)}
                alt={`Imagen platillo ${product.name}`}
                className="h-[500px] w-[400px] max-w-full object-cover"
            />
            <div className="p-5">
                <h3 className="text-2xl font-bold">{product.name}</h3>
                <p className="mt-5 font-black text-4xl text-amber-500">{formatCurrency(product.price)}</p>
                <button
                    type="button"
                    onClick={() => addToOrder(product)}
                    disabled={!product.available}
                    className="mt-5 w-full cursor-pointer rounded-xl bg-indigo-600 p-3 text-center uppercase font-bold text-white hover:bg-indigo-800 disabled:cursor-not-allowed disabled:opacity-50"
                >
                    Agregar
                </button>
            </div>
        </div>
    );
}
