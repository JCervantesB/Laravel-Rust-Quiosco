# AGENTS.md — Convenciones del proyecto Quiosco

Este archivo viaja con el material de inicio y se copia a la raíz del proyecto creado con `laravel new laravel-rust-quiosco`. Lo lee el agente de código en cada conversación.

## Stack y versiones

- **Laravel Rust 0.x** (backend en Rust sobre Axum + Tokio; **no** Laravel PHP).
- **Inertia + React + TypeScript + Tailwind + Vite Plus**, incluidos por la CLI.
- **Neon (PostgreSQL serverless)** como base de datos; conexión directa (sin `-pooler`) con `sslmode=require&channel_binding=require`; migraciones con `laravel migrate`.
- Versiones fijadas en `Cargo.lock` y `package-lock.json`. Al ser 0.x (beta), **no actualizar una dependencia sin un cambio OpenSpec explícito**.

## Reglas de trabajo

- Cada funcionalidad nace de un **cambio OpenSpec**: proponer → revisar alcance → aplicar → verificar → archivar → commit.
- Un commit por cambio, una etiqueta `modulo-XX` por módulo.
- Los requisitos llegan por fases mediante gists; **nunca** se entrega el PRD técnico completo al alumno ni se inventan requisitos fuera del gist activo.
- Los textos literales, erratas incluidas, se copian tal cual de `T-transversal.md`: no «mejorar» redacción ni tildes.
- Comparar siempre el resultado visual con la referencia y con los tokens de `00-convenciones-y-datos.md`.
- No silenciar errores con `eslint-disable` ni `any`: corregir la causa.

## Decisiones de dominio

- **Quiosco público:** el cliente no tiene cuenta ni sesión; arma «Mi Pedido», paga y recibe un ticket.
- **Solo dos roles autenticados:** `ADMIN` y `COCINA`. `/admin/*` está protegido; `/order/*`, `/payment`, `/orders` y `/orders/api` son públicos, con validación de entrada, límite de cuerpo y rate limiting (`REQ-TR-04`).
- **Pago simulado obligatorio:** `PAYMENT_MODE=sandbox`, dos métodos (`TARJETA`, `EFECTIVO`), botón «Pagar ahora», fallo configurable con `PAYMENT_SIMULATE=fail`. Nunca se piden ni guardan datos de tarjeta ni credenciales de pasarela.
- **Sin pago confirmado no existe `Order`:** `Order.paymentId` NOT NULL + UNIQUE + FK RESTRICT, y `Order` + `OrderProducts` se crean en la misma transacción que marca el pago `PAID`.
- **Ticket:** `ticketNumber` con formato fijo `DDMM-001` (8 caracteres), `UNIQUE (serviceDay, ticketNumber)` con reintento ante colisión. Al mostrarse, `Ticket #DDMM-` va en tamaño normal y los **últimos 3 dígitos** en tamaño mayor, negrita y ámbar.
- Ciclo de orden: `PENDING → READY → DELIVERED`, sin retroceso.

## Entorno y secretos

- `.env` **nunca** se versiona; `.env.example` documenta las variables sin valores reales.
- No copiar credenciales del proyecto fuente: crear nuevas y rotar las expuestas.
- `DATABASE_URL` de Neon en `.env` y una segunda base (`neondb_test`) en `.env.testing`; nunca versionar cadenas de conexión ni subirlas al historial. Sembradores `#[seeder]` en `database/seeders/`, ejecutados con `laravel db:seed` (o `laravel migrate:fresh --seed`), idempotentes con `upsert`/`first_or_create`, en el orden `User → Category → Product`.
- Node.js ≥ 22.18. Playwright se instala con `npm install -D @playwright/test` y `npx playwright install chromium`; `playwright.config.ts` usa `baseURL: 'http://127.0.0.1:8000'` y `webServer: laravel dev`. Las pruebas Rust activan `refresh_database()` en `src/testing.rs`.
- Comprobaciones habituales: `laravel migrate`, `laravel db:seed`, `laravel dev`, `/up` → 200, `npm run check`, `cargo test`, `npx playwright test`.
