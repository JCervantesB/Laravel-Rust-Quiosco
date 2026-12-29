import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from 'react';

import {
    addToOrder as addItem,
    decreaseQuantity as decreaseItem,
    increaseQuantity as increaseItem,
    orderTotal,
    removeItem as removeOrderItem,
} from './cartLogic';

export interface OrderItem {
    id: number;
    name: string;
    price: number;
    quantity: number;
    subtotal: number;
}

export interface CartProduct {
    id: number;
    name: string;
    price: number;
    available: boolean;
    category_id?: number;
    image?: string;
}

interface CartContextValue {
    order: OrderItem[];
    total: number;
    addToOrder: (product: CartProduct) => void;
    increaseQuantity: (id: number) => void;
    decreaseQuantity: (id: number) => void;
    removeItem: (id: number) => void;
    clearOrder: () => void;
}

const CartContext = createContext<CartContextValue | null>(null);

export function CartProvider({ children }: { children: ReactNode }) {
    const [order, setOrder] = useState<OrderItem[]>([]);

    const addToOrder = useCallback((product: CartProduct) => setOrder((current) => addItem(current, product)), []);
    const increaseQuantity = useCallback((id: number) => setOrder((current) => increaseItem(current, id)), []);
    const decreaseQuantity = useCallback((id: number) => setOrder((current) => decreaseItem(current, id)), []);
    const removeItem = useCallback((id: number) => setOrder((current) => removeOrderItem(current, id)), []);
    const clearOrder = useCallback(() => setOrder([]), []);

    const total = useMemo(() => orderTotal(order), [order]);

    const value = useMemo(
        () => ({
            order,
            total,
            addToOrder,
            increaseQuantity,
            decreaseQuantity,
            removeItem,
            clearOrder,
        }),
        [order, total, addToOrder, increaseQuantity, decreaseQuantity, removeItem, clearOrder],
    );

    return <CartContext.Provider value={value}>{children}</CartContext.Provider>;
}

export function useCart(): CartContextValue {
    const value = useContext(CartContext);
    if (!value) {
        throw new Error('useCart debe usarse dentro de CartProvider');
    }
    return value;
}
