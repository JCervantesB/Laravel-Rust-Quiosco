# Proposal

## Why

El intento de pago ya existe, pero todavía no se crea ninguna `Order`: el cliente paga sin recibir su ticket y la cocina no tiene pedidos que preparar.

## What Changes

- Añadir `POST /payNow` (público) que, en **una sola transacción**, marca `PENDING → PAID` con la `reference` de `startPayment`, valida disponibilidad y stock (`REQ-AVAIL-03`), recalcula el total y comprueba que coincide con `Payment.amount`, descuenta stock, crea `Order` + `OrderProducts` ligados a `paymentId` y asigna `ticketNumber` `DDMM-001` con `UNIQUE (serviceDay, ticketNumber)` y reintento ante colisión.
- Mostrar la pantalla de ticket tras pagar: `Ticket #DDMM-` en tamaño normal y los **últimos tres dígitos** en grande, negrita y ámbar, junto con nombre, total, método y «Conserva este número para recoger tu pedido».
- Mostrar «Pedido Realizado Correctamente» solo tras la confirmación del servidor y ejecutar `clearOrder()`; ante indisponibilidad, revertir todo y mostrar «El producto {name} ya no está disponible» por toast (`REQ-CART-06`).

## Capabilities

### New Capabilities

- `orders`: confirmación atómica de la orden ligada a un pago, ticket de recogida y validación de disponibilidad al confirmar.

### Modified Capabilities

Ninguna.

## Impact

- `src/http/handlers/payment.rs` (`payNow`), `src/http/handlers/orders.rs` (ticket), `src/routes/web.rs`, `resources/js/pages/Payment/Ticket.tsx`, `resources/js/pages/Payment/Show.tsx` y `resources/js/context/CartContext.tsx`.
