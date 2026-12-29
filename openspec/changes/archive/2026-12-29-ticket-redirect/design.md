# Design

## Context

`Payment/Ticket` se muestra tras la respuesta confirmada de `POST /payNow` y `Show.tsx` ya ejecutó `clearOrder()`. Ver `proposal.md` y `specs/orders/spec.md`.

## Goals / Non-Goals

**Goals:** devolver al cliente al inicio unos segundos después de mostrar el ticket, dejando tiempo para leerlo o imprimirlo.

**Non-Goals:** impresión real del ticket (fuera de alcance), historial de tickets ni botón manual adicional.

## Decisions

- **`useEffect` con `setTimeout` de 8000 ms y limpieza en el unmount:** llamar a `router.visit('/', { replace: true })` sustituye la entrada del ticket en el historial, así «Atrás» no vuelve a una pantalla ya impresa. `/` redirige a `/order/cafe` y el carrito ya quedó vacío en `onSuccess`.

## Risks / Trade-offs

- [Riesgo] El cliente necesite más tiempo para copiar el número → Mitigación: 8 segundos cubren la lectura del número destacado y el toast de éxito (4 s); el consecutivo diario se reinicia y el ticket sigue visible en el tablero de «Órdenes Listas» a partir del Módulo 13.
