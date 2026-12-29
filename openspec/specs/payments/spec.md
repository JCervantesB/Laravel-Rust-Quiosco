# payments Specification

## Purpose

Registra un intento de pago simulado antes de crear cualquier orden, recalculando el importe en servidor y permitiendo probar el camino de fallo sin cobrar dinero ni recoger datos bancarios.

## Requirements

### Requirement: Pago como condición de existencia (`REQ-PAYMENT-01`, `REQ-DATA-05`, `REQ-DATA-07`, `REQ-DATA-09`)

`Order.paymentId` SHALL ser NOT NULL + UNIQUE + FK RESTRICT hacia `Payment.id`, y ningún `Payment` SHALL guardar `userId`, datos de tarjeta ni credenciales de pasarela. Sin un pago confirmado no SHALL existir `Order`; este módulo crea solo intentos `PENDING`/`FAILED` y no implementa `payNow` ni `createOrder` (Módulo 11).

#### Scenario: Orden sin pago
- **WHEN** se intenta insertar una `Order` sin `paymentId`
- **THEN** la base de datos rechaza la inserción por la restricción NOT NULL

### Requirement: Métodos simulados y pantalla intermedia (`REQ-PAYMENT-02`, `REQ-PAYMENT-03`, `REQ-PAYMENT-06`)

`GET /payment` y `POST /startPayment` SHALL ser públicos, con validación de entrada, límite de cuerpo y rate limiting. La pantalla SHALL mostrar nombre, resumen, `Total a pagar: {formatCurrency(total)}` recalculado en servidor, los métodos exactos «Pago con Tarjeta» (`TARJETA`) y «Efectivo en mostrador» (`EFECTIVO`) y el botón «Pagar ahora», con `PAYMENT_MODE=sandbox`.

#### Scenario: Total recalculado
- **WHEN** el navegador envía un total manipulado junto con dos productos
- **THEN** el servidor ignora ese total y calcula `Payment.amount` desde los precios de la base de datos

### Requirement: Fallo configurable y caducidad (`REQ-PAYMENT-04`)

Con `PAYMENT_SIMULATE=fail`, `startPayment` SHALL marcar el pago `FAILED`, mostrar el toast «Pago fallido, intenta de nuevo», conservar el carrito y no crear ninguna `Order`. En cualquier otro caso el intento queda `PENDING` con `reference` opaca y `expiresAt`, listo para `payNow` en el Módulo 11.

#### Scenario: Pago forzado a fallar
- **WHEN** `PAYMENT_SIMULATE=fail` y el cliente inicia el pago
- **THEN** aparece «Pago fallido, intenta de nuevo», el carrito conserva sus ítems y no existe ninguna `Order`
