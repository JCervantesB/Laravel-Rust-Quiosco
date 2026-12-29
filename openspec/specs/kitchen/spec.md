# kitchen Specification

## Purpose

Dar a `ADMIN` y `COCINA` una vista en vivo de las órdenes pendientes y permitir marcarlas como listas una sola vez, conservando un historial consultable y sin exponer datos a clientes sin sesión.

## Requirements

### Requirement: Layout `/admin` (`REQ-KITCHEN-01`)

El layout `/admin` SHALL usar `md:flex` con `<aside class="md:w-72 md:h-screen bg-white">` y `<main class="md:flex-1 md:h-screen md:overflow-y-scroll bg-gray-100 p-5">` más los toasts. `AdminRoute` SHALL aplicar `bg-amber-400` cuando `pathname.startsWith(link.url)`.

#### Scenario: Enlace activo
- **WHEN** se abre `/admin/orders`
- **THEN** el enlace `Ordenes` queda resaltado con `bg-amber-400`

### Requirement: Enlaces y roles del sidebar (`REQ-KITCHEN-01`, `REQ-AUTH-04`)

`AdminSidebar` SHALL mostrar `Logo`, `NAVEGACIÓN`, `/admin/orders` (`Ordenes`), `/admin/products` (`Productos`), `/order/cafe` (`Ver Quiosco`, `target="_blank"`), y solo para `ADMIN` `/admin/categories` (`Categorías`) y `/admin/users` (`Usuarios`), además del nombre/rol y `Cerrar sesión`.

#### Scenario: Sidebar para COCINA
- **WHEN** inicia sesión un usuario `COCINA` y abre `/admin/orders`
- **THEN** ve `Ordenes`, `Productos` y `Ver Quiosco`, pero no `Categorías` ni `Usuarios`

### Requirement: Vista pendiente con polling (`REQ-KITCHEN-02`)

`/admin/orders` SHALL usar `usePoll(1000)` sobre sus props, mostrar `<p>Cargando...</p>` durante la carga, el heading `Administrar Ordenes`, un grid `grid-cols-1 lg:grid-cols-2 2xl:grid-cols-3 gap-5 mt-5` de `OrderCard` y `<p class="text-center">No hay ordenes Pendientes</p>` cuando no haya pendientes. Acceso: `ADMIN`, `COCINA`.

#### Scenario: Llegada de una orden
- **WHEN** un cliente confirma un pedido mientras la cocina tiene abierto `/admin/orders`
- **THEN** la `OrderCard` aparece sola en ≤ 2 s sin recargar la página

### Requirement: API de pendientes (`REQ-KITCHEN-03`)

`GET /admin/orders/api` SHALL exigir sesión (`ADMIN`/`COCINA`), no enviar caché y devolver JSON de todas las órdenes con `status = false`, cada una con `orderProducts` y el `product` completo, incluyendo únicamente órdenes ligadas a un `Payment` en `PAID`.

#### Scenario: Sin sesión
- **WHEN** se pide `/admin/orders/api` sin autenticar
- **THEN** responde `401`

### Requirement: Tarjeta de comanda (`REQ-KITCHEN-04`)

`OrderCard` SHALL mostrar `Cliente: {order.name}` (`text-2xl font-medium text-gray-900`), `Productos Ordenados:` (`text-lg font-medium`), un `<dl>` con `({quantity}) {product.name}` (`border-t border-gray-200 pt-4`), `Total a Pagar: {formatCurrency(order.total)}` y un formulario con hidden `order_id` y el botón `Marcar Orden Completada`.

#### Scenario: Contenido de la tarjeta
- **WHEN** hay una orden pendiente con dos productos
- **THEN** la tarjeta muestra el nombre del cliente, las dos líneas con cantidades y el total formateado

### Requirement: Completación idempotente (`REQ-KITCHEN-05`)

`POST /admin/orders/complete` SHALL validar `order_id > 0` con el mensaje `'Hay errores'`, exigir `ADMIN`/`COCINA` y actualizar solo si `status = false`: `status = true`, `order_ready_at = now()`. Una orden ya lista SHALL conservar su `orderReadyAt` original y desaparecer de pendientes.

#### Scenario: Doble completación
- **WHEN** se envía dos veces `completeOrder` sobre la misma orden
- **THEN** `orderReadyAt` no cambia y sigue apareciendo una sola vez en el historial

### Requirement: Historial (`REQ-KITCHEN-06`)

`GET /admin/orders/history` (solo `ADMIN`/`COCINA`) SHALL listar las órdenes listas y entregadas con fecha, nombre y total, sin modificar `/admin/orders`.

#### Scenario: Tras completar
- **WHEN** se marca completada una orden y se abre `/admin/orders/history`
- **THEN** la orden figura en el historial con su fecha, nombre y total
