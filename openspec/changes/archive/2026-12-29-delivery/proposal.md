# Proposal

## Why

El flujo se detiene en «orden lista»: el cliente no tiene tablero público para saber cuándo recoger su pedido y el personal no puede registrar que el producto ya se entregó.

## What Changes

- Añadir la vista pública `/orders` («Ordenes Listas») con `usePoll(1000)`, `Logo`, «Cargando...», «No hay ordenes listas», grid `grid-cols-2 gap-5 max-w-5xl mx-auto mt-10` y `LatestOrderItem` con `Ticket #DDMM-` + últimos tres dígitos grandes y ámbar, «Cliente: {name}» y la lista de productos, sin botones de entrega.
- Añadir `GET /orders/api` sin caché: top 5 de órdenes con `orderReadyAt != null`, `deliveredAt = null`, ordenadas por `orderReadyAt` descendente, con `orderProducts` y `product` completo.
- Añadir `POST /admin/orders/deliver` (`deliverOrder`, `ADMIN`/`COCINA`) con `OrderIdSchema`, que fija `deliveredAt = now()` solo si la orden está en `READY` y no entregada, y el botón «Marcar Orden Entregada» en `/admin/orders/history`.
- Garantizar las transiciones `PENDING → READY → DELIVERED` sin retroceso ni doble entrega.

## Capabilities

### New Capabilities

- `delivery`: tablero público de órdenes listas, top 5 y registro de entrega.

### Modified Capabilities

- `kitchen`: `/admin/orders/history` incorpora la acción «Marcar Orden Entregada».

## Impact

- `src/http/handlers/delivery.rs`, `src/http/handlers/kitchen.rs`, `src/routes/web.rs`, `resources/js/components/LatestOrderItem.tsx`, `resources/js/pages/Orders/Ready.tsx`, `resources/js/pages/Admin/OrdersHistory.tsx` y `resources/js/types.ts`.
