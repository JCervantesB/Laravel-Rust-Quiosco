# Tasks

## 1. Login, logout y bloqueo de cuentas inactivas

- [x] 1.1 Crear `GET /login` y `POST /login` con `#[laravel::auth::page(login)]`, formulario `email`+`password`, mensaje genérico `Credenciales inválidas`, redirección a `/admin/orders` y rechazo de usuarios `active = false`; añadir `POST /logout`. Verificar con pruebas HTTP que el login válido devuelve sesión, que el correo inexistente y la cuenta inactiva muestran el mismo mensaje y que tras logout `/admin/orders/api` devuelve `401`.

## 2. Frontera de `/admin/*` y matriz RBAC

- [x] 2.1 Aplicar el guardia de prefijo `/admin/*` y el control de rol `ADMIN`/`COCINA`, con `401` sin sesión en endpoints, `403` para rol insuficiente y stub de `GET /admin/orders/api` que devuelve `[]` con sesión válida. Verificar la matriz con `curl -i` y pruebas de integración `#[laravel::test]`.

## 3. Gestión de cuentas y encabezado de sesión

- [x] 3.1 Crear `/admin/users` (solo `ADMIN`) para listar, crear y editar cuentas sin exponer `passwordHash`, impidiendo desactivar o degradar al último `ADMIN` activo; comprobar que la sesión de un usuario desactivado deja de ser válida (`401`).
- [x] 3.2 Mostrar nombre/rol y «Cerrar sesión» solo en `AdminSidebar`; verificar con `npm run check`, `cargo test` y navegador que las vistas públicas no muestran encabezado de sesión.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-04`.
