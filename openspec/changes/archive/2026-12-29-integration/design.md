# Design

## Context

Los módulos 1–13 dejaron 40 pruebas Rust y verificación frontend `vp check`; el curso pide además `npx playwright test` para los recorridos completos y una tabla escrita de pendientes. Ver `proposal.md` y `specs/integration/spec.md`.

## Goals / Non-Goals

**Goals:** cubrir con Playwright el flujo `PÚBLICO → COCINA → PÚBLICO → COCINA` y documentar los pendientes.

**Non-Goals:** cambiar funcionalidad del quiosco ni actualizar versiones beta de Laravel Rust.

## Decisions

- **`@playwright/test@1.65.0`** coincide con el Chromium `1254` ya instalado en la máquina, por lo que no hace falta descargar navegadores.
- **`playwright.config.ts`:** `baseURL: 'http://127.0.0.1:8000'`, `webServer: { command: 'laravel dev', url: 'http://127.0.0.1:8000/up', reuseExistingServer: true, timeout: 120000 }` y `testDir: './tests/e2e'`, usando únicamente Chromium.
- **Un único escenario E2E con varios pasos:** evita depender de estado previo compartido entre tests y recorre el flujo completo con aislamiento de contexto; las aserciones comprueban textos literales (`Total a pagar:`, `Pago con Tarjeta`, `Pagar ahora`, `Ticket #`, `Marcar Orden Completada`, `Ordenes Listas`, `Marcar Orden Entregada`).

## Risks / Trade-offs

- [Riesgo] El tablero `/orders` puede contener órdenes listas de sesiones anteriores → Mitigación: la aserción busca el ticket concreto del pedido creado y verifica su desaparición tras entregarlo, no el número total de tarjetas.
