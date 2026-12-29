# Design

## Context

La tabla `products` y el modelo `Category` existen desde el Módulo 3; las seis categorías se siembran desde el Módulo 5 y `OrderSidebar` ya está construido. `/order/{slug}` muestra hoy solo el título de la categoría. Ver `proposal.md` y `specs/catalog/spec.md`.

## Goals / Non-Goals

**Goals:**
- Dataset literal de 59 productos generado desde `A-dataset.md` sin limpiar espacios ni duplicados.
- Tarjetas y layout de tres columnas con las clases exactas de `T-transversal.md`.
- Que `/` lleve directamente al quiosco desde este módulo.

**Non-Goals:**
- Estado interactivo del carrito (`addToOrder`, cantidades, total): Módulo 9; el botón «Agregar» todavía no añade nada.
- Disponibilidad ni administración de productos: Módulos 7 y 8.

## Decisions

- **Seeder `products` con `Product::first_or_create` por `image`:** los 59 nombres de imagen son únicos en el dataset; buscar por `image` da idempotencia sin añadir una restricción nuevas a la tabla y respeta el orden `categories → products`.
- **Dataset como constante estática en Rust:** se genera desde `A-dataset.md` conservando cada cadena literal, incluidos los espacios finales, para evitar errores de transcripción.
- **`OrderSummary` con estado vacío en este módulo:** muestra «Mi Pedido» y «El pedido esta vacio» para completar la tercera columna; las acciones del carrito se añaden en el Módulo 9.
- **Redirección `/` → `/order/cafe`:** se aplica en este módulo porque es cuando el primer catálogo real pasa a existir; así el alumno deja de ver la portada del starter en cuanto abre la aplicación.

## Risks / Trade-offs

- [Riesgo] Un editor o formateador recorte los espacios finales de los nombres → Mitigación: comprobar en la BD los nombres con espacio final (ids 17–23) y no «limpiar» el dataset.
