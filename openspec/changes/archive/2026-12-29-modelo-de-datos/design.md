# Design

## Context

El starter de Laravel Rust 0.7 incluye cuatro migraciones (`users`, `sessions`, `cache`, `jobs`), un seeder de ejemplo, `DB_CONNECTION=postgres` con `DATABASE_URL` de Neon ya configurada y 9 skills oficiales en `.agents/skills/`. Los assets de los 66 archivos ya están copiados en `public/`. Ver `proposal.md` para la motivación y `specs/` para el contrato.

## Goals / Non-Goals

**Goals:**
- Esquema completo con restricciones en la base de datos y seeders idempotentes.
- Utilidades compartidas de formato e imágenes usables desde el Módulo 6 en adelante.
- Aislamiento de la base de pruebas para `cargo test` (`refresh_database()`).

**Non-Goals:**
- Implementar login, catálogo, carrito, pago ni órdenes (módulos 4–11).
- Llamar a una pasarela real ni guardar datos bancarios.

## Decisions

- **Migraciones aditivas sobre el esquema del starter:** las migraciones son forward-only, así que no se edita la migración inicial de `users`; una migración amplía `users` (`password` → `password_hash`, `role`, `active`, conservando `remember_token` porque `#[derive(Authenticatable)]` lo exige) y `sessions` (FK `user_id` → `users.id` con `CASCADE`, `expires_at`, `created_at`), conservando `payload`/`last_activity` para el driver `SESSION_DRIVER=database`. Otras cinco migraciones crean `categories`, `products`, `payments`, `orders` y `order_products`, con `UNIQUE (service_day, ticket_number)` y FK `RESTRICT`/`CASCADE`. Alternativa descartada: recrear `sessions` desde cero, que rompería el driver de sesiones del framework.
- **`Order.paymentId` NOT NULL + UNIQUE + FK RESTRICT ya en el Módulo 3:** la regla «sin pago confirmado no existe orden» queda garantizada por el esquema antes de que exista el flujo de pago; el Módulo 10 solo crea intentos `PENDING`/`FAILED` y el Módulo 11 completa `payNow` + `createOrder` en una transacción.
- **Sembradores `#[seeder]` idempotentes:** `laravel db:seed` ejecuta el seeder `database` en una transacción; `upsert`/`first_or_create` evita fallos al repetirlo y respeta el orden `User → Category → Product`.
- **Base de pruebas separada en Neon:** `.env.testing` con una segunda base (`neondb_test`) y cadena directa (sin `-pooler`), porque `refresh_database()` construye bases aisladas y el pooler en modo transacción no soporta operaciones de sesión necesarias para migraciones.
- **Formato e imágenes en utilidades compartidas:** `formatCurrency` en el frontend y `getImagePath` accesible desde backend/frontend, siguiendo literales de `REQ-TR-01` y `REQ-TR-03`.

## Risks / Trade-offs

- [Riesgo] `laravel db:seed` repetido sobre un seeder naive falla por `User.email` UNIQUE → Mitigación: `first_or_create`/`upsert` y verificación de idempotencia en 3.3, 5.3 y 6.3.
- [Riesgo] Neon suspende el compute por inactividad y la primera petición tarda → Mitigación: petición de calentamiento antes de cronometrar latencias.
- [Riesgo] El pooler de Neon rompe migraciones o `refresh_database()` → Mitigación: cadena directa (sin `-pooler`) en `.env` y `.env.testing`.
