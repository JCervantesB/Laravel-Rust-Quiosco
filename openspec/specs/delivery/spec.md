# delivery Specification

## Purpose

Cerrar el ciclo del quiosco con un tablero público que muestra las órdenes listas para recoger y una acción del personal que registra la entrega sin alterar la vista del cliente.

## Requirements

### Requirement: Tablero público «Ordenes Listas» (`REQ-DELIVERY-01`)

`/orders` SHALL ser público, sin sesión, con `usePoll(1000)`, `<p>Cargando...</p>` durante la carga, el título `<h1 class="text-center mt-20 text-6xl font-black">Ordenes Listas</h1>` y `Logo`. Con datos SHALL mostrar un grid `grid-cols-2 gap-5 max-w-5xl mx-auto mt-10` de `LatestOrderItem`; sin datos `<p class="text-center my-10">No hay ordenes listas</p>`. No SHALL incluir botones de entrega.

#### Scenario: Tablero sin sesión
- **WHEN** un cliente abre `/orders` sin iniciar sesión
- **THEN** ve «Ordenes Listas» y las tarjetas de las órdenes listas no entregadas

### Requirement: API de órdenes listas (`REQ-DELIVERY-02`)

`GET /orders/api` SHALL ser público, sin caché y devolver como máximo 5 órdenes con `orderReadyAt != null` y `deliveredAt = null`, ordenadas por `orderReadyAt` descendente, incluyendo `orderProducts` con `product` completo.

#### Scenario: Seis órdenes listas
- **WHEN** hay 6 órdenes listas no entregadas
- **THEN** `/orders/api` devuelve exactamente las 5 más recientes

### Requirement: Tarjeta del tablero (`REQ-DELIVERY-03`)

`LatestOrderItem` SHALL usar `bg-white shadow p-5 space-y-5 rounded-lg` y mostrar `Ticket #DDMM-` (`text-xl font-bold text-slate-600`) + últimos tres dígitos (`text-4xl font-black text-amber-500`), `Cliente: {order.name}` (`text-2xl font-bold text-slate-600`) y una lista `role="list"` con `({quantity}) {product.name}` (`text-lg`).

#### Scenario: Lectura rápida del ticket
- **WHEN** una orden lista con ticket `1512-001` aparece en el tablero
- **THEN** el cliente ve `Ticket #1512-` y `001` destacado en grande y ámbar

### Requirement: Registro de entrega (`REQ-DELIVERY-04`)

`POST /admin/orders/deliver` SHALL exigir `ADMIN`/`COCINA` y validar `order_id > 0` con `'Hay errores'`. Solo si `status = true` y `deliveredAt = null` SHALL fijar `deliveredAt = now()`; en `/admin/orders/history` el botón «Marcar Orden Entregada» SHALL estar disponible para esos roles, sin añadir botones a `LatestOrderItem`. Tras entregar, la orden deja de aparecer en `/orders` y `/orders/api` y conserva `deliveredAt` en el historial.

#### Scenario: Entrega sin sesión
- **WHEN** se envía `deliverOrder` sin sesión pidiendo JSON
- **THEN** responde `401`

#### Scenario: Entrega de una orden pendiente
- **WHEN** `COCINA` intenta entregar una orden con `status = false`
- **THEN** `deliveredAt` permanece `null` y la orden sigue pendiente

### Requirement: Transiciones sin retroceso (`REQ-DELIVERY-05`)

Los estados derivados SHALL ser `PENDING` (`status = false`), `READY` (`status = true, deliveredAt = null`) y `DELIVERED` (`deliveredAt != null`), con transiciones válidas solo `PENDING → READY → DELIVERED`, sin retroceder ni entregar dos veces la misma orden.

#### Scenario: Doble entrega
- **WHEN** se ejecuta dos veces `deliverOrder` sobre la misma orden
- **THEN** `deliveredAt` conserva su primer valor
