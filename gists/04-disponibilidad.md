# Gist 04 — Disponibilidad del producto

> Material del instructor para el módulo 8 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `availability`: atributo de disponibilidad, bloqueo en quiosco y control desde administración. **Este módulo implementa `REQ-AVAIL-01`, `02`, `04` y `05`**; la validación transaccional al confirmar pedido (`REQ-AVAIL-03`) se entrega en el Módulo 11 (`07-ordenes.md` §8.9), junto con `createOrder`.

---

## Capacidad `availability` — Disponibilidad del producto `[EXTENSIÓN]`

> El fuente no tiene disponibilidad: todo producto es siempre comprable.

### 6.1 REQ-AVAIL-01 — Atributo de disponibilidad
- `Product.available: Boolean`, default `true`; `Product.unavailableReason: String?`; `Product.stock: Int?` (opcional, `null` = sin control de stock).
- Los 59 productos del seed nacen `available = true` → experiencia visual idéntica al original.

### 6.2 REQ-AVAIL-02 — Bloqueo en el quiosco
- Si `available = false` (o su categoría está inactiva):
  - La tarjeta sigue visible con badge "No disponible".
  - El botón "Agregar" se deshabilita (o se sustituye por "No disponible").
  > La cláusula `addToOrder` de `REQ-AVAIL-02` se especifica en `05-carrito.md` (`REQ-CART-02`) y se implementa en el Módulo 9.
- *Escenario:* dado `cafe_01` marcado no disponible, cuando el cliente abre `/order/cafe`, entonces ve la tarjeta con "No disponible" y no puede agregarlo.

> **`REQ-AVAIL-03` — Validación en servidor al confirmar pedido `[EXTENSIÓN]`** se entrega en el Módulo 11 (`07-ordenes.md` §8.9): depende de `createOrder`, que aún no existe en este módulo. **No implementarlo aquí.**

### 6.4 REQ-AVAIL-04 — Control desde administración
- `/admin/products` muestra columna/indicador "Disponible" y permite alternar `available` sin editar el resto del formulario.
- `ProductForm` incluye checkbox "Disponible" (default `true`) y campo opcional "Motivo de no disponibilidad".
- Solo `ADMIN`.

### 6.5 REQ-AVAIL-05 — Efecto inmediato
- El cambio de disponibilidad surte efecto en la siguiente petición/carga del quiosco sin reiniciar sesiones ni limpiar caché global.

---
