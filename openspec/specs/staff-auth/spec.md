# staff-auth Specification

## Purpose

Protege el panel del quiosco con autenticación para los dos roles de personal (`ADMIN` y `COCINA`) mientras mantiene público el quiosco del cliente, que se identifica únicamente por su ticket de recogida.

## Requirements

### Requirement: Roles del personal (`REQ-AUTH-01`)

El sistema SHALL reconocer exactamente dos roles autenticados: `ADMIN` y `COCINA`; el cliente público SHALL NO tener cuenta ni rol. `ADMIN` tiene acceso total y `COCINA` no puede gestionar categorías, productos ni cuentas.

#### Scenario: Rol de cocina sin acceso a administración de catálogo
- **WHEN** un usuario con rol `COCINA` intenta abrir `/admin/products`
- **THEN** recibe `403 / No autorizado`

### Requirement: Inicio de sesión y seed (`REQ-AUTH-02`, `REQ-AUTH-07`)

`GET /login` y `POST /login` SHALL validar `email` y `password` contra `User` con `active = true` y hash verificado, redirigir a `/admin/orders` para ambos roles y devolver siempre `Credenciales inválidas` ante credenciales incorrectas o cuenta inactiva. El seed SHALL crear `admin@quiosco.local` (`ADMIN`) y `cocina@quiosco.local` (`COCINA`) con contraseñas de variables de entorno.

#### Scenario: Login correcto del personal
- **WHEN** `admin@quiosco.local` envía su contraseña válida
- **THEN** obtiene sesión `ADMIN` y es redirigido a `/admin/orders`

#### Scenario: Credenciales incorrectas o cuenta inactiva
- **WHEN** se envía un correo inexistente, una contraseña incorrecta o una cuenta inactiva
- **THEN** se muestra `Credenciales inválidas` en todos los casos, sin distinguir el motivo

### Requirement: Cierre de sesión (`REQ-AUTH-03`)

Toda vista autenticada SHALL ofrecer «Cerrar sesión» en `AdminSidebar`; `POST /logout` SHALL invalidar la sesión en servidor, eliminar la cookie/token y redirigir a `/login`.

#### Scenario: Cerrar sesión
- **WHEN** un usuario autenticado cierra sesión y navega a `/admin/orders`
- **THEN** es redirigido a `/login`

### Requirement: Matriz RBAC y guardia de `/admin/*` (`REQ-AUTH-04`)

`/`, `/order/[category]`, `/payment`, `startPayment`, `payNow`, `createOrder`, `/orders` y `/orders/api` SHALL ser públicas. El prefijo `/admin/*` y las mutaciones `completeOrder` y `deliverOrder` SHALL exigir sesión: `401` sin sesión en endpoints (redirección a `/login` en vistas) y `403` con rol insuficiente. En este módulo `GET /admin/orders/api` devuelve `[]` con sesión válida como stub.

#### Scenario: Visitante sin sesión en endpoint protegido
- **WHEN** un visitante solicita `GET /admin/orders/api`
- **THEN** recibe `401`

#### Scenario: Rol insuficiente
- **WHEN** un usuario `COCINA` solicita `/admin/users` o `/admin/products`
- **THEN** recibe `403 / No autorizado`

#### Scenario: Acceso de cocina al stub de órdenes
- **WHEN** un usuario `COCINA` solicita `GET /admin/orders/api` en el Módulo 4
- **THEN** recibe `200` con una lista vacía

### Requirement: Gestión de cuentas (`REQ-AUTH-05`)

`/admin/users` SHALL ser accesible solo para `ADMIN`, listar `id`, `name`, `email`, `role`, `active` y `createdAt` sin `passwordHash`, y permitir crear (`password` mínimo 8 caracteres) y editar cuentas, rechazando desactivar o degradar al último `ADMIN` activo y prohibiendo eliminar cuentas.

#### Scenario: Proteger al último administrador
- **WHEN** se intenta degradar o desactivar al último `ADMIN` activo
- **THEN** la operación se rechaza con un mensaje de error

#### Scenario: Listado sin hash
- **WHEN** un `ADMIN` lista las cuentas
- **THEN** la respuesta no contiene `passwordHash`

### Requirement: Sesión y auditoría (`REQ-AUTH-06`, `REQ-AUTH-08`)

Toda petición del personal SHALL resolver el `User` activo desde la sesión con `expiresAt`; si el usuario fue desactivado, la sesión SHALL dejar de ser válida (`401`). `createdAt` SHALL registrarse en `User` y `Session`. Las órdenes SHALL NO guardar `userId`.

#### Scenario: Usuario desactivado con sesión anterior
- **WHEN** un `ADMIN` desactiva a un usuario `COCINA` que tenía sesión abierta
- **THEN** la siguiente petición con esa sesión recibe `401`

### Requirement: Encabezado de sesión en la UI (`REQ-AUTH-09`)

`AdminSidebar` SHALL mostrar el nombre/rol del personal autenticado y el botón «Cerrar sesión», sin desplazar el diseño original. `OrderSidebar` y `/orders` SHALL NO mostrar encabezado de sesión ni botón de cierre.

#### Scenario: Vistas públicas sin encabezado de sesión
- **WHEN** una persona sin sesión abre el quiosco público
- **THEN** no ve nombre de usuario ni «Cerrar sesión»
