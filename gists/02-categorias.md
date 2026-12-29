# Gist 02 — Categorías

> Material del instructor para el módulo 5 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `categories`: catálogo inicial de seis categorías, navegación y CRUD.

---

## Capacidad `categories` — Categorías de productos

### 4.1 REQ-CAT-01 — Catálogo inicial `[ORIGINAL]`
Seis categorías sembradas en este orden exacto (id 1..6):

| id | name | slug | Icono |
| --- | --- | --- | --- |
| 1 | `Café` | `cafe` | `/icon_cafe.svg` |
| 2 | `Hamburguesas` | `hamburguesa` | `/icon_hamburguesa.svg` |
| 3 | `Pizzas` | `pizza` | `/icon_pizza.svg` |
| 4 | `Donas` | `dona` | `/icon_dona.svg` |
| 5 | `Pasteles` | `pastel` | `/icon_pastel.svg` |
| 6 | `Galletas` | `galletas` | `/icon_galletas.svg` |

*Escenario:* dado un entorno recién sembrado, `OrderSidebar` lista exactamente esas 6 categorías en ese orden.

### 4.2 REQ-CAT-02 — Navegación por categorías `[ORIGINAL]`
- `OrderSidebar` (ancho `md:w-72`, `bg-white`, `md:h-screen`) contiene `Logo` y la lista de categorías activas en orden `sortOrder`, luego `id`.
- Cada `CategoryIcon`:
  - Icono `64x64` desde `/icon_{slug}.svg`.
  - Enlace `text-xl font-bold` hacia `/order/{slug}` con `category.name`.
  - Si `category.slug === slug activo` → contenedor con `bg-amber-400`.
  - Borde `border-t border-gray-200`, último con `border-b`.
- *Escenario:* dado el slug activo `pizza`, el ítem "Pizzas" tiene `bg-amber-400` y los otros no.

### 4.3 REQ-CAT-03 — CRUD de categorías (`/admin/categories`) `[EXTENSIÓN]`
Solo `ADMIN`. Lista con `id`, `name`, `slug`, `# productos`, `active`, `sortOrder` y acciones Crear / Editar / Activar-Desactivar / Eliminar.

| Operación | Reglas |
| --- | --- |
| Crear | `name` obligatorio (trim, mín. 1); `slug` obligatorio (trim, minúsculas, `[a-z0-9-]+`, **único**); `icon` opcional (por defecto `/icon_{slug}.svg`); `active = true`; `sortOrder` entero |
| Editar | Mismas validaciones; si cambia `slug` y no se define `icon` explícito, usar `/icon_{nuevo_slug}.svg` |
| Activar/Desactivar | Inactiva → no aparece en `OrderSidebar`, `/order/{slug}` responde 404, sus productos no son comprables |
| Eliminar | **Bloquear** si existen productos asociados (FK `RESTRICT`); ofrecer reasignarlos antes |

*Escenario:* dado un usuario con rol `ADMIN`, cuando crea una categoría con `slug = "postres"`, entonces aparece en `/admin/categories` y, si está activa, en `OrderSidebar`.
*Escenario:* dado un slug ya existente, cuando se intenta crear otra categoría con él, entonces se rechaza con error de unicidad.
*Escenario:* dado un usuario con rol `COCINA`, cuando abre `/admin/categories`, entonces recibe `403`.

### 4.4 REQ-CAT-04 — Ruta inexistente `[DECISIÓN]`
- Si `/order/{slug}` no corresponde a ninguna categoría activa → 404 con pantalla "Categoría no encontrada" y enlace de retorno al quiosco.
- *Escenario:* dado `slug = "inexistente"`, al abrir `/order/inexistente` se muestra 404.

### 4.5 REQ-CAT-05 — Persistencia `[ORIGINAL + EXTENSIÓN]`
- Entidad `Category` según §12.1; `slug` con restricción `UNIQUE`.
- *Escenario:* al insertar dos categorías con el mismo `slug`, la BD rechaza la segunda.

---
