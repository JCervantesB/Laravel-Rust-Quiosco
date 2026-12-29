# Proposal

## Why

El quiosco todavía no muestra ninguna categoría de comida ni permite al administrador mantenerlas; el encargo fija seis categorías en orden exacto y un CRUD protegido.

## What Changes

- Sembrar idempotentemente las seis categorías (`Café`, `Hamburguesas`, `Pizzas`, `Donas`, `Pasteles`, `Galletas`) con ids 1..6, slugs e iconos exactos.
- Construir `OrderSidebar` con `Logo`, `CategoryIcon` de 64x64, resaltado `bg-amber-400` sobre el slug activo y borde superior/inferior `border-gray-200`.
- Habilitar `/order/{slug}` para categorías activas y `404` «Categoría no encontrada» para inexistentes o inactivas.
- Construir `/admin/categories` (solo `ADMIN`) con crear, editar, activar/desactivar y eliminar bloqueado si hay productos asociados; recalcular `/icon_{slug}.svg` al cambiar el slug.

## Capabilities

### New Capabilities

- `categories`: catálogo inicial de seis categorías, navegación lateral y CRUD administrativo.

### Modified Capabilities

Ninguna.

## Impact

- `database/seeders/mod.rs`, `src/http/handlers/categories.rs`, `src/routes/web.rs`, `resources/js/components/CategoryIcon.tsx`, `OrderSidebar.tsx` y páginas `Order/Category.tsx`, `Admin/Categories.tsx`.
