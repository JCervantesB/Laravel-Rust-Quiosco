# Gist 05 — Carrito «Mi Pedido»

> Material del instructor para el módulo 9 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `cart`: estado en memoria, acciones exactas, filas del carrito y límites.
> **Este módulo implementa `REQ-CART-01..05`, `07` y la cláusula `addToOrder` de `REQ-AVAIL-02`**; la reacción a indisponibilidad al confirmar (`REQ-CART-06`) y el `clearOrder()` tras un pago confirmado se entregan en el Módulo 11 (`07-ordenes.md` §8.10).

---

## Capacidad `cart` — Carrito "Mi Pedido" `[ORIGINAL]`

### 7.1 REQ-CART-01 — Modelo de estado del carrito
```
OrderItem = { id: number, name: string, price: number, quantity: number, subtotal: number }
State     = { order: OrderItem[] }
```
Estado en memoria del cliente, **no persistido entre recargas** `[ORIGINAL]` `[DECISIÓN]`.

### 7.2 REQ-CART-02 — Acciones exactas `[ORIGINAL]`
| Acción | Comportamiento |
| --- | --- |
| `addToOrder(product)` | Descarta `categoryId` e `image`. Si `id` no existe: agrega `{id, name, price, quantity: 1, subtotal: price}`. Si existe: `quantity + 1`, `subtotal = price * (quantity + 1)`. Rechaza el producto si `available = false` o su categoría está inactiva (`REQ-AVAIL-02`) |
| `increaseQuantity(id)` | `quantity + 1`, `subtotal = price * nuevaCantidad` |
| `decreaseQuantity(id)` | `quantity - 1`, `subtotal = price * nuevaCantidad` |
| `removeItem(id)` | Filtra el ítem con ese `id` |
| `clearOrder()` | `order = []` |

*Escenario:* dado un producto de `$59.90`, al pulsar "Agregar" dos veces, el carrito contiene un único ítem con `quantity = 2`, `subtotal = 119.80`.

### 7.3 REQ-CART-03 — `ProductDetails` (fila del carrito) `[ORIGINAL]`
Tarjeta `shadow space-y-1 p-4 bg-white border-t border-gray-200`:
- `name` (`text-xl font-bold`) + botón `XCircleIcon` (`text-red-600 h-8 w-8`) → `removeItem(id)`.
- Precio unitario `text-2xl text-amber-500 font-black`.
- Control `flex gap-5 px-10 py-2 bg-gray-100 w-fit rounded-lg`:
  - `MinusIcon h-6 w-6` → `decreaseQuantity(id)`, deshabilitado si `quantity === MIN_ITEMS (1)`, `disabled:opacity-20`.
  - `quantity` (`text-lg font-black`).
  - `PlusIcon h-6 w-6` → `increaseQuantity(id)`, deshabilitado si `quantity === MAX_ITEMS (5)`, `disabled:opacity-10`.
- Subtotal: `Subtotal: {formatCurrency(item.subtotal)}` (`text-xl font-black text-gray-700`, valor `font-normal`).

*Escenario:* dado un ítem con `quantity = 1`, el botón `-` está deshabilitado y no puede reducirse a 0 por UI.
*Escenario:* dado un ítem con `quantity = 5`, el botón `+` está deshabilitado.

### 7.4 REQ-CART-04 — `OrderSummary` (panel derecho) `[ORIGINAL]`
- Título `<h1>` **"Mi Pedido"** (`text-4xl text-center font-black`).
- Vacío: `<p class="text-center my-10">El pedido esta vacio</p>` (texto literal).
- No vacío:
  - Lista de `ProductDetails`.
  - `Total a pagar: {formatCurrency(total)}` (`text-2xl mt-20 text-center`, valor `font-bold`), `total = Σ(quantity * price)`.
  - Formulario `w-full mt-10 space-y-5` con `<input name="name" placeholder="Tu Nombre">` y submit **`Confirmar Pedido`** (`py-2 rounded uppercase text-white bg-black w-full text-center cursor-pointer font-bold`).

### 7.5 REQ-CART-05 — Límite máximo `[DECISIÓN]`
- `MAX_ITEMS = 5` se aplica en los botones `+` del carrito, tal como en el original. El botón "Agregar" de la tarjeta no lo aplica en el fuente; **se conserva ese comportamiento para clon idéntico**, documentando la inconsistencia. Si se decide endurecerlo, aplicar también en `addToOrder` con toast informativo.

> **`REQ-CART-06` — Reacción a indisponibilidad `[EXTENSIÓN]`** se entrega en el Módulo 11 (`07-ordenes.md` §8.10): el servidor rechaza la orden al confirmar (`REQ-AVAIL-03`) y envía el error por toast. **No implementarlo aquí.**

### 7.7 REQ-CART-07 — Aislamiento por kiosco `[EXTENSIÓN]`
- El carrito es local al navegador del quiosco público, sin ligarse a ninguna cuenta ni sesión.
- `clearOrder()` se ejecuta al cerrar sesión si quien usa el quiosco es miembro del personal. Al confirmar un pedido pagado correctamente se ejecuta en el Módulo 11 (`REQ-PAYMENT-05`).
- Dos personas en dos dispositivos distintos no comparten carrito; recargar la página vacía el carrito, tal como en el original.

---
