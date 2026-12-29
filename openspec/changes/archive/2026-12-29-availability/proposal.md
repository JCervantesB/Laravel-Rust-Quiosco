# Proposal

## Why

El administrador necesita apagar un producto cuando se agota o no se puede preparar, sin que desaparezca de la carta; los 59 productos siguen naciendo disponibles para conservar la experiencia original.

## What Changes

- Añadir el control de `available` (checkbox, default `true`) y `unavailableReason` / `stock` opcionales al formulario de producto.
- Añadir el toggle «Disponible» en `/admin/products` que cambia el estado sin rellenar el resto del formulario, con efecto inmediato en la siguiente petición.
- Mostrar el badge «No disponible» y «Agregar» deshabilitado en `ProductCard` cuando `available = false`.

## Capabilities

### New Capabilities

- `availability`: atributo de disponibilidad, motivo y stock opcional, control administrativo y bloqueo visual en el quiosco.

### Modified Capabilities

Ninguna.

## Impact

- `src/http/handlers/products.rs`, `src/routes/web.rs`, `resources/js/components/ProductsTable.tsx`, `ProductForm.tsx`, `ProductCard.tsx` y `resources/js/pages/Admin/Products.tsx`.
