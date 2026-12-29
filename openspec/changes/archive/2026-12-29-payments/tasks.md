# Tasks

## 1. Intento de pago y total recalculado

- [x] 1.1 Crear `POST /startPayment` y `GET /payment` (públicos), sección `Payments`, recálculo del total en servidor, `reference` opaca, `expiresAt` y `PAYMENT_SIMULATE=fail`; verificar con `cargo test` que no se crea `Order`, que el total manipulado se ignora y que un intento fallido no deja orden.

## 2. Pantalla intermedia

- [x] 2.1 Conectar «Confirmar Pedido» con `/startPayment` y construir `Payment/Show` con nombre, resumen, `Total a pagar:`, «Pago con Tarjeta», «Efectivo en mostrador», «Pagar ahora» y el toast «Pago fallido, intenta de nuevo»; verificar con `npm run check` y la vista verificable de la Lección 10.3.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-10`.
