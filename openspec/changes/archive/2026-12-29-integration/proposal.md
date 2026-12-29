# Proposal

## Why

Cada capacidad se verificó por separado, pero el cierre del Quiosco 1.0 exige demostrar que el recorrido completo —cliente público, cocina y entrega— sigue funcionando junto, y dejar escritos los pendientes para que no se confundan con entregas.

## What Changes

- Añadir `@playwright/test` como dependencia de desarrollo y `playwright.config.ts` (`baseURL: 'http://127.0.0.1:8000'`, `webServer: laravel dev`) para ejecutar recorridos completos con `npx playwright test`.
- Añadir pruebas E2E del ciclo `PÚBLICO → COCINA → PÚBLICO → COCINA` con quiosco, ticket, «Ordenes Listas» y entrega.
- Escribir `PENDIENTES.md` con la tabla de trabajo fuera de alcance y su motivo.

## Capabilities

### New Capabilities

- `integration`: suite de regresión E2E del Quiosco 1.0 y registro de pendientes.

### Modified Capabilities

Ninguna.

## Impact

- `package.json`, `package-lock.json`, `playwright.config.ts`, `tests/e2e/quiosco.spec.ts` y `PENDIENTES.md`.
