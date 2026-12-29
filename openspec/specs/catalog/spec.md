# catalog Specification

## Purpose

Muestra al cliente público los 59 productos exactos del quiosco organizados por categoría, con fotos, precios en dólares y un panel derecho donde se irá construyendo «Mi Pedido».

## Requirements

### Requirement: Layout de tres columnas (`REQ-CATALOG-01`)

El quiosco SHALL mostrar `OrderSidebar` a la izquierda (`md:w-72 md:h-screen bg-white`), el contenido de la categoría en el centro (`md:flex-1 md:h-screen md:overflow-y-scroll p-5`) y `OrderSummary` a la derecha (`lg:h-screen lg:overflow-y-scroll md:w-64 lg:w-96 p-5`), con los toasts al final. `/` SHALL redirigir a `/order/cafe`.

#### Scenario: Portada del quiosco
- **WHEN** una persona abre `/`
- **THEN** es redirigida a `/order/cafe` y ve las tres columnas del quiosco

### Requirement: Página de categoría (`REQ-CATALOG-02`)

`/order/{slug}` SHALL listar los productos de la categoría activa en orden de `id` ascendente, sin paginación, con el encabezado «Elige y personaliza tu pedido a continuación» (`text-2xl my-10`) y el grid `grid grid-cols-1 xl:grid-cols-2 2xl:grid-cols-4 gap-4 items-start`. Si no hay productos SHALL mostrar «No hay productos en esta categoría».

#### Scenario: Categoría con productos
- **WHEN** se abre `/order/cafe`
- **THEN** se muestran las 14 tarjetas de café en orden de `id` ascendente

### Requirement: Tarjeta de producto (`REQ-CATALOG-03`)

Cada `ProductCard` SHALL tener contenedor `overflow-hidden rounded-2xl bg-white shadow-md transition-shadow hover:shadow-lg` (bordes redondeados y sombra, sin borde negro), imagen `400x500` resuelta con `getImagePath(product.image)` y `alt="Imagen platillo {product.name}"`, `<h3 class="text-2xl font-bold">` con el nombre, `<p class="mt-5 font-black text-4xl text-amber-500">` con `formatCurrency(product.price)` y el botón «Agregar» con `rounded-xl bg-indigo-600 hover:bg-indigo-800 text-white w-full mt-5 p-3 uppercase font-bold cursor-pointer`.

#### Scenario: Precio formateado
- **WHEN** se muestra un producto con precio `59.9`
- **THEN** su tarjeta muestra `$59.90` y el botón «Agregar»

### Requirement: Dataset exacto y seed idempotente (`REQ-CATALOG-04`, `REQ-CATALOG-05`)

El seed SHALL insertar exactamente los 59 productos del Apéndice A —preservando textualmente nombres duplicados (ids 3 y 4) y espacios finales— después de las categorías, y SHALL ser idempotente al repetirlo.

#### Scenario: Sembrado repetido
- **WHEN** se ejecuta `laravel db:seed` dos veces seguidas
- **THEN** siguen existiendo exactamente 6 categorías y 59 productos, sin duplicados ni nombres «corregidos»
