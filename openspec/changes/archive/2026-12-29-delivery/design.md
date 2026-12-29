# Design

## Context

M12 dejó `Order` con `status = true` y `orderReadyAt` fijado al completar; `delivered_at` existe desde el Módulo 3 y `/admin/orders/history` ya lista listas y entregadas. Ver `proposal.md` y `specs/delivery/spec.md`.

## Goals / Non-Goals

**Goals:**
- Tablero público legible a un segundo de latido, sin botones de entrega ni sesión.
- Registro de entrega protegido e idempotente, cerrando `PENDING → READY → DELIVERED`.

**Non-Goals:**
- Impresión física del ticket, cuentas de cliente ni historial público.

## Decisions

- **Una consulta compartida `ready_orders()` en `delivery.rs`:** selecciona `o.status = true AND o.delivered_at IS NULL`, `ORDER BY o.order_ready_at DESC LIMIT 5`, con `order_products` + `product` completo, y serializa `camelCase` como en M12. `show_ready_orders` entrega `orders` como prop y `usePoll(1000, { only: ['orders'] })` la refresca; `ready_orders_api` devuelve el mismo vector con `cache-control: no-store`.
- **`deliver_order` en `kitchen.rs`:** reutiliza el patrón de `complete_order` (`#[laravel::input]`, `Valid`, `InvalidInput` con `'Hay errores'`, `Authenticated<User>`) y ejecuta `UPDATE orders SET delivered_at = now() WHERE id = {order_id} AND status = true AND delivered_at IS NULL`, por lo que una orden pendiente o ya entregada no se modifica. Se añade `POST /admin/orders/deliver` dentro del grupo autenticado junto a `/admin/orders/complete`.
- **`LatestOrderItem`:** reutiliza el tipo `AdminOrderWithProducts` (alias `ReadyOrder`) y aplica literalmente la jerarquía `slice(0, 5)` / `slice(5)` del ticket.

## Risks / Trade-offs

- [Riesgo] El tablero público expone nombres de clientes → Mitigación: es el comportamiento original del quiosco (el cliente compara su número y nombre en pantalla); se limita a 5 órdenes listas y nunca incluye datos de pago ni identificadores de usuario.
- [Riesgo] Entrega concurrente → Mitigación: `WHERE delivered_at IS NULL` hace idempotente la segunda petición y conserva la primera marca de tiempo.
