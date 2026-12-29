# Tasks

## 1. Atributo y control administrativo

- [x] 1.1 Añadir `PATCH /admin/products/{id}/toggle` (solo `ADMIN`) que actualiza `available` y `unavailable_reason` sin rellenar el formulario, y ampliar `ProductForm` con el checkbox «Disponible» y «Motivo de no disponibilidad»; verificar con `cargo test` el `403` para `COCINA` y el efecto inmediato en BD.

## 2. Badge en el quiosco

- [x] 2.1 Mostrar el badge «No disponible» en `ProductCard` con «Agregar» deshabilitado y verificar con `npm run check` y la vista verificable de la Lección 8.3 que los 59 productos siguen naciendo disponibles y que desactivar uno surte efecto al recargar.

## Workflow follow-up

- Revisar `git status`, `git diff --stat`, archivar el cambio, hacer commit y poner la etiqueta `modulo-08`.
