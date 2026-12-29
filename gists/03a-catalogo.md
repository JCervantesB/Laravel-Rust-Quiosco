# Gist 03A — Catálogo de productos

> Material del instructor para el módulo 6 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `catalog`: layout de tres columnas, tarjetas de producto y consistencia del seed. Los 59 productos y sus imágenes se entregan en el gist `A-dataset.md`.

---

## Capacidad `catalog` — Listado de productos para el cliente `[ORIGINAL]`

### 5.1 REQ-CATALOG-01 — Layout `/order` (3 columnas) `[ORIGINAL]`
Estructura `md:flex`:
1. Izquierda: `OrderSidebar` (`md:w-72 md:h-screen bg-white`).
2. Centro: `<main>` (`md:flex-1 md:h-screen md:overflow-y-scroll p-5`) con el contenido de `/order/[category]`.
3. Derecha: `OrderSummary` (`lg:h-screen lg:overflow-y-scroll md:w-64 lg:w-96 p-5`).
4. `ToastNotification` al final.

### 5.2 REQ-CATALOG-02 — Página `/order/[category]` `[ORIGINAL]`
- Consulta productos cuya categoría tiene `slug = parámetro` (sin paginación, orden por `id` ascendente).
- `Heading`: **"Elige y personaliza tu pedido a continuación"** (`text-2xl my-10`).
- Grid: `grid grid-cols-1 xl:grid-cols-2 2xl:grid-cols-4 gap-4 items-start`.
- Si la categoría está vacía → mensaje "No hay productos en esta categoría" `[DECISIÓN]`.
- *Escenario:* dado `slug = cafe`, se muestran las 14 tarjetas de café del Apéndice A.

### 5.3 REQ-CATALOG-03 — `ProductCard` `[ORIGINAL]`
Contenedor `overflow-hidden rounded-2xl bg-white shadow-md transition-shadow hover:shadow-lg` (bordes redondeados y sombra en lugar de borde negro):
- Imagen `400x500`: `getImagePath(product.image)`, `alt="Imagen platillo {product.name}"`.
- Cuerpo `p-5`:
  - `<h3 class="text-2xl font-bold">`: `product.name`.
  - `<p class="mt-5 font-black text-4xl text-amber-500">`: `formatCurrency(product.price)`.
  - `AddProductButton`: `rounded-xl bg-indigo-600 hover:bg-indigo-800 text-white w-full mt-5 p-3 uppercase font-bold cursor-pointer`, texto **"Agregar"**, `onClick → addToOrder(product)`.

### 5.4 REQ-CATALOG-04 — Catálogo sembrado `[ORIGINAL]`
Exactamente 6 categorías y **59 productos** con nombres, precios, imágenes y `categoryId` según el **Apéndice A**. Se preservan textualmente nombres duplicados (IDs 3 y 4) y espacios finales.

### 5.5 REQ-CATALOG-05 — Consistencia de datos `[DECISIÓN]`
- El seed es idempotente y respeta el orden: categorías primero, productos después (por FK).
- *Escenario:* ejecutar el seed dos veces no duplica categorías ni productos.

---
