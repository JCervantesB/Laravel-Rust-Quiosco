# Tasks

## 1. Base de pruebas separada

- [x] 1.1 Crear `neondb_test` en el mismo proyecto Neon de `.env` y escribir su cadena directa (sin `-pooler`) en `.env.testing` como `DATABASE_URL`, sin versionarlo; verificar que `cargo test` arranca limpio usando `refresh_database()` y no toca `neondb`.

## 2. Esquema e integridad

- [x] 2.1 Definir migraciones para `User`, `Session`, `Category`, `Product`, `Payment`, `Order` y `OrderProducts` con unicidades, `RESTRICT`/`CASCADE`, `Order.paymentId` NOT NULL + UNIQUE + FK y `UNIQUE (serviceDay, ticketNumber)`, más los índices recomendados; verificar con `laravel migrate` y pruebas de integración en `cargo test` que rechazan duplicados y órdenes sin pago.
- [x] 2.2 Declarar los tipos compartidos (`OrderItem`, `OrderWithProducts`, `ProductsWithCategory`, `PaymentMethod`, `PaymentStatus`, `Ticket`) en el código del proyecto; verificar que `npm run check` y `cargo test` pasan.

## 3. Sembrado y convenciones globales

- [x] 3.1 Sustituir el seeder de ejemplo por `#[seeder]` idempotentes en el orden `User → Category → Product`, leyendo las contraseñas del personal de `SEED_ADMIN_PASSWORD` y `SEED_COCINA_PASSWORD`; verificar que `laravel db:seed` funciona dos veces seguidas sin duplicados ni Secretos en el repositorio.
- [x] 3.2 Implementar `formatCurrency`, `getImagePath` y el sistema de toasts por `issue.message`, y comprobar que los 66 assets de `public/` se sirven y `/up` responde 200; verificar con `npm run check`, `cargo test` y peticiones HTTP.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-03`.
