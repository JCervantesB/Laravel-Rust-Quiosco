# Spec Delta

## Purpose

Cerrar la pantalla de ticket devolviendo al cliente al inicio del quiosco después de unos segundos, sin añadir pasos manuales ni conservar el carrito.

## MODIFIED Requirements

### Requirement: Ticket de entrega (`REQ-ORDER-07`, `REQ-DATA-07`)

Cada `Order` SHALL recibir un `ticketNumber` `DDMM-001`, único por `serviceDay` con reintento ante colisión, mostrado como `Ticket #DDMM-` + últimos 3 dígitos grandes, negrita y ámbar, junto a nombre, total, método y «Conserva este número para recoger tu pedido», sin `Order.userId`. Tras unos segundos la pantalla SHALL redirigir a `/` con el carrito vacío.

#### Scenario: Retorno automático tras mostrar el ticket
- **WHEN** el cliente ve la pantalla de ticket tras pagar
- **THEN** pasados 8 segundos navega a `/` y vuelve al quiosco con «Mi Pedido» vacío

#### Scenario: Dos pedidos el mismo día
- **WHEN** dos personas confirman pedidos el mismo `serviceDay`
- **THEN** reciben consecutivos distintos (`DDMM-001` y `DDMM-002`) gracias a la restricción compuesta y el reintento
