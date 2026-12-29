# kiosk-welcome Specification

## Purpose

Presenta el quiosco de comida rápida en la portada pública y ofrece un acceso directo al catálogo para iniciar un pedido sin iniciar sesión.

## Requirements

### Requirement: Texto de bienvenida del quiosco

La portada pública SHALL mostrar exactamente el texto «Tu pedido, en un solo lugar. Elige una categoría, paga en el quiosco y recoge con tu ticket.» y un enlace al catálogo en `/order/cafe`, sin exigir sesión.

#### Scenario: Portada pública

- **WHEN** una persona abre la portada sin iniciar sesión
- **THEN** ve el texto acordado y el enlace al catálogo
