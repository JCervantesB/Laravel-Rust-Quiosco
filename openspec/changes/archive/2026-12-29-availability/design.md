# Design

## Context

Los 59 productos ya están sembrados con `available = true`, `ProductCard` deshabilita «Agregar» cuando `available = false`, y `ProductsTable` muestra la columna «Disponible» de solo lectura. Ver `proposal.md` y `specs/availability/spec.md`.

## Goals / Non-Goals

**Goals:**
- Toggle de disponibilidad desde la tabla sin pasar por el formulario completo.
- Checkbox «Disponible» y motivo opcional en alta y edición.
- Badge «No disponible» en la tarjeta del quiosco.

**Non-Goals:**
- `REQ-AVAIL-03` (validación transaccional al confirmar pedido): Módulo 11, junto con `createOrder`.
- Cláusula `addToOrder` de `REQ-AVAIL-02`: Módulo 9.

## Decisions

- **Endpoint `PATCH /admin/products/{id}/toggle`:** recibe `{ available, unavailable_reason? }`, protegido por `ensure_role(Role::Admin)`, y actualiza directamente la fila; al ser una consulta nueva sin caché, el efecto es inmediato en la siguiente petición (`REQ-AVAIL-05`).
- **`ProductCard` muestra el badge «No disponible» sobre la imagen** y mantiene «Agregar» deshabilitado (clase ya presente desde el Módulo 6), sin ocultar la tarjeta.
- **`ProductForm` envía `available` y `unavailable_reason`:** en alta `available` se toma del checkbox (marcado por defecto); en edición se rellena desde el producto actual.

## Risks / Trade-offs

- [Riesgo] El toggle desde la tabla no envía `unavailable_reason` → Mitigación: el campo reason se edita en `ProductForm`; el toggle solo cambia `available` y limpia el motivo al reactivar.
