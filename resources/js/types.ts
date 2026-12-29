// Tipos compartidos de aplicación (REQ-DATA-08).

export type PaymentMethod = 'TARJETA' | 'EFECTIVO';
export type PaymentStatus = 'PENDING' | 'PAID' | 'FAILED';
export type OrderStatus = 'PENDING' | 'READY' | 'DELIVERED';

export interface OrderItem {
    id: number;
    name: string;
    price: number;
    quantity: number;
    subtotal: number;
}

export interface ProductSummary {
    id: number;
    name: string;
    price: number;
}

export interface CategorySummary {
    id: number;
    name: string;
    slug: string;
}

export interface ProductsWithCategory {
    id: number;
    name: string;
    price: number;
    image: string;
    category: CategorySummary;
}

export interface OrderProductsWithProduct {
    id: number;
    order_id: number;
    product_id: number;
    quantity: number;
    product: ProductSummary;
}

export interface OrderWithProducts {
    id: number;
    name: string;
    total: number;
    status: boolean;
    order_ready_at: string | null;
    delivered_at: string | null;
    ticket_number: string;
    payment_id: number;
    order_products: OrderProductsWithProduct[];
}

export interface Ticket {
    ticket_number: string;
    name: string;
    total: number;
    method: PaymentMethod;
    status: OrderStatus;
}

export interface AdminProductFull {
    id: number;
    name: string;
    price: number;
    image: string;
    categoryId: number;
    available: boolean;
    unavailableReason: string | null;
    stock: number | null;
}

export interface AdminOrderProductFull {
    id: number;
    orderId: number;
    productId: number;
    quantity: number;
    product: AdminProductFull;
}

export interface AdminOrderWithProducts {
    id: number;
    ticketNumber: string;
    name: string;
    total: number;
    date: string;
    status: boolean;
    orderReadyAt: string | null;
    deliveredAt: string | null;
    orderProducts: AdminOrderProductFull[];
}

export type ReadyOrder = AdminOrderWithProducts;
