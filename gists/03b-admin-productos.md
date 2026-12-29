# Gist 03B — Administración de productos

> Material del instructor para el módulo 7 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Capacidad `product-admin`: listado paginado, búsqueda, alta, edición, imagen y validaciones literales.

---

## Capacidad `product-admin` — Administración de productos `[ORIGINAL + EXTENSIÓN]`

### 11.1 REQ-PROD-01 — `/admin/products` (listado paginado) `[ORIGINAL]`
- Consulta `productCount()` y `getProducts(page, pageSize)` con `take: pageSize`, `skip: (page-1)*pageSize`, incluyendo `category`.
- `page = +searchParams.page || 1`; **`pageSize = 10`**.
- Si `page < 0` o `page > totalPages` → redirigir a `/admin/products`; `totalPages = Math.ceil(totalProducts / pageSize)`.
- Heading: **`Administrar Productos`**.
- Controles (`flex flex-col lg:flex-row lg:justify-between gap-5`): enlace **`Crear Producto`** → `/admin/products/new` (`bg-amber-400 w-full lg:w-auto text-xl px-10 py-3 text-center font-bold cursor-pointer`) + `ProductSearchForm`.
- Acceso: solo `ADMIN`.

### 11.2 REQ-PROD-02 — `ProductsTable` `[ORIGINAL + EXTENSIÓN]`
Tabla `min-w-full divide-y divide-gray-300`, contenedor blanco `p-5`, `mt-20`:

| Columna | Contenido |
| --- | --- |
| Producto | `product.name` (`font-medium`) |
| Precio | `formatCurrency(product.price)` |
| Categoría | `product.category.name` |
| Disponible `[EXTENSIÓN]` | Indicador/toggle `available` |
| Acciones | Enlace `Editar` (`text-indigo-600 hover:text-indigo-800`) → `/admin/products/{id}/edit` con `<span class="sr-only">, {product.name}</span>` |

### 11.3 REQ-PROD-03 — `ProductsPagination` `[ORIGINAL]`
- `flex justify-center py-10`.
- `«` solo si `page > 1` → `?page={page-1}`; enlaces `1..totalPages` → `?page={n}`, página actual `font-black`; `»` solo si `page < totalPages` → `?page={page+1}`.
- Estilo `bg-white px-4 py-2 text-sm text-gray-900 ring-1 ring-inset ring-gray-300`.

### 11.4 REQ-PROD-04 — `/admin/products/new` `[ORIGINAL]`
- Heading **`Nuevo Producto`** → `<AddProductForm><ProductForm /></AddProductForm>`.

### 11.5 REQ-PROD-05 — `/admin/products/[id]/edit` `[ORIGINAL]`
- Busca producto por `id`; si no existe → `notFound()`.
- Heading **`Editar Producto: {product.name}`**; `GoBackButton` (`Volver`, `router.back()`, `bg-amber-400 w-full lg:w-auto text-xl px-10 py-3 text-center font-bold cursor-pointer`); `<EditProductForm><ProductForm product={product} /></EditProductForm>`.

### 11.6 REQ-PROD-06 — `not-found.tsx` de edición `[ORIGINAL]`
- Contenedor `text-center`, Heading **`Producto No Encontrado`**, enlace **`Ir a Productos`** → `/admin/products` (`bg-amber-400 text-black px-10 py-3 text-xl text-center font-bold cursor-pointer w-full lg:w-auto`).

### 11.7 REQ-PROD-07 — `ProductForm` `[ORIGINAL + EXTENSIÓN]`
Tarjeta `bg-white mt-10 px-5 py-10 rounded-md shadow-md max-w-3xl mx-auto`, `space-y-5`, carga todas las categorías:

| Campo | Tipo | Detalle |
| --- | --- | --- |
| `name` | `text`, label `Nombre:` | `defaultValue={product?.name}`, placeholder `Nombre Producto`, `p-3 bg-slate-100` |
| `price` | numérico/texto, label `Precio:` | `defaultValue={product?.price}`, placeholder `Precio Producto` |
| `categoryId` | `select`, label `Categoría:` | opción `""` = ` -- Seleccione -- ` + `<option value={category.id}>{category.name}</option>`; `defaultValue={product?.categoryId}` |
| `image` | `ImageUpload`, label `Imagen Producto` | REQ-PROD-09 |
| `available` `[EXTENSIÓN]` | `checkbox`, label `Disponible` | default `true`; motivos opcionales |

### 11.8 REQ-PROD-08 — `AddProductForm` y `EditProductForm` `[ORIGINAL]`
- Lee `FormData { name, price, categoryId, image }` → valida con `ProductSchema` → toast por cada error → detener.
- Alta: `createProduct(result.data)` → toast **`'Producto Creado correctamente'`** → navegar a `/admin/products`; submit **`Registrar Producto`**.
- Edición: `id = +params.id`, `updateProduct(result.data, id)` → toast **`'Producto Actualizado correctamente'`** → navegar a `/admin/products`; submit **`Guardar Cambios`**.
- Estilo del formulario y del submit: `bg-indigo-600 hover:bg-indigo-800 text-white w-full mt-5 p-3 uppercase font-bold cursor-pointer`.

### 11.9 REQ-PROD-09 — `ImageUpload` `[ORIGINAL]`
- Widget de Cloudinary, `uploadPreset = 'utgx56zx'`, `options: { maxFiles: 1 }`; **configurable por entorno para cualquier proveedor equivalente**. En el curso, para no depender de credenciales externas, se usa un proveedor local: selector de los 59 assets o URL de `https://res.cloudinary.com`, con el mismo campo oculto `image` y la misma vista previa.
- Área clicable `p-10 border-neutral-300 ... bg-slate-100` con `TbPhotoPlus size={50}` y texto **`Agregar Imagen`**.
- Al éxito (`result.event === 'success'`): cerrar widget, guardar `result.info.secure_url` en estado y mostrar preview `objectFit: 'contain'`.
- Si hay `image` previa y no se subió nueva: bloque **`Imagen Actual:`** con `getImagePath(image)` en `relative w-64 h-64`.
- Campo oculto `<input type="hidden" name="image" defaultValue={imageUrl ? imageUrl : image}>`.
- *Escenario:* dado un producto editado sin subir nueva imagen, al guardar se conserva su `image` anterior.

### 11.10 REQ-PROD-10 — `ProductSchema` (validación literal) `[ORIGINAL]`
```
name:       string.trim().min(1, 'El Nombre del Producto no puede ir vacio')
price:      (string.trim() → parseFloat → refine(> 0, 'Precio no válido'))
            .or(number.min(1, 'La Categoría es Obligatoria'))   // errata literal del fuente
categoryId: (string.trim() → parseInt → refine(> 0, 'La Categoría es Obligatoria'))
            .or(number.min(1, 'La Categoría es Obligatoria'))
image:      string.min(1, 'La Imagen es obligatoria')
```
> `[DECISIÓN]` Se conservan los mensajes literales, incluida la errata en la rama numérica de `price`, para garantizar paridad exacta.

### 11.11 REQ-PROD-11 — Servicios `createProduct` / `updateProduct` `[ORIGINAL]`
- `createProduct(data)`: valida con `ProductSchema`; si falla devuelve `{ errors }`; si ok inserta `Product` con `name, price, image, categoryId, available`.
- `updateProduct(data, id)`: valida, actualiza por `id`, revalida/refresca `/admin/products`.
- Solo `ADMIN`.

### 11.12 REQ-PROD-12 — `/admin/products/search` `[ORIGINAL]`
- Query `search`; `where: { name: { contains: search, mode: 'insensitive' } }`, con `category`, sin paginación.
- Heading **`Resultados de búsqueda: {search}`**; fila de controles solo con `ProductSearchForm` (`lg:justify-end`).
- Con resultados → `ProductsTable`; sin resultados → `<p class="text-center text-lg">No hay resultados</p>`.

### 11.13 REQ-PROD-13 — `ProductSearchForm` `[ORIGINAL]`
- `FormData { search }` → `SearchSchema` (`trim().min(1, 'La búsqueda no puede ir vacia')`) → toast por error → navegar a `/admin/products/search?search={codificado}`.
- Input placeholder `Buscar Producto` (`p-2 placeholder-gray-400 w-full`), submit `Buscar` (`bg-indigo-600 p-2 uppercase text-white cursor-pointer`).

### 11.14 REQ-PROD-14 — Eliminación y FK `[EXTENSIÓN]`
- `deleteProduct(id)` solo `ADMIN`, **bloqueado** si existen `OrderProducts` que referencian el producto (FK `RESTRICT`); en ese caso sugerir `available = false`.
- *Escenario:* dado un producto con ventas históricas, al intentar eliminarlo se rechaza y se ofrece desactivarlo.

---
