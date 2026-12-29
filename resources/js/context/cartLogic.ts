import type { CartProduct, OrderItem } from './CartContext';

export const MIN_ITEMS = 1;
export const MAX_ITEMS = 5;

export function addToOrder(order: OrderItem[], product: CartProduct): OrderItem[] {
    if (!product.available) {
        return order;
    }
    const existing = order.find((item) => item.id === product.id);
    if (existing) {
        const quantity = existing.quantity + 1;
        return order.map((item) =>
            item.id === product.id ? { ...item, quantity, subtotal: product.price * quantity } : item,
        );
    }
    return [
        ...order,
        {
            id: product.id,
            name: product.name,
            price: product.price,
            quantity: 1,
            subtotal: product.price,
        },
    ];
}

export function increaseQuantity(order: OrderItem[], id: number): OrderItem[] {
    return order.map((item) =>
        item.id === id
            ? {
                  ...item,
                  quantity: item.quantity + 1,
                  subtotal: item.price * (item.quantity + 1),
              }
            : item,
    );
}

export function decreaseQuantity(order: OrderItem[], id: number): OrderItem[] {
    return order.map((item) =>
        item.id === id
            ? {
                  ...item,
                  quantity: item.quantity - 1,
                  subtotal: item.price * (item.quantity - 1),
              }
            : item,
    );
}

export function removeItem(order: OrderItem[], id: number): OrderItem[] {
    return order.filter((item) => item.id !== id);
}

export function orderTotal(order: OrderItem[]): number {
    return order.reduce((sum, item) => sum + item.subtotal, 0);
}
