# Proposal

## Why

El cliente ya puede pagar y recibir su ticket, pero la cocina todavía ve una lista vacía fija y no existe forma de pasar una orden a «lista»: el pedido se queda sin preparar y sin rastro consultable.

## What Changes

- Reestructurar el layout `/admin` con `AdminSidebar` (Logo, `NAVEGACIÓN`, enlaces con estado activo `bg-amber-400`, `Ver Quiosco` en pestaña nueva, enlaces `Categorías`/`Usuarios` solo para `ADMIN` y bloque de usuario + `Cerrar sesión`) y `main` con scroll propio.
- Alimentar `/admin/orders` con `usePoll(1000)` y `OrderCard` (textos literales «Cliente:», «Productos Ordenados:», «Total a Pagar:», «Marcar Orden Completada»), con «Cargando...» y «No hay ordenes Pendientes».
- Implementar `GET /admin/orders/api` (sin caché, solo `ADMIN`/`COCINA`) con las órdenes `status = false`, sus `orderProducts` y cada `product` completo.
- Implementar `POST /admin/orders/complete` (`completeOrder`, idempotente: valida `order_id > 0` con `'Hay errores'`, fija `status = true` y `orderReadyAt = now()` solo la primera vez).
- Añadir `/admin/orders/history` con las órdenes listas y entregadas (fecha, nombre y total), sin alterar `/admin/orders`.

## Capabilities

### New Capabilities

- `kitchen`: layout de administración, polling de pendientes, tarjetas de comanda, completación idempotente e historial.

### Modified Capabilities

Ninguna.

## Impact

- `src/http/handlers/admin.rs`, `src/routes/web.rs`, `resources/js/components/AdminSidebar.tsx`, `resources/js/components/AdminLayout.tsx`, `resources/js/components/OrderCard.tsx`, `resources/js/pages/Admin/Orders.tsx`, `resources/js/pages/Admin/OrdersHistory.tsx` y las demás páginas `/admin/*` para usar el layout común.
