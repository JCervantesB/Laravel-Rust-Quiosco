# Design

## Context

El proyecto ya tiene la tabla `users` extendida con `password_hash`, `role`, `active`, `created_at` y `remember_token`, la tabla `sessions` con FK a `users`, el guardia `auth.session::<model::Users<User>>()` en `src/app.rs`, 2 cuentas sembradas y utilidades de toasts. Ver `proposal.md` y `specs/staff-auth/spec.md`.

## Goals / Non-Goals

**Goals:**
- Login/logout del personal con mensaje genérico y throttle de la propia CLI.
- Frontera de `/admin/*` en servidor con distinción `401`/`403` por rol.
- Gestión de cuentas sin exponer secretos y protegiendo al último `ADMIN`.

**Non-Goals:**
- Autenticación del cliente ni `Order.userId` (el quiosco es público).
- Implementar `/admin/orders` con polling real (Módulo 12): aquí solo el stub de `/admin/orders/api`.
- Registro público ni recuperación de contraseña.

## Decisions

- **Guardia `Authenticate` sobre el grupo `/admin/*` + comprobación de `active`:** `Authenticate` gestiona invitados (`401` en JSON, `/login` en vistas) y la comprobación de `active = false` se aplica en la resolución del usuario para invalidar sesiones existentes.
- **Autorización por rol en los handlers del grupo administrativo:** `ADMIN` accede a todo; `COCINA` solo a órdenes y entrega. Un middleware de rol sobre `/admin/products`, `/admin/categories`, `/admin/users` devuelve `403` JSON o vista `403 / No autorizado`.
- **`auth.validate` + `auth.login` en `POST /login`:** permite devolver siempre `Credenciales inválidas` tanto si el correo no existe como si la cuenta está inactiva, conservando el throttle integrado (5 intentos/minuto); `Password` evita que la contraseña aparezca en logs.
- **Stub de `GET /admin/orders/api`:** devuelve `[]` con sesión válida en este módulo para hacer verificable la matriz RBAC sin inventar órdenes; se sustituye en el Módulo 12.
- **`AdminSidebar` con encabezado de sesión:** se añade en el layout administrativo sin tocar `OrderSidebar` ni `/orders`.

## Risks / Trade-offs

- [Riesgo] Si `Authenticate` no devuelve `401` para rutas `/admin/*` que aún no existen → Mitigación: registrar el stub de `/admin/orders/api` y aplicar el guardia al prefijo en el Módulo 4.
- [Riesgo] Exponer `password_hash` al serializar `User` → Mitigación: `#[serde(skip)]` ya aplicado, más proyección explícita de campos en `/admin/users`.
