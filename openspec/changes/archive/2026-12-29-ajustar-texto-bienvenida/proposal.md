# Proposal

## Why

La portada generada por `laravel new --rust` muestra el texto de bienvenida de Laravel y no presenta el quiosco de comida rápida ni invita a entrar al catálogo.

## What Changes

- Sustituir el texto de bienvenida por defecto de la página principal por: *«Tu pedido, en un solo lugar. Elige una categoría, paga en el quiosco y recoge con tu ticket.»*
- Ofrecer un enlace hacia `/order/cafe` para entrar al catálogo del quiosco.
- No cambiar estilos, colores, botones ni ningún otro archivo.

## Capabilities

### New Capabilities

- `kiosk-welcome`: texto de bienvenida del quiosco y acceso al catálogo desde la portada pública.

### Modified Capabilities

Ninguna.

## Impact

- `resources/js/pages/Welcome.tsx`: único archivo afectado.
