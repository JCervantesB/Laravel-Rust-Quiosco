# Proposal

## Why

El proyecto creado por la CLI solo trae las tablas de `users`, `sessions`, caché y colas; el encargo del quiosco necesita un modelo de datos propio con integridad garantizada en la base de datos y convenciones globales antes de construir cualquier funcionalidad.

## What Changes

- Definir las siete entidades `User`, `Session`, `Category`, `Product`, `Order`, `OrderProducts` y `Payment`, junto con sus relaciones, unicidades, claves foráneas y tipos compartidos (`REQ-DATA-01..09`), sin `Order.userId` ni `Payment.userId`.
- Fijar el ticket `DDMM-001` con `serviceDay`, `UNIQUE (serviceDay, ticketNumber)` y reintento ante colisión, y la jerarquía visual de los últimos tres dígitos.
- Fijar formato de moneda y resolución de imágenes (`REQ-TR-01`, `REQ-TR-03`), seguridad global y rate limiting en rutas públicas (`REQ-TR-04`), e independencia de los requisitos respecto al framework (`REQ-TR-05`).
- Dejar los 66 assets (`logo.svg`, 6 iconos y 59 fotos) servibles y los secretos fuera del repositorio.

## Capabilities

### New Capabilities

- `data-model`: entidades, relaciones, restricciones de integridad, tipos compartidos y generación del ticket del quiosco.
- `platform-conventions`: formato de precios e imágenes, seguridad global y convenciones de requisitos independientes del framework.

### Modified Capabilities

Ninguna.

## Impact

- Migraciones en `database/migrations/`, sembradores en `database/seeders/`, modelos en `src/models/`, utilidades de formato e imágenes, configuración de secretos y `public/` (66 assets).
