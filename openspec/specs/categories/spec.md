# categories Specification

## Purpose

Organiza el catálogo del quiosco en seis categorías con orden, iconos y estado fijados, y permite al administrador mantenerlas sin romper los productos ya asociados.

## Requirements

### Requirement: Catálogo inicial y navegación (`REQ-CAT-01`, `REQ-CAT-02`, `REQ-CAT-05`)

El seed idempotente SHALL crear exactamente seis categorías en este orden: `Café/cafe`, `Hamburguesas/hamburguesa`, `Pizzas/pizza`, `Donas/dona`, `Pasteles/pastel` y `Galletas/galletas`, con iconos `/icon_{slug}.svg`. `OrderSidebar` SHALL listar solo categorías activas en `sortOrder` y `id`, con `CategoryIcon` de 64x64, enlace `text-xl font-bold` a `/order/{slug}` y `bg-amber-400` en la activa. El `slug` SHALL ser único en la base de datos.

#### Scenario: Orden exacto de la navegación
- **WHEN** se abre el quiosco recién sembrado
- **THEN** `OrderSidebar` lista las seis categorías en el orden fijado y solo la activa lleva `bg-amber-400`

#### Scenario: Slug duplicado
- **WHEN** se intenta crear una categoría con un `slug` ya existente
- **THEN** la restricción UNIQUE de la base de datos lo rechaza

### Requirement: CRUD de categorías (`REQ-CAT-03`)

`/admin/categories` SHALL ser accesible solo para `ADMIN` y permitir crear, editar, activar/desactivar y eliminar categorías: `name` obligatorio, `slug` trim/minúsculas/`[a-z0-9-]+`/único, `icon` por defecto `/icon_{slug}.svg` recalculado al cambiar el slug, `active = true` por defecto y `sortOrder` entero. Eliminar SHALL bloquearse si existen productos asociados (FK `RESTRICT`).

#### Scenario: Crear categoría
- **WHEN** un `ADMIN` crea una categoría con `slug = "postres"` y `active = true`
- **THEN** aparece en `/admin/categories` y en `OrderSidebar`

#### Scenario: Rol insuficiente
- **WHEN** un usuario `COCINA` abre `/admin/categories`
- **THEN** recibe `403 / No autorizado`

#### Scenario: Eliminar con productos
- **WHEN** se intenta eliminar una categoría con productos asociados
- **THEN** la operación se rechaza por la FK `RESTRICT`

### Requirement: Ruta inexistente o inactiva (`REQ-CAT-04`)

`/order/{slug}` SHALL responder `404` con la pantalla «Categoría no encontrada» y enlace de retorno al quiosco si el slug no existe o la categoría está inactiva; las categorías inactivas SHALL desaparecer de `OrderSidebar`.

#### Scenario: Categoría inactiva
- **WHEN** un `ADMIN` desactiva `cafe` y se abre `/order/cafe`
- **THEN** responde `404` y «Café» desaparece de `OrderSidebar`
