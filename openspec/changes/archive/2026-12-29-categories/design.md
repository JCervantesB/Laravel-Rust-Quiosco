# Design

## Context

La tabla `categories` ya existe desde el Módulo 3 con `slug` UNIQUE, `active` y `sort_order`; `/admin/categories` y `/admin/products` son stubs protegidos por `Authenticate` + `ensure_role(Role::Admin)`. Ver `proposal.md` y `specs/categories/spec.md`.

## Goals / Non-Goals

**Goals:**
- Seed idempotente de las seis categorías exactas.
- Navegación pública por categorías con paridad de clases e iconos.
- CRUD administrativo con integridad garantizada por la BD.

**Non-Goals:**
- Tarjetas de producto ni panel «Mi Pedido» (Módulos 6 y 9).
- Subida de imágenes de categorías (se usan los 6 SVG fijos).

## Decisions

- **Seeder `categories` con `upsert` por `slug`:** permite re-ejecutar `laravel db:seed` sin duplicados; asigna `id` 1..6 en un entorno limpio y `sort_order` igual al id.
- **Consulta de `Category` por `slug` y `active = true` en `/order/{slug}`:** si no hay fila activa, `or_abort(404)` con vista «Categoría no encontrada».
- **`OrderSidebar` compartido por las páginas públicas:** recibe `categories` y `activeSlug` como props de Inertia; `bg-amber-400` solo cuando `category.slug === activeSlug`.
- **Borrado con FK `RESTRICT`:** el servidor devuelve un error de validación antes de intentar el `DELETE` cuando existen `OrderProducts` vinculados a productos de esa categoría (la FK de `products.category_id` ya bloquea la eliminación en la BD).

## Risks / Trade-offs

- [Riesgo] Re-ejecutar el seed tras editar el nombre de una categoría podría sobrescribirlo → Mitigación: `first_or_create` por `slug` en lugar de `upsert` con actualización de nombre.
