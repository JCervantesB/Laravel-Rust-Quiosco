# integration Specification

## Purpose

Garantizar que el Quiosco 1.0 se verifica como un todo con recorridos automatizados de principio a fin y que los pendientes quedan documentados por escrito.

## Requirements

### Requirement: Regresión E2E del ciclo completo (`REQ-TR-01`, `REQ-TR-02`)

`npx playwright test` SHALL ejecutar el recorrido público + `COCINA` completo: cliente agrega productos, escribe su nombre, paga y ve el ticket; `COCINA` marca la orden completada en `/admin/orders`; el cliente ve su `Ticket #DDMM-` en `/orders`; `COCINA` pulsa «Marcar Orden Entregada» en `/admin/orders/history` y el ticket desaparece de `/orders`.

#### Scenario: Ciclo completo con un pedido
- **WHEN** se ejecuta la suite E2E con `laravel dev`
- **THEN** el pedido recorre `PENDING → READY → DELIVERED` y las aserciones de cada pantalla pasan sin intervención manual

### Requirement: Pendientes escritos

`PENDIENTES.md` SHALL listar el trabajo fuera de alcance con su motivo, de modo que no se confunda con funcionalidad entregada: notificaciones por correo, categorías adicionales, búsqueda avanzada, hoja de ruta pública y endurecer el límite de «Agregar» a 5.

#### Scenario: Consulta de pendientes
- **WHEN** se abre `PENDIENTES.md` al cerrar el curso
- **THEN** cada pendiente aparece con la razón por la que quedó fuera del alcance
