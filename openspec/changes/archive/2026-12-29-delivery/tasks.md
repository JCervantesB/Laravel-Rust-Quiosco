# Tasks

## 1. Tablero público de órdenes listas

- [x] 1.1 Implementar `ready_orders()` (top 5, `status = true`, `deliveredAt = null`, `orderReadyAt desc`, con `orderProducts` + `product`), `GET /orders` y `GET /orders/api` sin caché; verificar con `cargo test` que se devuelven 5 de 6 y que las entregadas no aparecen.
- [x] 1.2 Construir `LatestOrderItem` y `Orders/Ready` con `usePoll(1000)`, «Ordenes Listas», `Logo`, «Cargando...», «No hay ordenes listas» y jerarquía `Ticket #DDMM-` + últimos tres dígitos grandes y ámbar, sin botones de entrega; verificar con `npm run check` y la vista verificable de la Lección 13.3.

## 2. Registro de entrega y cierre del flujo

- [x] 2.1 Implementar `POST /admin/orders/deliver` idempotente (validación `order_id > 0` con `'Hay errores'`, solo `status = true` y `deliveredAt = null`) y el botón «Marcar Orden Entregada» en `/admin/orders/history`; verificar con `cargo test` sin sesión, con orden pendiente, doble entrega y recorrido completo del flujo.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-13`.
