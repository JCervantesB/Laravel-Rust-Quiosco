# Tasks

## 1. Transacción atómica y ticket

- [x] 1.1 Implementar `POST /payNow`: `PENDING → PAID` + validación de disponibilidad/stock (`REQ-AVAIL-03`) + recálculo y comprobación frente a `Payment.amount` + `Order` + `OrderProducts` + descuento de stock + `ticketNumber` `DDMM-001` con `UNIQUE (serviceDay, ticketNumber)` y reintento, todo en una transacción; verificar con `cargo test` doble envío, indisponibilidad revertida y consecutivos diarios.

## 2. Pantalla de ticket y cierre del carrito

- [x] 2.1 Mostrar `Ticket #DDMM-` + últimos tres dígitos grandes y ámbar con nombre, total, método y «Conserva este número para recoger tu pedido»; mostrar «Pedido Realizado Correctamente» y ejecutar `clearOrder()` solo tras el éxito, y «El producto {name} ya no está disponible» por toast en el fallo; verificar con `npm run check` y la vista verificable de la Lección 11.3.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-11`.
