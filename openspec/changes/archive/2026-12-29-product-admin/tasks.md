# Tasks

## 1. Listado paginado y búsqueda

- [x] 1.1 Crear `GET /admin/products` (paginación de 10, redirect fuera de rango, tabla con categoría y columna «Disponible») y `GET /admin/products/search` (`ILIKE` insensible, sin paginación, «Resultados de búsqueda: {search}» / «No hay resultados»), solo `ADMIN`; verificar con `cargo test` y `npm run check`.

## 2. Alta, edición, imagen y validaciones

- [x] 2.1 Crear `/admin/products/new`, `/admin/products/{id}/edit`, «Producto No Encontrado», `ProductForm`, `ImageUpload` configurable y servicios de creación/actualización con `ProductSchema` literal y un toast por error; verificar que editar sin nueva imagen conserva `image`.
- [x] 2.2 Crear eliminación protegida por `OrderProducts` (FK `RESTRICT`) con sugerencia de `available = false`; verificar con `cargo test` y la vista verificable de la Lección 7.3.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-07`.
