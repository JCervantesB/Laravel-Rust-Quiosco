# Proposal

## Why

Tras confirmar la orden, el cliente debe poder leer e imprimir su ticket, pero no hace falta que la pantalla quede bloqueada indefinidamente: una vez transcurridos unos segundos, el quiosco debe volver al inicio para atender al siguiente cliente.

## What Changes

- `Payment/Ticket` redirige automáticamente a `/` tras 8 segundos con `router.visit('/', { replace: true })`, cancelando el temporizador al desmontarse. `/` ya redirige a `/order/cafe`, con el carrito vacío por `clearOrder()`.

## Capabilities

### New Capabilities

Ninguna.

### Modified Capabilities

- `orders`: retorno automático al inicio tras mostrar el ticket.

## Impact

- `resources/js/pages/Payment/Ticket.tsx`.
