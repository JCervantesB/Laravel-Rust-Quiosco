# Gist 06 — Pago antes de la orden

> Material del instructor para el módulo 10 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `payments`: intento de pago simulado, métodos y fallo configurable. **Ninguna orden de preparación puede existir sin un pago confirmado.**
> **Este módulo implementa `REQ-PAYMENT-01..04` y la parte pública de `REQ-PAYMENT-06`**; la transición atómica `PENDING → PAID` junto con `payNow` y `createOrder` (`REQ-PAYMENT-05`) se entrega en el Módulo 11 (`07-ordenes.md` §8.8).

---

## Capacidad `payments` — Pago previo a la orden `[EXTENSIÓN]`

> **Hallazgo sobre el flujo anterior:** en el origen, «Confirmar Pedido» creaba la `Order` y esta aparecía de inmediato en `/admin/orders`, sin ninguna comprobación de pago. Se añade esta capacidad **antes** de `orders` y `kitchen` sin alterar las pantallas ni los textos `[ORIGINAL]` una vez pagado.

### REQ-PAYMENT-01 — El pago es condición de existencia de la orden
- Toda `Order` requiere `paymentId` obligatorio (`REQ-DATA-05`): **no puede crearse una orden de preparación sin un `Payment` en estado `PAID`**.
- La regla se garantiza en la base de datos (`NOT NULL` + `UNIQUE` + FK `RESTRICT` hacia `Payment.id`), no solo en la acción que confirma.
- *Escenario:* dado un intento de pago en `PENDING` o `FAILED`, cuando se intenta insertar una `Order` con ese `paymentId`, entonces la base de datos lo rechaza.

### REQ-PAYMENT-02 — Métodos simulados, sin datos reales
- La pantalla de pago ofrece exactamente dos métodos: **`TARJETA`** («Pago con Tarjeta») y **`EFECTIVO`** («Efectivo en mostrador»).
- Ninguno cobra dinero ni solicita número de tarjeta, CVV, cuenta ni credenciales de pasarela. Solo se guarda el método elegido y una `reference` opaca (`REQ-TR-04`).
- El modo se declara con `PAYMENT_MODE=sandbox` en `.env`; nunca se fija una pasarela real en el código.
- *Escenario:* dado un carrito válido, cuando el cliente elige «Pago con Tarjeta» y pulsa «Pagar ahora», entonces el pago se confirma en modo simulado sin recoger ningún dato bancario.

### REQ-PAYMENT-03 — Pantalla de pago y botón «Pagar ahora»
- Al enviar «Confirmar Pedido» con `name` válido (`REQ-ORDER-02`), se muestra una pantalla intermedia con:
  - el nombre del cliente,
  - el resumen de productos y cantidades,
  - `Total a pagar: {formatCurrency(total)}` recalculado en servidor a partir de precios vigentes (`REQ-TR-01`, `REQ-AVAIL-03`),
  - selector de método (`TARJETA` / `EFECTIVO`),
  - botón **`Pagar ahora`** (`bg-indigo-600 hover:bg-indigo-800 text-white w-full mt-5 p-3 uppercase font-bold cursor-pointer`).
- El importe del `Payment` debe coincidir con el total recalculado; si los precios cambiaron mientras tanto, se muestra el nuevo total antes de pagar.
- *Escenario:* dado un carrito con dos productos, cuando se abre la pantalla de pago, entonces el total mostrado coincide con el recalculado en servidor y en formato USD de dos decimales.

### REQ-PAYMENT-04 — Resultado configurable y camino de fallo
- `PAYMENT_SIMULATE=fail` fuerza el estado `FAILED`; en cualquier otro caso el intento queda en `PENDING` y se confirma a `PAID` mediante `payNow` en el Módulo 11 (`REQ-PAYMENT-05`, `07-ordenes.md` §8.8), dentro de la misma transacción que crea la `Order`.
- Al fallar: toast de error claro, **sin `Order`**, **sin `OrderProducts`** y **carrito intacto**; el cliente puede cambiar de método o reintentar.
- Un intento en `PENDING` caduca tras `expiresAt` sin crear ninguna orden.
- *Escenario:* dado `PAYMENT_SIMULATE=fail`, cuando el cliente pulsa «Pagar ahora», entonces aparece el toast de pago fallido, el carrito conserva sus ítems y no se crea ninguna `Order`.
- *Escenario:* sin `PAYMENT_SIMULATE=fail`, cuando el cliente envía «Pagar ahora» en el Módulo 10, entonces se crea un `Payment` en `PENDING` con `reference` opaca, `method` y `amount` recalculado, sin `Order` todavía.

> **`REQ-PAYMENT-05` — Transición atómica e idempotencia `[EXTENSIÓN]`** se entrega en el Módulo 11 (`07-ordenes.md` §8.8), donde se implementan `payNow` y `createOrder` en una sola transacción. **No implementarlo aquí.**

### REQ-PAYMENT-06 — Acceso público y efecto en cocina
- Pagar es **público**: cualquier persona en el quiosco puede usar `/payment`, `startPayment`, `payNow` y `createOrder` sin iniciar sesión (`REQ-AUTH-04`).
- El esquema impide que exista una `Order` sin `Payment` en `PAID`; el endpoint `createOrder` se implementa en el Módulo 11.
- Los endpoints públicos aplican validación de entrada, límite de cuerpo y rate limiting (`REQ-TR-04`).
- Los endpoints `/admin/orders/api` y `/orders/api` se añaden en los Módulos 12 y 13 y solo devolverán órdenes ligadas a un pago confirmado, con `ticketNumber`.
- *Escenario:* dado un intento de pago fallido, entonces no se crea ninguna `Order` y el carrito conserva sus ítems.

---
