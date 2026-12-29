# Proposal

## Why

El starter deja `/admin/*` abierto y no distingue entre el personal que trabaja en el local y el cliente público del quiosco; el encargo exige proteger la administración con dos roles de personal sin dar cuenta al cliente.

## What Changes

- Añadir `/login` y `POST /login` con mensaje genérico único `Credenciales inválidas`, redirección a `/admin/orders` para ambos roles y bloqueo de cuentas inactivas.
- Añadir `POST /logout` con invalidación de sesión en servidor.
- Instalar el guardia de prefijo `/admin/*` (`401` sin sesión en endpoints, `403` por rol insuficiente) y la matriz RBAC completa, con stub temporal de `GET /admin/orders/api` para esta fase.
- Añadir `/admin/users` (solo `ADMIN`) para listar, crear y editar cuentas, impidiendo degradar o desactivar al último `ADMIN` activo, sin exponer `passwordHash`.
- Comprobar que la sesión de un usuario desactivado deja de ser válida y mostrar el encabezado de sesión solo en `AdminSidebar`.
- Sembrar exactamente dos cuentas (`admin@quiosco.local`, `cocina@quiosco.local`) con contraseñas de variables de entorno.

## Capabilities

### New Capabilities

- `staff-auth`: autenticación del personal, sesiones, roles, matriz RBAC y gestión de cuentas del quiosco público.

### Modified Capabilities

Ninguna.

## Impact

- `src/routes/web.rs`, `src/http/handlers/`, `src/http/middleware/`, `src/models/user.rs`, `database/seeders/mod.rs` y vistas `resources/js/pages/Auth/Login.tsx`, `Admin/Users.tsx` y componente `AdminSidebar`.
