# Gist 01 — Autenticación del personal y quiosco público

> Material del instructor para el módulo 4 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `auth`: dos roles de personal, login, logout, RBAC, gestión de cuentas, sesión y seed. El cliente del quiosco **no se autentica**.

---

## Capacidad `auth` — Autenticación y roles `[EXTENSIÓN]`

> **Hallazgo sobre el fuente:** no existe `User`, `Session`, login, logout ni protección de rutas; `/admin/*` es público. Se añade autenticación **solo para el personal**. El quiosco del cliente permanece público y entrega un ticket con el número de pedido como credencial de recogida.

### 3.1 REQ-AUTH-01 — Roles del sistema
Existen exactamente **dos** roles autenticados:

| Rol | Propósito | Alcance |
| --- | --- | --- |
| `ADMIN` | Administrador del quiosco | Acceso total: usuarios, categorías, productos, disponibilidad, órdenes, entrega y panel de administración |
| `COCINA` | Preparación y despacho | Ver órdenes pendientes, marcar completada, consultar historial y registrar entrega; **sin** acceso a CRUD de categorías, productos ni usuarios |

El **cliente no es un rol**: es una persona que usa el quiosco sin iniciar sesión, paga y recibe un `ticketNumber`.

*Escenario:* dado un usuario con rol `COCINA`, cuando intenta abrir `/admin/products`, entonces recibe `403 / No autorizado`.

### 3.2 REQ-AUTH-02 — Inicio de sesión (`/login`)
- Formulario `email` + `password`; ambos obligatorios.
- Valida credenciales contra la entidad `User` (`active = true`, hash verificado).
- Al éxito: crea sesión persistente y redirige a `/admin/orders` para **ambos** roles.
- Al fallo: mensaje genérico único (`Credenciales inválidas`), sin revelar si el email existe.
- *Escenario:* dado `admin@quiosco.local` con contraseña válida, cuando envía el formulario, entonces obtiene sesión `ADMIN` y es redirigido a `/admin/orders`.
- *Escenario:* dado un usuario inactivo, cuando intenta iniciar sesión, entonces se rechaza con `Credenciales inválidas`.

### 3.3 REQ-AUTH-03 — Cierre de sesión
- Toda vista autenticada ofrece "Cerrar sesión" en `AdminSidebar`.
- Invalida la sesión en servidor, elimina la cookie/token y redirige a `/login`.
- *Escenario:* dado un usuario autenticado, cuando cierra sesión y navega a `/admin/orders`, entonces es redirigido a `/login`.

### 3.4 REQ-AUTH-04 — Protección de rutas del personal y rutas públicas
- **Públicas, sin sesión:** `/`, `/order/[category]`, `/payment`, `startPayment`, `payNow`, `createOrder`, `/orders` y `/orders/api`.
- **Protegidas, con sesión válida:** `/admin`, `/admin/orders`, `/admin/orders/api`, `/admin/orders/history`, `completeOrder`, `deliverOrder`, `/admin/products`, `/admin/categories`, `/admin/users` y sus mutaciones.
- Sin sesión en una ruta protegida → redirección a `/login` (vistas) o `401` (endpoints JSON).
- Con sesión pero rol insuficiente → pantalla `403 / No autorizado` o `403` JSON.
- Si una sesión expira durante el polling de `/admin/orders` (`401`), redirigir a `/login`.

> **Entrega por fases:** en el Módulo 4 se instala el guardia de prefijo `/admin/*` (`401` sin sesión en endpoints, `403` por rol insuficiente) y un stub temporal de `GET /admin/orders/api` que devuelve `[]` con sesión válida; las órdenes reales y el polling llegan en el Módulo 12. Las rutas públicas declaradas arriba se habilitan en sus módulos respectivos (catálogo 6, carrito 9, pago 10, órdenes 11, tablero 13).

**Matriz RBAC (función de autoridad):**

| Ruta / Endpoint | Público | `ADMIN` | `COCINA` |
| --- | :---: | :---: | :---: |
| `/` → redirect `/order/cafe` | ✅ | ✅ | ✅ |
| `/login` | ✅ | ✅ | ✅ |
| `/order/[category]`, `/orders`, `/orders/api` | ✅ | ✅ | ✅ |
| `/payment`, `startPayment`, `payNow`, `createOrder` | ✅ | ✅ | ✅ |
| `/admin`, `/admin/orders`, `/admin/orders/api`, `/admin/orders/history` | ❌ 401 | ✅ | ✅ |
| `completeOrder`, `deliverOrder` | ❌ 401 | ✅ | ✅ |
| `/admin/products`, `/admin/products/*`, mutaciones de producto | ❌ 401 | ✅ | ❌ 403 |
| `/admin/categories`, mutaciones de categoría | ❌ 401 | ✅ | ❌ 403 |
| `/admin/users`, gestión de cuentas | ❌ 401 | ✅ | ❌ 403 |

*Escenario:* dado un visitante sin sesión, cuando solicita `GET /admin/orders/api`, entonces recibe `401`.
*Escenario:* dado un usuario con rol `COCINA`, cuando solicita `GET /admin/orders/api` en el Módulo 4, entonces recibe `200` con una lista vacía; desde el Módulo 12 devuelve las órdenes pendientes.

### 3.5 REQ-AUTH-05 — Gestión de cuentas (`/admin/users`, solo `ADMIN`)
- Listar cuentas: `id`, `name`, `email`, `role`, `active`, `createdAt`, sin `passwordHash`.
- Crear cuenta: `name`, `email` único, `password` (mín. 8 caracteres), `role` (`ADMIN` o `COCINA`), `active = true`.
- Editar cuenta: `name`, `role`, `active`; cambio de contraseña opcional; **no** permitir desactivar ni degradar al último `ADMIN` activo.
- Eliminar cuenta: **prohibido** si tiene sesiones o actividad administrativa que conservar; usar `active = false` en su lugar. Las órdenes ya no están ligadas a ninguna cuenta.
- *Escenario:* dado el último `ADMIN` activo, cuando se intenta degradar su rol a `COCINA`, entonces se rechaza con un mensaje de error.

### 3.6 REQ-AUTH-06 — Sesión
- La sesión tiene identificador opaco/token, `userId` y `expiresAt` (p. ej. 7 días, configurable).
- Toda petición **del personal** resuelve el usuario activo desde la sesión; si el usuario fue desactivado, la sesión deja de ser válida.
- *Escenario:* dado un usuario con rol `COCINA` desactivado por un `ADMIN`, cuando realiza una petición con su sesión anterior, entonces recibe `401`.

### 3.7 REQ-AUTH-07 — Seed de cuentas
- Al sembrar la BD se crean exactamente dos cuentas de personal:
  - `admin@quiosco.local` → `ADMIN`
  - `cocina@quiosco.local` → `COCINA`
- Contraseñas tomadas de variables de entorno (`SEED_ADMIN_PASSWORD`, `SEED_COCINA_PASSWORD`) o generadas y mostradas una sola vez; nunca hardcodeadas en el repositorio.
- *Escenario:* dado un entorno limpio, al ejecutar el seed existen las 2 cuentas con roles correctos y contraseñas verificables.

### 3.8 REQ-AUTH-08 — Auditoría mínima `[DECISIÓN]`
- Registrar `createdAt` en `User` y `Session`.
- Las órdenes **no** guardan `userId`: el cliente es público y se identifica solo por `Order.name` y `Order.ticketNumber` (`REQ-ORDER-07`).
- `Order.name` sigue siendo obligatorio y se muestra en el tablero de «Órdenes Listas» tal como en el original.

### 3.9 REQ-AUTH-09 — Encabezado de sesión en la UI `[DECISIÓN]`
- `AdminSidebar` muestra el nombre/rol del miembro del personal autenticado y el botón "Cerrar sesión", sin desplazar ni alterar el `Logo`, la navegación ni el grid original.
- `OrderSidebar` y `/orders` son públicos y **no** muestran encabezado de sesión ni botón de cierre.

---
