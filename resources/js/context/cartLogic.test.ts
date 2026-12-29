import { describe, expect, it } from 'vitest';

import {
    MAX_ITEMS,
    MIN_ITEMS,
    addToOrder,
    decreaseQuantity,
    increaseQuantity,
    orderTotal,
    removeItem,
} from './cartLogic';

const cafe = { id: 1, name: 'Café Caramel con Chocolate', price: 59.9, available: true };

describe('carrito en memoria (REQ-CART-01..05, REQ-AVAIL-02)', () => {
    it('agrega dos veces el mismo producto sumando cantidad y recalculando subtotal', () => {
        let order = addToOrder([], cafe);
        order = addToOrder(order, cafe);
        expect(order).toHaveLength(1);
        expect(order[0].quantity).toBe(2);
        expect(order[0].subtotal).toBeCloseTo(119.8);
        expect(orderTotal(order)).toBeCloseTo(119.8);
    });

    it('rechaza productos no disponibles', () => {
        expect(addToOrder([], { ...cafe, available: false })).toEqual([]);
    });

    it('mantiene límites 1..5 en los controles', () => {
        expect(MIN_ITEMS).toBe(1);
        expect(MAX_ITEMS).toBe(5);
        let order = addToOrder([], cafe);
        for (let i = 0; i < 4; i += 1) {
            order = increaseQuantity(order, cafe.id);
        }
        expect(order[0].quantity).toBe(5);
        order = decreaseQuantity(order, cafe.id);
        expect(order[0].quantity).toBe(4);
        expect(order[0].subtotal).toBeCloseTo(59.9 * 4);
        order = removeItem(order, cafe.id);
        expect(order).toEqual([]);
    });
});
