# cart Specification

## Purpose

Reúne los productos que el cliente elige en el quiosco público dentro de «Mi Pedido», con cantidades, subtotales y total en dólares, manteniendo el estado en memoria y propio de cada navegador.

## Requirements

### Requirement: Estado y acciones exactas (`REQ-CART-01`, `REQ-CART-02`)

El carrito SHALL ser un array de `OrderItem { id, name, price, quantity, subtotal }` en memoria, sin persistencia entre recargas y propio de cada navegador del quiosco público. Las acciones SHALL ser `addToOrder(product)` (descarta `categoryId` e `image`; si el `id` existe suma 1 y recalcula `subtotal = price * quantity`; rechaza si `available = false` o su categoría está inactiva conforme a `REQ-AVAIL-02`), `increaseQuantity(id)`, `decreaseQuantity(id)`, `removeItem(id)` y `clearOrder()`.

#### Scenario: Agregar dos veces el mismo producto
- **WHEN** se pulsa «Agregar» dos veces sobre un producto de `$59.90`
- **THEN** «Mi Pedido» contiene un único ítem con `quantity = 2` y `subtotal = $119.80`

### Requirement: Filas y panel derecho (`REQ-CART-03`, `REQ-CART-04`)

`ProductDetails` SHALL mostrar nombre, precio unitario, controles `-`/`+` y `Subtotal: {formatCurrency(item.subtotal)}`, con botón rojo `XCircleIcon` para `removeItem(id)`. `OrderSummary` SHALL mostrar «Mi Pedido», «El pedido esta vacio» cuando esté vacío, `Total a pagar: {formatCurrency(total)}` y el formulario con `<input name="name" placeholder="Tu Nombre">` y «Confirmar Pedido».

#### Scenario: Carrito vacío
- **WHEN** no hay ítems
- **THEN** se muestra «El pedido esta vacio» y no aparece «Total a pagar:»

### Requirement: Límites y comportamiento conservado (`REQ-CART-05`)

`MIN_ITEMS = 1` y `MAX_ITEMS = 5` SHALL aplicarse en los botones `-` y `+` del carrito, deshabilitándolos en los extremos con `disabled:opacity-20` y `disabled:opacity-10`. El botón «Agregar» de la tarjeta SHALL NO aplicar el límite de 5, conservando la inconsistencia del original.

#### Scenario: Límites en los controles
- **WHEN** un ítem llega a `quantity = 5` o baja a `quantity = 1`
- **THEN** el botón `+` se deshabilita en 5 y el botón `-` se deshabilita en 1

### Requirement: Aislamiento por kiosco (`REQ-CART-07`)

Dos personas en dispositivos distintos SHALL NO compartir carrito, y recargar la página SHALL vaciarlo. `clearOrder()` SHALL ejecutarse al cerrar sesión si quien usa el quiosco es miembro del personal; el vaciado tras un pago confirmado se entrega en el Módulo 11.

#### Scenario: Recarga de página
- **WHEN** una persona recarga el navegador con ítems en «Mi Pedido»
- **THEN** el carrito queda vacío
