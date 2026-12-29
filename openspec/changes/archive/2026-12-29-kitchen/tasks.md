# Tasks

## 1. Layout y enlaces de administración

- [x] 1.1 Reestructurar `AdminSidebar` + `AdminLayout` con Logo, `NAVEGACIÓN`, `AdminRoute` activo por `pathname.startsWith`, `Ver Quiosco` en pestaña nueva, enlaces de `ADMIN` ocultos a `COCINA`, nombre/rol y `Cerrar sesión`; aplicar el layout a todas las páginas `/admin/*` y verificar con `npm run check`.

## 2. Pendientes, comandas y completación

- [x] 2.1 Implementar `pending_orders()`, `GET /admin/orders/api` (sin caché, 401 sin sesión) y poblar `GET /admin/orders` con las órdenes pendientes + `orderProducts` + `product`; verificar con `cargo test`.
- [x] 2.2 Construir `OrderCard` y actualizar `Admin/Orders` con `usePoll(1000)`, «Cargando...», «Administrar Ordenes», grid y «No hay ordenes Pendientes»; verificar con `npm run check` y la vista verificable de la Lección 12.3.
- [x] 2.3 Implementar `POST /admin/orders/complete` idempotente con validación `order_id > 0` (`'Hay errores'`) y `GET /admin/orders/history` con `Admin/OrdersHistory`; verificar doble completación, 401 sin sesión y aparición en historial con `cargo test`.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-12`.
