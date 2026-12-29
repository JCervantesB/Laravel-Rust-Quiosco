import { useCart } from '../context/CartContext';
import { formatCurrency } from '../utils';
import { ProductDetails } from './ProductDetails';

export function OrderSummary() {
    const { order, total } = useCart();
    const items = JSON.stringify(order.map(({ id, quantity }) => ({ id, quantity })));

    return (
        <aside className="bg-white p-5 md:w-64 lg:h-screen lg:overflow-y-scroll lg:w-96">
            <h1 className="text-center text-4xl font-black">Mi Pedido</h1>
            {order.length === 0 ? (
                <p className="my-10 text-center">El pedido esta vacio</p>
            ) : (
                <>
                    <div className="mt-5">
                        {order.map((item) => (
                            <ProductDetails key={item.id} item={item} />
                        ))}
                    </div>
                    <p className="mt-20 text-center text-2xl">
                        Total a pagar: <span className="font-bold">{formatCurrency(total)}</span>
                    </p>
                    <form method="post" action="/startPayment" className="mt-10 w-full space-y-5">
                        <input type="hidden" name="items" value={items} />
                        <input type="hidden" name="method" value="TARJETA" />
                        <input
                            name="name"
                            placeholder="Tu Nombre"
                            className="w-full rounded border border-gray-300 p-3"
                        />
                        <button
                            type="submit"
                            className="w-full cursor-pointer rounded bg-black py-2 text-center font-bold uppercase text-white"
                        >
                            Confirmar Pedido
                        </button>
                    </form>
                </>
            )}
        </aside>
    );
}
