# Proposal

## Why

El quiosco ya muestra las categorías en el sidebar, pero `/` sigue enseñando la portada temporal del starter y `/order/{slug}` no tiene productos; el encargo exige el catálogo exacto de 59 artículos con layout de tres columnas.

## What Changes

- Sembrar los 59 productos exactos de `A-dataset.md` (nombres con duplicados y espacios finales, precios, imágenes y `categoryId`), de forma idempotente y tras las categorías.
- Construir `/order/{slug}` con el encabezado «Elige y personaliza tu pedido a continuación», el grid exacto y `ProductCard` (imagen 400x500, nombre, precio USD y botón «Agregar»).
- Completar el layout de tres columnas con `OrderSummary` en el lado derecho y redirigir `/` a `/order/cafe` para que la portada del starter deje de verse.

## Capabilities

### New Capabilities

- `catalog`: catálogo de productos por categoría, tarjetas de producto, layout del quiosco y consistencia del seed.

### Modified Capabilities

Ninguna.

## Impact

- `database/seeders/products.rs`, `src/models/product.rs`, `src/http/handlers/catalog.rs` (o `categories.rs`), `src/routes/web.rs`, `resources/js/components/ProductCard.tsx`, `OrderSummary.tsx` y `resources/js/pages/Order/Category.tsx`.
