# Gist 08 — Cocina y administración de órdenes

> Material del instructor para el módulo 12 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `kitchen`: layout `/admin`, polling de 1000 ms, tarjetas y completación.

---

## Capacidad `kitchen` — Gestión y preparación de órdenes `[ORIGINAL]`

### 9.1 REQ-KITCHEN-01 — Layout `/admin` `[ORIGINAL]`
- `md:flex`: `<aside class="md:w-72 md:h-screen bg-white">` con `AdminSidebar` + `<main class="md:flex-1 md:h-screen md:overflow-y-scroll bg-gray-100 p-5">` + `ToastNotification`.
- `AdminSidebar`: `Logo`, título `NAVEGACIÓN` (`uppercase font-bold text-sm text-gray-600 text-center mt-10`), enlaces en este orden:
  1. `/admin/orders` → `Ordenes`
  2. `/admin/products` → `Productos`
  3. `/order/cafe` → `Ver Quiosco` (`target="_blank"`)
  4. `[EXTENSIÓN]` `/admin/categories` → `Categorías` (solo `ADMIN`)
  5. `[EXTENSIÓN]` `/admin/users` → `Usuarios` (solo `ADMIN`)
  6. `[EXTENSIÓN]` Nombre/rol del usuario + `Cerrar sesión` (REQ-AUTH-09)
- `AdminRoute`: `font-bold text-lg border-t border-gray-200 p-3 last-of-type:border-b`; si `pathname.startsWith(link.url)` → `bg-amber-400`.

### 9.2 REQ-KITCHEN-02 — `/admin/orders` `[ORIGINAL]`
- Vista de cliente con polling SWR a `/admin/orders/api`, **`refreshInterval: 1000` ms**, `revalidateOnFocus: false`.
- Carga: `<p>Cargando...</p>`.
- Heading: **`Administrar Ordenes`**.
- Con datos: grid `grid-cols-1 lg:grid-cols-2 2xl:grid-cols-3 gap-5 mt-5` de `OrderCard`.
- Sin datos: `<p class="text-center">No hay ordenes Pendientes</p>` (texto literal).
- Acceso: `ADMIN`, `COCINA`.

### 9.3 REQ-KITCHEN-03 — `GET /admin/orders/api` `[ORIGINAL]`
- Sin caché (`force-dynamic`).
- Devuelve JSON de todas las órdenes con `status = false`, incluyendo `orderProducts` y, dentro de cada uno, `product` completo.
- Estructura: `Order { id, ticketNumber, name, total, date, status, orderReadyAt, deliveredAt, orderProducts: [{ id, orderId, productId, quantity, product }] }`.
- *Escenario:* dadas 2 órdenes pendientes y 1 completada, el endpoint devuelve exactamente las 2 pendientes.
- *Escenario:* dado un intento de pago fallido o pendiente, el endpoint no devuelve ninguna orden: toda `Order` existente está ligada a un `Payment` en `PAID` (`REQ-PAYMENT-01`, `REQ-PAYMENT-06`).

### 9.4 REQ-KITCHEN-04 — `OrderCard` `[ORIGINAL]`
- `Cliente: {order.name}` (`text-2xl font-medium text-gray-900`).
- `Productos Ordenados:` (`text-lg font-medium`).
- `<dl>`: por cada ítem `({quantity}) {product.name}` con `border-t border-gray-200 pt-4`.
- Fila total: `Total a Pagar: {formatCurrency(order.total)}`.
- Formulario `action={completeOrder}` con hidden `name="order_id" value={order.id}` y submit **`Marcar Orden Completada`** (`bg-indigo-600 hover:bg-indigo-800 text-white w-full mt-5 p-3 uppercase font-bold cursor-pointer`).

### 9.5 REQ-KITCHEN-05 — `completeOrder` `[ORIGINAL]`
- Valida `order_id` con `OrderIdSchema`: `string → parseInt → > 0` (`'Hay errores'`).
- Si válido: actualiza la orden `status = true`, `orderReadyAt = now()`.
- Solo aplica si `status = false` (idempotente; no reasigna `orderReadyAt` de una orden ya lista).
- Revalida/refresca `/admin/orders`; la orden desaparece de pendientes y pasa a `/orders`.
- Acceso: `ADMIN`, `COCINA`.
- *Escenario:* dado `order_id = 7` pendiente, al ejecutar `completeOrder` entonces `status = true`, `orderReadyAt` queda fijado y aparece en `/orders`.

### 9.6 REQ-KITCHEN-06 — Filtro de estado en historial `[DECISIÓN]`
- Vista `/admin/orders/history` (solo `ADMIN`/`COCINA`) lista órdenes listas y entregadas con fecha, nombre y total, para trazabilidad sin alterar `/admin/orders`.

---
