# Design

## Context

La tabla `payments` y la restricción `Order.paymentId` existen desde el Módulo 3; el carrito en memoria y «Confirmar Pedido» existen desde el Módulo 9. Ver `proposal.md` y `specs/payments/spec.md`.

## Goals / Non-Goals

**Goals:**
- `startPayment` recalcula el total en servidor y registra un `Payment` con `reference` opaca y `expiresAt`.
- Pantalla `/payment` con los dos métodos simulados, total fidedigno y fallo configurable.

**Non-Goals:**
- `payNow`, `PENDING → PAID`, `Order`, `OrderProducts`, ticket e idempotencia: Módulo 11 (`REQ-PAYMENT-05`).
- Pasarela real, datos de tarjeta ni cuenta de cliente.

## Decisions

- **Sección de configuración `Payments`:** lee `PAYMENT_MODE` (default `sandbox`) y `PAYMENT_SIMULATE` (default vacío) desde la configuración de la aplicación, para que funcione igual en desarrollo y en `#[laravel::test]`.
- **El carrito viaja como `{id, quantity}` en `POST /startPayment`:** el servidor busca cada producto en BD, recalcula `price * quantity` y construye el resumen; cualquier `total` enviado por el cliente se ignora. Se aplica el guardia público de `REQ-TR-04` (validación de entrada, límite de cuerpo y rate limiting del framework).
- **`reference` opaca:** cadena hexadecimal aleatoria de 32 caracteres generada con `rand`, suficiente para identificar el intento sin exponer datos del cliente.
- **Datos del intento en sesión para `GET /payment`:** `startPayment` redirige a `/payment` y el handler lee el intento flasheado; si no hay intento, redirige al quiosco. `payNow` se añadirá en M11 sobre este mismo `reference`.

## Risks / Trade-offs

- [Riesgo] El botón «Pagar ahora» aún no confirma el pago en este módulo → Mitigación: se documenta explícitamente en la vista verificable que su acción llega con `payNow` en el Módulo 11; el camino de fallo de `PAYMENT_SIMULATE=fail` sí se dispara desde `startPayment`.
