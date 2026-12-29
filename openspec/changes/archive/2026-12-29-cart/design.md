# Design

## Context

`ProductCard` ya muestra los 59 productos y `OrderSummary` es hoy un panel estático con «El pedido esta vacio». Ver `proposal.md` y `specs/cart/spec.md`.

## Goals / Non-Goals

**Goals:**
- Estado en memoria compartido entre `ProductCard` y `OrderSummary` durante la navegación Inertia, sin `localStorage` ni sesión de servidor.
- Acciones exactas y límites 1..5 en los controles de cantidad.

**Non-Goals:**
- Persistencia entre recargas (se conserva deliberadamente el comportamiento del original).
- `REQ-CART-06` (reacción a indisponibilidad al confirmar) y `clearOrder()` tras pago: Módulo 11.
- Enviar el pedido al servidor: Módulo 10 (`/payment`) y Módulo 11 (`createOrder`).

## Decisions

- **Contexto de React montado en `createInertiaApp({ setup })`:** así el estado sobrevive a los cambios de categoría sin recarga completa y se comparte entre todas las páginas, pero se pierde al recargar el navegador (`REQ-CART-01`, `REQ-CART-07`).
- **`addToOrder` valida `product.available`:** aplica la cláusula `REQ-AVAIL-02` trasladada desde el Módulo 8; el botón «Agregar» ya estaba deshabilitado en UI, pero la acción también rechaza el producto si se invoca directamente.
- **`MAX_ITEMS` solo en `increaseQuantity` desde `ProductDetails`:** se conserva la inconsistencia documentada de «Agregar» (`REQ-CART-05`), que no limita a 5.
- **`clearOrder()` en `AdminSidebar` al cerrar sesión:** cubre `REQ-CART-07` para el personal que usa el quiosco.

## Risks / Trade-offs

- [Riesgo] El botón «Confirmar Pedido» todavía no hace nada y puede parecer roto → Mitigación: el Módulo 10 lo conecta con `/payment`; se documenta en la vista verificable de este módulo.
