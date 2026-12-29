# Design

## Context

`payments` registro intentos `PENDING`/`FAILED` con `reference` opaca; `orders` y `order_products` existen desde el Módulo 3 con `Order.paymentId` NOT NULL + UNIQUE + FK RESTRICT y `UNIQUE (serviceDay, ticketNumber)`. Ver `proposal.md` y `specs/orders/spec.md`.

## Goals / Non-Goals

**Goals:**
- `payNow` atómico: pago `PAID` + `Order` + `OrderProducts` + stock + ticket en una sola transacción.
- Ticket legible `DDMM-001` con reintento por colisión y jerarquía visual de los últimos tres dígitos.
- Validación de disponibilidad al confirmar y reacción por toast.

**Non-Goals:**
- `/admin/orders` con `OrderCard` y polling real: Módulo 12.
- «Ordenes Listas» y entrega: Módulo 13.

## Decisions

- **Transacción única en `db::query!` + `transaction()`:** `laravel-rust` expone transacciones sobre la conexión; se usa una transacción para `UPDATE payments SET status='PAID' ... WHERE reference=... AND status='PENDING' RETURNING id`, las comprobaciones de disponibilidad/stock, `INSERT INTO orders` y `INSERT INTO order_products` + descuento de stock. Si cualquier paso falla, se revierte todo (incluido `PAID`).
- **Consecutivo diario con reintento:** se calcula `DDMM-001` a partir de `serviceDay` (fecha local) y `MAX(consecutivo)+1` del día; ante violación de `UNIQUE (serviceDay, ticketNumber)` se reintenta la transacción con el siguiente número. Nunca se usa un UID como ticket.
- **`serviceDay` y fecha local:** se obtiene en Rust con `laravel::time` / `chrono` disponible en el framework, o `CURRENT_DATE` de PostgreSQL con la zona configurada; el reintento usa el mismo `serviceDay`.
- **Pantalla de ticket `Payment/Ticket`:** `ticketNumber` se parte en `slice(..6)` (`Ticket #1512-`) y `slice(6..)` (`001`, `text-6xl font-black text-amber-500`), manteniendo el valor completo en la BD y en las props.
- **`clearOrder()` tras éxito:** `payNow` devuelve el ticket y el frontend vacía el carrito y muestra «Pedido Realizado Correctamente» solo al recibir la respuesta; en fallo conserva el carrito.

## Risks / Trade-offs

- [Riesgo] Dos solicitudes simultáneas calculan el mismo consecutivo → Mitigación: `UNIQUE (serviceDay, ticketNumber)` + reintento sobre el error de unicidad; el reintento está acotado a unos pocos intentos.
- [Riesgo] Un `Payment` ya `PAID` se reenvía → Mitigación: `UPDATE ... WHERE status='PENDING' RETURNING id` solo devuelve fila la primera vez y `Order.paymentId` UNIQUE impide duplicados.
