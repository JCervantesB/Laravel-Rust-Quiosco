# Proposal

## Why

El carrito aún no deja constancia de pago; el encargo exige que ninguna orden de preparación nazca sin un pago confirmado, empezando por un intento de pago registrado antes de crear la orden.

## What Changes

- Añadir `GET /payment` y `POST /startPayment` (públicos) con validación de entrada, límite de cuerpo y rate limiting (`REQ-TR-04`).
- Recalcular el total en servidor desde los precios vigentes de la BD, ignorando cualquier total enviado por el navegador, y crear un `Payment` en `PENDING` con `reference` opaca, `method`, `amount` y `expiresAt`.
- Ofrecer exactamente dos métodos simulados («Tarjeta simulada» / «Efectivo en mostrador»), sin pedir ni guardar datos de tarjeta, con `PAYMENT_MODE=sandbox` y fallo configurable `PAYMENT_SIMULATE=fail` que marca `FAILED`, muestra «Pago fallido, intenta de nuevo» y conserva el carrito sin crear `Order`.

## Capabilities

### New Capabilities

- `payments`: intento de pago simulado, total recalculado, métodos, fallo configurable y caducidad.

### Modified Capabilities

Ninguna.

## Impact

- `src/config/payments.rs`, `src/http/handlers/payment.rs`, `src/routes/web.rs`, `resources/js/pages/Payment/Show.tsx`, `resources/js/components/OrderSummary.tsx` y `resources/js/app.tsx`.
