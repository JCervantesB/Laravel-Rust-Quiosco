# Tasks

## 1. Seed y navegación pública

- [x] 1.1 Añadir seeder `categories` idempotente con las seis categorías exactas y `laravel db:seed` repetible; verificar ids, nombres, slugs e iconos en la BD.
- [x] 1.2 Crear `CategoryIcon`, `OrderSidebar` y `GET /order/{slug}` con resaltado `bg-amber-400` y `404` «Categoría no encontrada» para slug inexistente o inactivo; verificar con `cargo test` y `npm run check`.

## 2. CRUD administrativo

- [x] 2.1 Sustituir el stub de `/admin/categories` por el CRUD (listar, crear, editar, activar/desactivar, eliminar) protegido por `ADMIN`, con `slug` único, icono recalculado y borrado bloqueado con productos; verificar la matriz RBAC y los casos límite con `cargo test`.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-05`.
