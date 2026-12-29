# Gist T — Requisitos transversales, textos, rutas y componentes

> Material del instructor para el módulo según se necesite del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Idioma, moneda y toasts; contratos literales de validación; inventario de rutas y piezas de interfaz.

---

## Requisitos transversales (parte 1)

**REQ-TR-01 — Idioma y moneda** `[ORIGINAL]`
- Toda la UI en español.
- Precios, subtotales y totales formateados con `Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' })` (p. ej. `$59.90`).
- *Escenario:* dado un precio `59.9`, al renderizarlo se muestra `$59.90`.

**REQ-TR-02 — Notificaciones toast** `[ORIGINAL]`
- Contenedor de toasts montado en los layouts de `/order`, `/admin` y `/orders` (y en toda vista con formularios/validaciones).
- Cada error de validación se muestra como **un toast por cada mensaje** (`issue.message`), nunca agrupado.
- *Escenario:* dado un formulario con dos campos inválidos, se renderizan dos toasts de error, uno por cada mensaje.

## Inventario de rutas, vistas y endpoints

| # | Ruta | Tipo | Parámetros | Descripción | Roles | Origen |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `GET /` | Redirect | — | Redirige a `/order/cafe` | Público | ORIGINAL |
| 2 | `GET /login` | Vista | `returnTo?` | Inicio de sesión | Público | EXTENSIÓN |
| 3 | `POST /logout` | Mutación | — | Cierra sesión del personal y limpia carrito | ADMIN, COCINA | EXTENSIÓN |
| 4 | `GET /order/[category]` | Vista | `category` (slug) | Catálogo + sidebar + carrito | Público | ORIGINAL + EXTENSIÓN |
| 5 | `GET /orders` | Vista | — | "Ordenes Listas" (polling 1 s, con `Ticket #`) | Público | ORIGINAL + EXTENSIÓN |
| 6 | `GET /orders/api` | API JSON | — | Top 5 órdenes listas no entregadas, desc, con `ticketNumber` | Público | ORIGINAL + EXTENSIÓN |
| 7 | `/admin` | Layout | — | Sidebar admin + contenedor + toasts | ADMIN, COCINA | ORIGINAL |
| 8 | `GET /admin/orders` | Vista | — | "Administrar Ordenes" pendientes (polling 1 s) | ADMIN, COCINA | ORIGINAL |
| 9 | `GET /admin/orders/api` | API JSON | — | Órdenes `status=false` con productos | ADMIN, COCINA | ORIGINAL |
| 10 | `GET /admin/orders/history` | Vista | — | Historial de listas/entregadas + acción entregar | ADMIN, COCINA | EXTENSIÓN |
| 11 | `POST completeOrder` | Mutación | `order_id` | `status=true`, `orderReadyAt=now` | ADMIN, COCINA | ORIGINAL |
| 12 | `POST deliverOrder` | Mutación | `order_id` | `deliveredAt=now` | ADMIN, COCINA | EXTENSIÓN |
| 13 | `GET /admin/products` | Vista | `page?` (default 1, 10/pág) | Listado paginado + crear + buscar | ADMIN | ORIGINAL |
| 14 | `GET /admin/products/new` | Vista | — | Alta de producto | ADMIN | ORIGINAL |
| 15 | `GET /admin/products/search` | Vista | `search` | Búsqueda `contains` insensible | ADMIN | ORIGINAL |
| 16 | `GET /admin/products/[id]/edit` | Vista | `id` | Edición; 404 si no existe | ADMIN | ORIGINAL |
| 17 | `GET /admin/products/[id]/edit/not-found` | UI 404 | — | "Producto No Encontrado" | ADMIN | ORIGINAL |
| 18 | `POST createProduct` | Mutación | `{name,price,categoryId,image}` | Crea producto | ADMIN | ORIGINAL |
| 19 | `POST updateProduct` | Mutación | `{name,price,categoryId,image}, id` | Actualiza producto | ADMIN | ORIGINAL |
| 20 | `PATCH toggleAvailability` | Mutación | `id, available` | Disponibilidad | ADMIN | EXTENSIÓN |
| 21 | `DELETE deleteProduct` | Mutación | `id` | Elimina solo sin `OrderProducts` | ADMIN | EXTENSIÓN |
| 22 | `GET /admin/categories` | Vista + API | `id?` | CRUD de categorías | ADMIN | EXTENSIÓN |
| 23 | `GET /admin/users` | Vista + API | `id?` | CRUD de usuarios/roles | ADMIN | EXTENSIÓN |
| 24 | `GET /payment` | Vista | — | Pantalla intermedia con total, método y «Pagar ahora» | Público | EXTENSIÓN |
| 25 | `POST startPayment` | Mutación | `{name, total, order, method}` | Crea `Payment` en `PENDING` con total recalculado | Público | EXTENSIÓN |
| 26 | `POST payNow` | Mutación | `reference` | Marca `PENDING → PAID` y, en la misma transacción, `createOrder` + `ticketNumber` (se implementa en el Módulo 11) | Público | EXTENSIÓN |
| 27 | `POST createOrder` | Mutación | `{name, total, order, paymentId}` | Crea `Order` + `OrderProducts` solo si `Payment` está `PAID` | Público | ORIGINAL + EXTENSIÓN |

> En el fuente, las mutaciones 11, 18, 19 y 27 son *Server Actions*; en el framework destino se implementan como la primitiva equivalente (endpoint REST/RPC/acción), conservando nombres de campo, validaciones, respuestas y efectos.
> **Reparto Módulo 10 ↔ 11:** el Módulo 10 implementa `startPayment` (fila 25) y el fallo configurado; `payNow` y `createOrder` (filas 26 y 27) se implementan juntos en el Módulo 11, dentro de la misma transacción.

---

## Inventario pieza por pieza de vistas y componentes `[ORIGINAL + EXTENSIÓN]`

| Vista / Componente | Ubicación | Responsabilidad exacta |
| --- | --- | --- |
| Layout raíz | `/` | Tipografía Inter, `bg-gray-100`, metadata "Quisco Next.js con App Router y Prisma" (o título equivalente), sesión global |
| `Logo` | UI | Imagen `/logo.svg` 160x160 (`w-40 h-40`), centrada, `mt-5`, `alt="Logotipo Fresh Coffee"` |
| `Heading` | UI | `<h1 class="text-2xl my-10">{children}</h1>` |
| `GoBackButton` | Client | `router.back()`, texto `Volver`, `bg-amber-400 w-full lg:w-auto text-xl px-10 py-3 text-center font-bold cursor-pointer` |
| `ToastNotification` | Client | `ToastContainer` + estilos; montado en layouts `/order`, `/admin`, `/orders` |
| `LoginView` `[EXT] | `/login` | Formulario email/password, error genérico, enlace "¿Olvidaste tu contraseña?" opcional, redirección por rol |
| `CategoryIcon` | Client | Icono `/icon_{slug}.svg` 64x64 + enlace `/order/{slug}`; activo `bg-amber-400` |
| `OrderSidebar` | Server | `Logo` + categorías activas + nombre/rol y "Cerrar sesión" `[EXT]` |
| `OrderSummary` | Client | "Mi Pedido", total, validación, `createOrder`, toast, `clearOrder()` |
| `ProductDetails` | Client | Fila del carrito: nombre, eliminar, precio, `-`/`+` (1..5), subtotal |
| `AddProductButton` | Client | "Agregar" → `addToOrder(product)`; deshabilitado si no disponible `[EXT]` |
| `ProductCard` | Server/UI | Imagen 400x500 + nombre + precio + `AddProductButton` + badge "No disponible" `[EXT]` |
| `CategoryPage` | `/order/[category]` | Heading + grid `1 / xl:2 / 2xl:4` de `ProductCard` |
| `LatestOrderItem` | UI | "Cliente: {name}" + lista `({quantity}) {product.name}` |
| `OrdersReadyPage` | `/orders` | "Ordenes Listas" + `Logo` + grid `grid-cols-2` de `LatestOrderItem` |
| `OrderCard` | UI | "Cliente", "Productos Ordenados", total, formulario "Marcar Orden Completada" |
| `AdminOrdersPage` | `/admin/orders` | "Administrar Ordenes" + grid `1 / lg:2 / 2xl:3` de `OrderCard` |
| `AdminSidebar` | Server | `Logo`, "NAVEGACIÓN", `AdminRoute` × 3 originales + Categorías/Usuarios + sesión `[EXT]` |
| `AdminRoute` | Client | Enlace activo por `pathname.startsWith(link.url)` → `bg-amber-400` |
| `ProductsPage` | `/admin/products` | Heading + "Crear Producto" + `ProductSearchForm` + `ProductTable` + `ProductsPagination` |
| `ProductTable` | Server/UI | Columnas Producto, Precio, Categoría, Disponible `[EXT]`, Acciones (Editar) |
| `ProductsPagination` | Server/UI | `«`, `1..N`, `»` |
| `ProductSearchForm` | Client | "Buscar Producto" + "Buscar" → `/admin/products/search?search=` |
| `SearchProductsPage` | `/admin/products/search` | "Resultados de búsqueda: {search}" + tabla o "No hay resultados" |
| `NewProductPage` | `/admin/products/new` | "Nuevo Producto" + `AddProductForm > ProductForm` |
| `EditProductPage` | `/admin/products/[id]/edit` | "Editar Producto: {name}" + `GoBackButton` + `EditProductForm > ProductForm` |
| `NotFoundProduct` | `[id]/edit/not-found` | "Producto No Encontrado" + "Ir a Productos" |
| `ProductForm` | Server | Nombre, Precio, Categoría (`select`), `ImageUpload`, Disponible `[EXT]` |
| `ImageUpload` | Client | Cloudinary preset `utgx56zx`, maxFiles 1, preview + "Imagen Actual", hidden `image` |
| `AddProductForm` / `EditProductForm` | Client | Validación Zod, toast, mutación, redirección |
| `CategoriesAdminPage` `[EXT]` | `/admin/categories` | Tabla + alta/edición/estado/eliminación de categorías |
| `UsersAdminPage` `[EXT]` | `/admin/users` | Tabla + alta/edición/estado/roles de usuarios |
| `OrdersHistoryPage` `[EXT]` | `/admin/orders/history` | Listas y entregadas + botón "Marcar Orden Entregada" |
| `ProductNavigation.tsx` | — | Archivo **vacío y sin uso** en el fuente: **no replicar** |

---

## Contratos de validación exactos `[ORIGINAL]`

| Esquema | Reglas y mensajes literales |
| --- | --- |
| `OrderSchema` | `name`: `string().min(1, 'Tu Nombre es Obligatorio')`; `total`: `number().min(1, 'Hay errores en la orden')`; `order`: array de `{id: number, name: string, price: number, quantity: number, subtotal: number}` |
| `OrderIdSchema` | `orderId`: `string → parseInt → refine(> 0, 'Hay errores')` |
| `SearchSchema` | `search`: `string().trim().min(1, 'La búsqueda no puede ir vacia')` |
| `ProductSchema` | `name`: `string().trim().min(1, 'El Nombre del Producto no puede ir vacio')`; `price`: `(string().trim() → parseFloat → refine(> 0, 'Precio no válido')).or(number().min(1, 'La Categoría es Obligatoria'))`; `categoryId`: `(string().trim() → parseInt → refine(> 0, 'La Categoría es Obligatoria')).or(number().min(1, 'La Categoría es Obligatoria'))`; `image`: `string().min(1, 'La Imagen es obligatoria')` |
| `CategorySchema` `[EXT]` | `name`: trim, min 1; `slug`: trim, lowercase, `[a-z0-9-]+`, único; `icon`: opcional |
| `LoginSchema` `[EXT]` | `email`: formato email válido; `password`: min 1 |
| `UserCreateSchema` `[EXT]` | `name`: trim min 1; `email`: válido y único; `password`: min 8; `role`: enumerado válido |
| `PaymentSchema` `[EXT]` | `method`: enumerado `TARJETA \| EFECTIVO`; `reference`: texto opaco único; `amount`: recalculado en servidor, `> 0` |

**Textos de la pantalla de pago `[EXTENSIÓN]`:** `Pagar ahora` · `Pago con Tarjeta` · `Efectivo en mostrador` · `Pago fallido, intenta de nuevo`.

**Textos y jerarquía visual del ticket `[EXTENSIÓN]`:**
- El valor guardado y enviado en la API es siempre `DDMM-001` (8 caracteres, p. ej. `1512-001`); **solo al mostrarse** se separa en prefijo `DDMM-` y los **últimos 3 dígitos**, que reciben el énfasis visual para que el cliente identifique su número de orden de un vistazo.
- Pantalla de ticket tras pagar: `Ticket #1512-` (`text-2xl font-bold text-slate-600`) + **`001`** (`text-6xl font-black text-amber-500`).
- Tablero `LatestOrderItem`: `Ticket #1512-` (`text-xl font-bold text-slate-600`) + **`001`** (`text-4xl font-black text-amber-500`).
- Tras 8 segundos en la pantalla de ticket (suponiendo que se imprimió), redirección automática a `/` con `router.visit('/', { replace: true })`.
- Textos adicionales: `Conserva este número para recoger tu pedido` · `Ticket #` en el tablero.

**Mensajes de UX literales del original (no modificar):**
`Elige y personaliza tu pedido a continuación` · `Agregar` · `Mi Pedido` · `El pedido esta vacio` · `Total a pagar:` · `Tu Nombre` · `Confirmar Pedido` · `Pedido Realizado Correctamente` · `Cargando...` · `Administrar Ordenes` · `No hay ordenes Pendientes` · `Marcar Orden Completada` · `Cliente:` · `Productos Ordenados:` · `Total a Pagar:` · `Ordenes Listas` · `No hay ordenes listas` · `Administrar Productos` · `Crear Producto` · `Nuevo Producto` · `Registrar Producto` · `Editar Producto: {name}` · `Guardar Cambios` · `Volver` · `Producto No Encontrado` · `Ir a Productos` · `Resultados de búsqueda: {search}` · `Buscar Producto` · `Buscar` · `No hay resultados` · `Nombre:` · `Precio:` · `Categoría:` · ` -- Seleccione -- ` · `Imagen Producto` · `Agregar Imagen` · `Imagen Actual:`

---
