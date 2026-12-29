import { useCart, type OrderItem } from '../context/CartContext';
import { formatCurrency } from '../utils';

const MIN_ITEMS = 1;
const MAX_ITEMS = 5;

interface Props {
    item: OrderItem;
}

export function ProductDetails({ item }: Props) {
    const { increaseQuantity, decreaseQuantity, removeItem } = useCart();

    return (
        <div className="space-y-1 border-t border-gray-200 bg-white p-4 shadow">
            <div className="flex items-center justify-between">
                <h3 className="text-xl font-bold">{item.name}</h3>
                <button
                    type="button"
                    aria-label={`Quitar ${item.name}`}
                    onClick={() => removeItem(item.id)}
                    className="h-8 w-8 cursor-pointer text-red-600"
                >
                    ✕
                </button>
            </div>
            <p className="text-2xl font-black text-amber-500">{formatCurrency(item.price)}</p>
            <div className="flex w-fit gap-5 rounded-lg bg-gray-100 px-10 py-2">
                <button
                    type="button"
                    aria-label="Disminuir cantidad"
                    onClick={() => decreaseQuantity(item.id)}
                    disabled={item.quantity === MIN_ITEMS}
                    className="h-6 w-6 cursor-pointer disabled:cursor-not-allowed disabled:opacity-20"
                >
                    −
                </button>
                <span className="text-lg font-black">{item.quantity}</span>
                <button
                    type="button"
                    aria-label="Aumentar cantidad"
                    onClick={() => increaseQuantity(item.id)}
                    disabled={item.quantity === MAX_ITEMS}
                    className="h-6 w-6 cursor-pointer disabled:cursor-not-allowed disabled:opacity-10"
                >
                    +
                </button>
            </div>
            <p className="text-xl font-black text-gray-700">
                Subtotal: <span className="font-normal">{formatCurrency(item.subtotal)}</span>
            </p>
        </div>
    );
}
