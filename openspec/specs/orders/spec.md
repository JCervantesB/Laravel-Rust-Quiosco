# orders Specification

## Purpose

Cierra el pago simulado creando la orden de preparación de forma atómica y entregando al cliente un ticket corto y legible como única credencial de recogida, sin cuenta ni historial por usuario.

## Requirements

### Requirement: Transacción ligada al pago (`REQ-ORDER-03`, `REQ-ORDER-05`, `REQ-PAYMENT-05`)

`POST /payNow` SHALL ser público y recibir `reference`; en una sola transacción SHALL marcar `PENDING → PAID`, recalcular el total desde precios vigentes, verificar que coincide con `Payment.amount` y que `Order.paymentId` no está usado, crear `Order` + `OrderProducts` y descontar `stock`. Un pago `PAID` no SHALL generar dos órdenes aunque `payNow` se envíe dos veces.

#### Scenario: Doble envío de payNow
- **WHEN** se envía dos veces `payNow` con la misma `reference`
- **THEN** existe exactamente una `Order` ligada a ese pago

### Requirement: Validación literal y éxito (`REQ-ORDER-01`, `REQ-ORDER-02`, `REQ-ORDER-06`)

El servidor SHALL validar `name` con `Tu Nombre es Obligatorio` y `total > 0` con `Hay errores en la orden`, mostrando un toast por cada `issue.message`. El toast «Pedido Realizado Correctamente» SHALL aparecer solo tras la confirmación del servidor.

#### Scenario: Nombre vacío
- **WHEN** se envía `payNow` con `name = ""`
- **THEN** aparece `Tu Nombre es Obligatorio` y no se crea ninguna `Order`

### Requirement: Disponibilidad en la transacción (`REQ-AVAIL-03`, `REQ-CART-06`)

Antes de crear la orden SHALL verificarse que todos los `productId` existen, pertenecen a categoría activa, tienen `available = true` y `quantity <= stock` si hay stock. Cualquier fallo SHALL revertir toda la transacción —incluido `PAID` y el descuento de stock— y devolver el toast «El producto {name} ya no está disponible», conservando el carrito.

#### Scenario: Producto desactivado tras abrir el pago
- **WHEN** se desactiva un producto del carrito antes de pulsar «Pagar ahora»
- **THEN** se revierte todo, el pago no queda consumido y aparece «El producto {name} ya no está disponible»

### Requirement: Ticket de entrega (`REQ-ORDER-07`, `REQ-DATA-07`)

Cada `Order` SHALL recibir un `ticketNumber` `DDMM-001`, único por `serviceDay` con reintento ante colisión, mostrado como `Ticket #DDMM-` + últimos 3 dígitos grandes, negrita y ámbar, junto a nombre, total, método y «Conserva este número para recoger tu pedido», sin `Order.userId`. Tras unos segundos la pantalla SHALL redirigir a `/` con el carrito vacío.

#### Scenario: Retorno automático tras mostrar el ticket
- **WHEN** el cliente ve la pantalla de ticket tras pagar
- **THEN** pasados 8 segundos navega a `/` y vuelve al quiosco con «Mi Pedido» vacío

#### Scenario: Dos pedidos el mismo día
- **WHEN** dos personas confirman pedidos el mismo `serviceDay`
- **THEN** reciben consecutivos distintos (`DDMM-001` y `DDMM-002`) gracias a la restricción compuesta y el reintento

### Requirement: Estado inicial y cierre del carrito (`REQ-ORDER-04`, `REQ-CART-07`)

La orden nace pendiente (`status = false`, `orderReadyAt = null`, `deliveredAt = null`), sin aparecer todavía en «Órdenes Listas». Tras el éxito confirmado SHALL mostrarse «Pedido Realizado Correctamente» y ejecutarse `clearOrder()`.

#### Scenario: Orden recién creada
- **WHEN** el servidor confirma la orden
- **THEN** existe 1 `Order` pendiente con sus `OrderProducts` exactos y el carrito queda vacío
