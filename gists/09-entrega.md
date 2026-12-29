# Gist 09 — Entrega del producto

> Material del instructor para el módulo 13 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `delivery`: «Ordenes Listas», top 5, registro de entrega y cierre del flujo.

---

## Capacidad `delivery` — Entrega del producto `[ORIGINAL + EXTENSIÓN]`

> El fuente termina en "Orden Lista" (`status = true`, `orderReadyAt`). Para cerrar el flujo hasta **entrega del producto** se añade `deliveredAt` y la acción `deliverOrder`, conservando intacta la pantalla de "Órdenes Listas".

### 10.1 REQ-DELIVERY-01 — `/orders` "Ordenes Listas" `[ORIGINAL]`
- Vista cliente con polling SWR a `/orders/api`, **`refreshInterval: 1000` ms**, `revalidateOnFocus: false`.
- Carga: `<p>Cargando...</p>`.
- Título `<h1 class="text-center mt-20 text-6xl font-black">Ordenes Listas</h1>` + `Logo`.
- Con datos: grid `grid-cols-2 gap-5 max-w-5xl mx-auto mt-10` de `LatestOrderItem`.
- Sin datos: `<p class="text-center my-10">No hay ordenes listas</p>` (texto literal).
- Acceso: **público**, sin sesión (`REQ-AUTH-04`). El cliente mira el tablero y presenta su `Ticket #{ticketNumber}` para recoger la compra.

### 10.2 REQ-DELIVERY-02 — `GET /orders/api` `[ORIGINAL + EXTENSIÓN]`
- Sin caché (`force-dynamic`).
- `take: 5`, `where: { orderReadyAt != null, deliveredAt = null }`, `orderBy: { orderReadyAt: 'desc' }`, `include: { orderProducts: { include: { product: true } } }`.
- Devuelve array JSON de `OrderWithProducts`.
- *Escenario:* dadas 6 órdenes listas no entregadas, se devuelven las 5 más recientes; una orden ya entregada no aparece.

### 10.3 REQ-DELIVERY-03 — `LatestOrderItem` `[ORIGINAL]`
- Tarjeta `bg-white shadow p-5 space-y-5 rounded-lg`.
- Identificador principal de recogida, con `ticketNumber` de formato fijo `DDMM-001` y la misma jerarquía visual del ticket: `Ticket #1512-` (`text-xl font-bold text-slate-600`) + **`001`** (`text-4xl font-black text-amber-500`). Los últimos tres dígitos destacan para que el cliente compare su número con el tablero de un vistazo.
- `Cliente: {order.name}` (`text-2xl font-bold text-slate-600`).
- Lista `role="list"`, `divide-y divide-gray-200 border-t border-gray-200 text-sm font-medium text-gray-500`, por ítem `({quantity}) {product.name}` (`text-lg`).

### 10.4 REQ-DELIVERY-04 — Registrar entrega `[EXTENSIÓN]`
- Acción/mutación `deliverOrder(order_id)` con `OrderIdSchema`.
- Valida `order_id > 0`, orden existente con `status = true` y `deliveredAt = null`; fija `deliveredAt = now()`.
- Disponible para `ADMIN` y `COCINA` en `/admin/orders/history` o en la pestaña de órdenes "Listas" dentro de `/admin/orders` (sin añadir botones a `LatestOrderItem`, para no alterar la vista del cliente).
- Tras entregar: desaparece de `/orders` y de pendientes; queda en historial con `deliveredAt`.
- *Escenario:* dado `order_id = 7` lista, cuando `COCINA` ejecuta `deliverOrder`, entonces `deliveredAt` se fija y la orden deja de aparecer en `/orders/api`.

### 10.5 REQ-DELIVERY-05 — Cierre del flujo `[EXTENSIÓN]`
- Estados derivados: `PENDING` (`status=false`), `READY` (`status=true, deliveredAt=null`), `DELIVERED` (`deliveredAt!=null`).
- Transiciones válidas: `PENDING → READY → DELIVERED`. No se permite retroceder ni entregar una orden pendiente.

---
