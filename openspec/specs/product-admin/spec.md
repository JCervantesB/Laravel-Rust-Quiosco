# product-admin Specification

## Purpose

Permite al administrador mantener el catálogo del quiosco con listado paginado, búsqueda, alta, edición e imágenes, conservando los textos y validaciones literales del original y protegiendo los productos con historial de pedidos.

## Requirements

### Requirement: Listado paginado (`REQ-PROD-01`, `REQ-PROD-02`, `REQ-PROD-03`)

`/admin/products` SHALL ser accesible solo para `ADMIN`, mostrar «Administrar Productos», `pageSize = 10`, «Crear Producto», `ProductSearchForm`, `ProductsTable` (Producto, Precio, Categoría, Disponible, Editar) y `ProductsPagination` (« / », página actual en `font-black`). Si `page < 1` o `page > totalPages` SHALL redirigir a `/admin/products`.

#### Scenario: Página fuera de rango
- **WHEN** un `ADMIN` abre `/admin/products?page=99` con 59 productos
- **THEN** es redirigido a `/admin/products` y ve la página 1 con 10 filas

### Requirement: Alta, edición y formulario (`REQ-PROD-04`, `REQ-PROD-05`, `REQ-PROD-06`, `REQ-PROD-07`, `REQ-PROD-08`)

`/admin/products/new` SHALL mostrar «Nuevo Producto» y «Registrar Producto»; `/admin/products/{id}/edit` SHALL mostrar «Editar Producto: {name}» y «Guardar Cambios», o «Producto No Encontrado» con «Ir a Productos» si el id no existe. El formulario SHALL incluir `name`, `price`, `categoryId` (con ` -- Seleccione -- `), `image` e `ImageUpload`; al guardar con éxito SHALL mostrar el toast literal y volver a `/admin/products`.

#### Scenario: Editar producto inexistente
- **WHEN** un `ADMIN` abre `/admin/products/9999/edit`
- **THEN** ve «Producto No Encontrado» y el enlace «Ir a Productos»

### Requirement: Imagen (`REQ-PROD-09`)

`ImageUpload` SHALL ofrecer un área clicable «Agregar Imagen», mostrar «Imagen Actual:» con `getImagePath(image)` cuando existe una imagen previa y guardar la imagen elegida en el campo oculto `image`, de modo que editar sin elegir una nueva conserve la anterior. El proveedor SHALL ser configurable por entorno para no depender de credenciales externas.

#### Scenario: Editar sin cambiar imagen
- **WHEN** se edita un producto sin elegir nueva imagen
- **THEN** se conserva el valor anterior de `image`

### Requirement: Validación literal (`REQ-PROD-10`, `REQ-PROD-11`)

`ProductSchema` SHALL rechazar los campos con los mensajes literales `El Nombre del Producto no puede ir vacio`, `Precio no válido`, `La Categoría es Obligatoria` (también en la rama numérica de `price`, errata conservada) y `La Imagen es obligatoria`, mostrando un toast por cada `issue.message` y deteniendo la operación. Solo `ADMIN` SHALL poder crear o actualizar productos.

#### Scenario: Nombre y categoría vacíos
- **WHEN** se envía el formulario sin nombre ni categoría
- **THEN** aparecen dos toasts literales, uno por cada error, y no se crea el producto

### Requirement: Búsqueda (`REQ-PROD-12`, `REQ-PROD-13`)

`/admin/products/search?search={q}` SHALL buscar por nombre con `contains` insensible a mayúsculas, sin paginación, mostrar «Resultados de búsqueda: {q}» y «No hay resultados» cuando no haya coincidencias. `ProductSearchForm` SHALL rechazar una búsqueda vacía con `La búsqueda no puede ir vacia`.

#### Scenario: Búsqueda insensible a mayúsculas
- **WHEN** se busca «CAFÉ»
- **THEN** aparecen los productos cuyo nombre contiene «café» sin distinguir mayúsculas

### Requirement: Eliminación con FK (`REQ-PROD-14`)

`deleteProduct` SHALL estar restringido a `ADMIN` y SHALL bloquearse si existen `OrderProducts` que referencian el producto, sugiriendo `available = false` en su lugar.

#### Scenario: Producto con ventas históricas
- **WHEN** se intenta eliminar un producto presente en una orden
- **THEN** la eliminación se rechaza y se sugiere desactivarlo
