# Proposal

## Why

El cliente ya ve el catálogo, pero aún no puede reunir productos antes de pagar; el encargo define «Mi Pedido» como estado en memoria con acciones y límites exactos.

## What Changes

- Crear el estado `OrderItem[]` en memoria (no persistido entre recargas, propio de cada navegador) con las cinco acciones exactas: `addToOrder`, `increaseQuantity`, `decreaseQuantity`, `removeItem`, `clearOrder`.
- Conectar «Agregar» de `ProductCard` con `addToOrder`, rechazando productos no disponibles (`REQ-AVAIL-02`).
- Construir `ProductDetails` y completar `OrderSummary` con «Mi Pedido», «El pedido esta vacio», subtotales, total USD y el formulario con «Tu Nombre» y «Confirmar Pedido».
- Aplicar los límites `MIN_ITEMS = 1` y `MAX_ITEMS = 5` en los botones `+`/`-` del carrito, conservando la inconsistencia documentada de «Agregar», y ejecutar `clearOrder()` al cerrar sesión si quien usa el quiosco es personal.

## Capabilities

### New Capabilities

- `cart`: estado del carrito en memoria, filas, totales, límites y aislamiento por kiosco.

### Modified Capabilities

Ninguna.

## Impact

- `resources/js/context/CartContext.tsx`, `components/ProductDetails.tsx`, `components/ProductCard.tsx`, `components/OrderSummary.tsx`, `components/AdminSidebar.tsx`, `pages/Order/Category.tsx` y `app.tsx`.
