# Gist 07 — Órdenes de compra

> Material del instructor para el módulo 11 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `orders`: confirmación, validación literal y persistencia atómica. **Este módulo implementa `REQ-ORDER-01..07` y recibe de los módulos anteriores `REQ-PAYMENT-05` (§8.8), `REQ-AVAIL-03` (§8.9) y `REQ-CART-06` (§8.10).**

---

## Capacidad `orders` — Orden de compra `[ORIGINAL]`

### 8.1 REQ-ORDER-01 — Confirmación de pedido `[ORIGINAL]`
Al enviar "Confirmar Pedido":
1. Construir `data = { name, total, order }`.
2. Validar con `OrderSchema` en cliente → un toast por cada error → detener si falla.
3. Abrir la pantalla de pago (`REQ-PAYMENT-03`): recalcular total, elegir método y pulsar «Pagar ahora».
4. Con la `reference` del `Payment` creado por `startPayment` (Módulo 10), `payNow` marca `PENDING → PAID` y ejecuta `createOrder` con validación en servidor, todo en una sola transacción (`REQ-PAYMENT-05`, §8.8).
5. Si hay `errors`, mostrar un toast por cada uno; si el pago falla, conservar el carrito y no crear `Order`.
6. Mostrar toast **`"Pedido Realizado Correctamente"`** y ejecutar `clearOrder()`.

> `[DECISIÓN]` El éxito se muestra **solo** cuando la creación fue confirmada por el servidor (evita el defecto del original de mostrar éxito ante un fallo silencioso); en el camino feliz la experiencia es idéntica.

### 8.2 REQ-ORDER-02 — `OrderSchema` (validación literal) `[ORIGINAL]`
```
name:   string, min(1, 'Tu Nombre es Obligatorio')
total:  number, min(1, 'Hay errores en la orden')
order:  array de {
          id: number, name: string, price: number,
          quantity: number, subtotal: number
        }
```
*Escenario:* dado `name = ""`, al confirmar se muestra toast `'Tu Nombre es Obligatorio'` y no se crea ninguna orden.

### 8.3 REQ-ORDER-03 — Persistencia atómica `[ORIGINAL + EXTENSIÓN]`
- En una sola transacción:
  1. Recalcular `total` en servidor a partir de los precios vigentes de BD y verificar disponibilidad (REQ-AVAIL-03).
  2. Verificar que el `Payment` está en `PAID`, que `Payment.amount` coincide con el total recalculado y que `Order.paymentId` no está ya usado (`REQ-PAYMENT-05`).
  3. Crear `Order { name, total, date: now(), serviceDay, status: false, orderReadyAt: null, deliveredAt: null, ticketNumber, paymentId }`, con `ticketNumber = "DDMM-001"` (8 caracteres) y `UNIQUE (serviceDay, ticketNumber)` (`REQ-ORDER-07`). Si dos pedidos del mismo día chocan en ese índice, se reintenta la transacción con el siguiente consecutivo.
  4. Crear un `OrderProducts` por cada ítem del carrito: `{ orderId, productId: item.id, quantity: item.quantity }`.
- Si cualquiera de los pasos falla, se revierte toda la transacción.
- *Escenario:* dado un carrito con 2 productos (cantidades 2 y 1) y un pago `PAID`, se crea 1 `Order` con `ticketNumber` único y 2 `OrderProducts` con `status = false`, `orderReadyAt = null`, `deliveredAt = null`.
- `[DECISIÓN]` El pago es prerrequisito de esta transacción (`REQ-PAYMENT-01`, `REQ-PAYMENT-05`): sin `Payment` confirmado no existe `Order`, y por tanto nada llega a cocina.

### 8.4 REQ-ORDER-04 — Estado inicial y visibilidad `[ORIGINAL]`
- La orden nace pendiente y aparece en `/admin/orders` en el siguiente ciclo de polling (≤ 1 s + latencia).
- No aparece aún en `/orders` (requiere `orderReadyAt != null`).

### 8.5 REQ-ORDER-05 — Acceso público `[EXTENSIÓN]`
- Crear orden: **público**, sin sesión ni cuenta de cliente (`REQ-AUTH-04`), siempre ligada a un `Payment` en `PAID`.

### 8.6 REQ-ORDER-06 — Error de validación del servidor `[DECISIÓN]`
- El servidor devuelve `{ errors: [ { message: string, ... } ] }` con los mismos mensajes que el cliente cuando la validación falla; el cliente los muestra como toasts.

### 8.7 REQ-ORDER-07 — Ticket de entrega `[EXTENSIÓN]`
- Al confirmar el pago, se entrega al cliente una pantalla de ticket con **`Ticket #{ticketNumber}`**, el nombre, el total, el método y la instrucción de conservarlo para recoger su pedido.
- `Order.ticketNumber` tiene **formato fijo `DDMM-001`** (8 caracteres, p. ej. `1512-001` para el primer pedido del 15 de diciembre): día y mes + guion + consecutivo de tres cifras del día. Se genera al crear la `Order` en la misma transacción. Nunca se usa un UID ni un número creciente sin límite: el cliente debe poder compararlo de un vistazo con el tablero.
- **Jerarquía visual:** el valor guardado y transmitido sigue siendo `1512-001`, pero al mostrarse se separa `Ticket #1512-` (`text-2xl font-bold text-slate-600`) y los **últimos tres dígitos `001`** en `text-6xl font-black text-amber-500`. El tamaño y el color hacen que el cliente lea su número de orden sin confundirlo con la fecha.
- **Retorno automático:** tras 8 segundos, suponiendo que el ticket se imprimió, la pantalla redirige a `/` (que lleva a `/order/cafe`) con el carrito vacío; la impresión física queda fuera de alcance.
- La unicidad es **por día** (`UNIQUE (serviceDay, ticketNumber)`); ante un choque entre dos pedidos simultáneos se reintenta con el siguiente consecutivo (`REQ-DATA-07`).
- El ticket es la única credencial de recogida: la cocina y el tablero público «Órdenes Listas» muestran el número para que el cliente sepa cuándo presentarse, sin exponer historial ni datos de otros clientes.
- *Escenario:* dado un pago confirmado el 15 de diciembre, cuando se crea la `Order`, entonces se muestra `Ticket #1512-001` y ese mismo número aparece en `/orders` cuando la orden pasa a lista.
- *Escenario:* dados dos pedidos simultáneos del mismo día, entonces reciben consecutivos distintos (`1512-001` y `1512-002`) gracias a la restricción compuesta y el reintento; otro día distinto vuelve a empezar en `DDMM-001`.

### 8.8 REQ-PAYMENT-05 — Transición atómica e idempotencia `[EXTENSIÓN]` `[reasignado desde 06-payment.md]`
- `payNow` recibe `reference`, marca `PENDING → PAID` y, **en la misma transacción**, ejecuta `createOrder` creando `Order` + `OrderProducts` (+ descuento de `stock`) y asignando `ticketNumber` (`REQ-DATA-07`, `REQ-ORDER-03`).
- `Order.paymentId` es `UNIQUE`: un pago `PAID` no puede generar dos órdenes, aunque la acción se repita o se envíe dos veces casi a la vez.
- Si falla la disponibilidad, el stock o la inserción de algún `OrderProducts`, se revierte todo, incluido el estado `PAID`, el descuento de stock y el consecutivo del ticket.
- Tras el éxito confirmado por el servidor se muestra `"Pedido Realizado Correctamente"` y se ejecuta `clearOrder()` (`REQ-CART-07`).
- *Escenario:* dado un pago `PAID`, cuando se ejecuta dos veces la confirmación con la misma `reference`, entonces existe exactamente una `Order` ligada a ese pago.
- *Escenario:* dado un producto desactivado tras abrir la pantalla de pago, cuando se pulsa «Pagar ahora», entonces la transacción se revierte, el pago no queda consumido y se muestra `"El producto {name} ya no está disponible"`.

### 8.9 REQ-AVAIL-03 — Validación en servidor al confirmar pedido `[EXTENSIÓN]` `[reasignado desde 04-disponibilidad.md]`
- `createOrder` verifica en la misma transacción que **todos** los `productId` existen, pertenecen a categoría activa y tienen `available = true`; si hay `stock`, verifica `quantity <= stock` y lo descuenta.
- Cualquier fallo revierte toda la transacción y devuelve un error claro: `"El producto {name} ya no está disponible"`.
- *Escenario:* dado un producto agregado al carrito que luego es desactivado por `ADMIN`, cuando el cliente confirma y paga, entonces **no** se crea la orden ni ningún `OrderProducts` y el pago no queda consumido.

### 8.10 REQ-CART-06 — Reacción a indisponibilidad `[EXTENSIÓN]` `[reasignado desde 05-carrito.md]`
- Si un ítem del carrito pasa a `available = false` antes de confirmar, el servidor rechaza la orden (`REQ-AVAIL-03`) y el cliente recibe `"El producto {name} ya no está disponible"` por toast, conservando el carrito.

---
