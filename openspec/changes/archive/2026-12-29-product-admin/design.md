# Design

## Context

La tabla `products` y el modelo `Product` existen desde el Módulo 6 con 59 filas sembradas; `/admin/products` es hoy un stub protegido por `Authenticate` + `ensure_role(Role::Admin)`. Ver `proposal.md` y `specs/product-admin/spec.md`.

## Goals / Non-Goals

**Goals:**
- CRUD completo con paginación de 10, búsqueda `ILIKE`, validación literal y toasts.
- Imagen configurable sin credenciales externas.
- Protección de integridad frente a pedidos históricos.

**Non-Goals:**
- Toggle de disponibilidad y bloqueo en quiosco: Módulo 8 (aquí solo se muestra la columna «Disponible» y el campo del formulario).
- Subida a Cloudinary con cuenta real: el curso usa un proveedor local configurable.

## Decisions

- **Validación en el servidor con `invalid!` por campo:** cada mensaje literal se emite por separado para que el frontend muestre un toast por `issue.message`, conservando la errata del mensaje de `price` en la rama numérica.
- **`ILIKE '%...%'` en PostgreSQL para búsqueda insensible:** sin paginación, ordenado por `id`.
- **`ImageUpload` con selector local de assets / URL de Cloudinary en lugar del widget externo:** evita depender de `utgx56zx` y credenciales de terceros; el campo oculto `image` conserva el nombre o la URL y mantenerlo sin cambios preserva la imagen anterior.
- **Página de edición inexistente como vista `Admin/ProductNotFound`:** en lugar de reutilizar la 404 genérica «Categoría no encontrada», que sería contradictoria.

## Risks / Trade-offs

- [Riesgo] Un producto con `OrderProducts` no se puede borrar por la FK `RESTRICT` → Mitigación: comprobar el conteo antes de borrar y sugerir `available = false` con un mensaje literal.
