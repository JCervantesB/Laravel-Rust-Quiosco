# Proposal

## Why

El panel `/admin/products` es hoy un stub protegido; el administrador necesita mantener los 59 productos: paginar, buscar, dar de alta, editar, gestionar imágenes y borrar sin romper el historial de pedidos.

## What Changes

- Listado paginado de 10 filas por página con redirección cuando la página está fuera de rango, tabla de productos con categoría y columna «Disponible», y paginación « / ».
- Búsqueda por nombre insensible a mayúsculas en `/admin/products/search` con encabezado «Resultados de búsqueda: {search}» y «No hay resultados».
- Alta y edición (`/admin/products/new`, `/admin/products/{id}/edit`) con `ProductForm`, `ImageUpload` configurable, `ProductSchema` con mensajes literales (incluida la errata) y un toast por error.
- Página «Producto No Encontrado» con «Ir a Productos» y eliminación bloqueada si el producto tiene `OrderProducts` (sugerir `available = false`).

## Capabilities

### New Capabilities

- `product-admin`: administración paginada y búsqueda de productos, alta, edición, imagen y validaciones literales.

### Modified Capabilities

Ninguna.

## Impact

- `src/http/handlers/products.rs`, `src/routes/web.rs`, `resources/js/pages/Admin/Products*.tsx` y componentes `ProductsTable`, `ProductsPagination`, `ProductForm`, `ProductSearchForm`, `ImageUpload`.
