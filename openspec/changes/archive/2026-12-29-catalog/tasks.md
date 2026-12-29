# Tasks

## 1. Dataset y seed de 59 productos

- [x] 1.1 Crear el modelo `Product` y el seeder `products` con las 59 filas exactas de `A-dataset.md` (nombres, precios, imágenes y `categoryId`, conservando duplicados y espacios finales), idempotente por `image` y ejecutado después de `categories`; verificar que `laravel db:seed` dos veces deja exactamente 59 productos y los conteos 14/8/11/14/6/6.

## 2. Catálogo y layout de tres columnas

- [x] 2.1 Construir `ProductCard` y la página `/order/{slug}` con el encabezado, grid y textos literales de `T-transversal.md`, más `OrderSummary` en la tercera columna y la redirección `/` → `/order/cafe`; verificar con `npm run check`, `cargo test` y la vista en el navegador (precios `$59.90`, imágenes servidas, breakpoints).

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-06`.
