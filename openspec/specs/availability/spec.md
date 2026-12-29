# availability Specification

## Purpose

Permite al administrador apagar temporalmente un producto sin retirarlo del catálogo, para que el cliente vea que no está disponible y no pueda añadirlo, manteniendo idéntica la carta mientras todos los productos siguen disponibles.

## Requirements

### Requirement: Atributo de disponibilidad (`REQ-AVAIL-01`)

Cada producto SHALL tener `available = true` por defecto, `unavailableReason` opcional y `stock` opcional (`null` = sin control de stock). Los 59 productos del seed SHALL nacer `available = true`.

#### Scenario: Productos sembrados disponibles
- **WHEN** se ejecuta el seed en un entorno limpio
- **THEN** los 59 productos tienen `available = true` y el catálogo se ve idéntico al original

### Requirement: Bloqueo visual en el quiosco (`REQ-AVAIL-02`)

Si un producto tiene `available = false` o su categoría está inactiva, la tarjeta SHALL seguir visible con el badge «No disponible» y el botón «Agregar» SHALL estar deshabilitado. La cláusula sobre `addToOrder` se especifica en el Módulo 9 y no se implementa en esta fase.

#### Scenario: Producto no disponible en la tarjeta
- **WHEN** un producto se marca `available = false` y se abre su categoría
- **THEN** la tarjeta sigue visible con «No disponible» y «Agregar» deshabilitado

### Requirement: Control desde administración y efecto inmediato (`REQ-AVAIL-04`, `REQ-AVAIL-05`)

`/admin/products` SHALL ofrecer un toggle «Disponible» por fila que cambia `available` sin rellenar el resto del formulario, y `ProductForm` SHALL incluir el checkbox «Disponible» (default `true`) y el campo opcional «Motivo de no disponibilidad». Solo `ADMIN` SHALL poder cambiar la disponibilidad, y el cambio SHALL surtir efecto en la siguiente petición sin reiniciar ni limpiar caché global.

#### Scenario: Alternar disponibilidad
- **WHEN** un `ADMIN` desactiva un producto desde la tabla y recarga la categoría en el quiosco
- **THEN** el badge «No disponible» y «Agregar» deshabilitado aparecen de inmediato

#### Scenario: Rol insuficiente
- **WHEN** un usuario `COCINA` intenta alternar la disponibilidad
- **THEN** recibe `403 / No autorizado`
