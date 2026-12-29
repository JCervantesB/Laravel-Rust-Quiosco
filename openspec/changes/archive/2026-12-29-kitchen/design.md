# Design

## Context

`Order`, `OrderProducts` y `Payment` están consolidados desde M11; `show_orders` y `orders_api` en `src/http/handlers/admin.rs` son todavía stubs. Ver `proposal.md` y `specs/kitchen/spec.md`.

## Goals / Non-Goals

**Goals:**
- Un layout admin coherente para todas las páginas `/admin/*`, con enlaces yRoles diferenciados.
- Polling de 1000 ms sin caché, comandas completas y completación idempotente con historial.

**Non-Goals:**
- `/orders` y `/orders/api` públicos («Órdenes Listas»): Módulo 13.
- «Marcar Orden Entregada» y `deliveredAt`: Módulo 13.

## Decisions

- **`AdminLayout` + `AdminSidebar`:** componente común que envuelve `<aside>` y `<main>` con las clases del gist; `AdminRoute` calcula el activo con `pathname.startsWith(link.url)` vía `usePage().url` (o `window.location.pathname`) y aplica `bg-amber-400`. Se reutiliza en todas las páginas `Admin/*`.
- **Datos de `/admin/orders` y `/admin/orders/api`:** una única función `pending_orders()` en `admin.rs` consulta `orders` con `status = false` (ligadas a `payments.status = 'PAID'`), sus `order_products` y el `product` completo; serializa con `#[serde(rename_all = "camelCase")]` para coincidir con la estructura del gist. `show_orders` pasa `orders` como prop y `usePoll(1000)` recarga esa prop cada segundo; `orders_api` devuelve el mismo JSON con `Cache-Control: no-store`.
- **Idempotencia de `completeOrder`:** `UPDATE orders SET status = true, order_ready_at = now() WHERE id = {order_id} AND status = false` toca solo filas pendientes; repetir el envío no reasigna `orderReadyAt`. Se valida `order_id` como entero positivo con `InvalidInput::new().with("order_id", "Hay errores")`.
- **Historial:** `GET /admin/orders/history` consulta `status = true` (listas y entregadas) ordenadas por fecha descendente y renderiza `Admin/OrdersHistory` dentro del mismo layout.

## Risks / Trade-offs

- [Riesgo] El polling de 1 s sobrecarga la base de datos → Mitigación: una sola consulta acotada a `status = false` con índice existente `(status, order_ready_at)` y sin caché.
- [Riesgo] Doble clic en «Marcar Orden Completada» → Mitigación: `WHERE status = false` garantiza que `orderReadyAt` se fije una sola vez.
