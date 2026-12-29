import type { ReadyOrder } from '../types';

interface Props {
    order: ReadyOrder;
}

export function LatestOrderItem({ order }: Props) {
    const prefix = order.ticketNumber.slice(0, 5);
    const digits = order.ticketNumber.slice(5);

    return (
        <div className="space-y-5 rounded-lg bg-white p-5 shadow">
            <div>
                <p className="text-xl font-bold text-slate-600">Ticket #{prefix}</p>
                <p className="text-4xl font-black text-amber-500">{digits}</p>
            </div>
            <p className="text-2xl font-bold text-slate-600">Cliente: {order.name}</p>
            <ul
                role="list"
                className="divide-y divide-gray-200 border-t border-gray-200 text-sm font-medium text-gray-500"
            >
                {order.orderProducts.map((item) => (
                    <li key={item.id} className="text-lg">
                        ({item.quantity}) {item.product.name}
                    </li>
                ))}
            </ul>
        </div>
    );
}
