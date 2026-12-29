# data-model Specification

## Purpose

Define el modelo de datos del quiosco público de comida rápida: entidades, relaciones, integridad referencial, tipos compartidos y el ticket de recogida, de modo que ninguna orden nazca sin pago confirmado ni semezcle con cuentas de cliente.

## Requirements

### Requirement: Entidades del personal y sesiones (`REQ-DATA-01`, `REQ-DATA-02`, `REQ-DATA-08`)

El sistema SHALL almacenar `User` (`id`, `name`, `email` UNIQUE, `passwordHash`, `role` `ADMIN | COCINA`, `active`, `createdAt`) y `Session` (`id`/`token` opaco UNIQUE, `userId` FK con `ON DELETE CASCADE`, `expiresAt`, `createdAt`), y exponer los tipos compartidos `OrderItem`, `OrderWithProducts`, `ProductsWithCategory`, `PaymentMethod`, `PaymentStatus` y `Ticket`. `User.passwordHash` nunca SHALL aparecer en respuestas ni props.

#### Scenario: Correo de personal único
- **WHEN** se intenta crear dos usuarios con el mismo `email`
- **THEN** la base de datos rechaza la segunda inserción por la restricción UNIQUE

#### Scenario: Sesiones ligadas a un usuario
- **WHEN** se elimina un `User`
- **THEN** sus `Session` se eliminan por `ON DELETE CASCADE`

### Requirement: Catálogo de categorías y productos (`REQ-DATA-03`, `REQ-DATA-04`)

El sistema SHALL almacenar `Category` (`name`, `slug` UNIQUE `[a-z0-9-]+`, `icon` con default lógico `/icon_{slug}.svg`, `active`, `sortOrder`) y `Product` (`name`, `price > 0`, `image`, `categoryId` FK `ON DELETE RESTRICT`, `available` default `true`, `unavailableReason`, `stock` nullable).

#### Scenario: Slug de categoría único
- **WHEN** se intentan insertar dos categorías con el mismo `slug`
- **THEN** la base de datos rechaza la segunda inserción

#### Scenario: Categoría con productos no se borra
- **WHEN** se intenta eliminar una `Category` que aún tiene `Product` asociados
- **THEN** la FK `ON DELETE RESTRICT` bloquea la eliminación

### Requirement: Pago como condición de existencia de la orden (`REQ-DATA-05`, `REQ-DATA-06`, `REQ-DATA-07`, `REQ-DATA-09`)

El sistema SHALL almacenar `Payment` (`reference` opaca UNIQUE, `amount > 0`, `method` `TARJETA | EFECTIVO`, `status` `PENDING | PAID | FAILED`, `createdAt`, `paidAt`, `expiresAt`, sin `userId`) y `Order` (`name`, `total`, `date`, `status` default `false`, `orderReadyAt`, `deliveredAt`, `ticketNumber`, `serviceDay`, `paymentId` NOT NULL + UNIQUE + FK `RESTRICT` hacia `Payment.id`, sin relación con `User`), con `OrderProducts` (`orderId` FK RESTRICT, `productId` FK RESTRICT, `quantity >= 1`).

#### Scenario: Orden sin pago confirmado
- **WHEN** se intenta insertar una `Order` sin `paymentId` o con un `Payment` no `PAID`
- **THEN** la base de datos rechaza la inserción

#### Scenario: Un pago no sirve para dos órdenes
- **WHEN** se intenta crear una segunda `Order` con el mismo `paymentId`
- **THEN** la restricción UNIQUE de `Order.paymentId` rechaza la inserción

#### Scenario: Transición atómica pendiente
- **WHEN** se confirma un pago y se crea la `Order` con sus `OrderProducts` y descuento de `stock`
- **THEN** todas las escrituras ocurren en una única transacción y cualquier fallo las revierte

### Requirement: Ticket de entrega (`REQ-DATA-07`)

Toda `Order` SHALL recibir un `ticketNumber` de formato fijo `DDMM-001` (8 caracteres) derivado de `serviceDay` y un consecutivo diario de tres cifras, con `UNIQUE (serviceDay, ticketNumber)` y reintento ante colisión, mostrado como `Ticket #DDMM-` seguido de los últimos tres dígitos en tamaño mayor, negrita y ámbar; nunca se SHALL usar un UID.

#### Scenario: Consecutivo diario y colisión
- **WHEN** dos pedidos del mismo `serviceDay` calculan el mismo consecutivo
- **THEN** la restricción compuesta rechaza la segunda inserción y la transacción se reintenta con el siguiente consecutivo

#### Scenario: Reinicio diario
- **WHEN** se crea el primer pedido de un `serviceDay` distinto
- **THEN** el consecutivo vuelve a empezar en `DDMM-001`

### Requirement: Sembrado y orden de inserción (`REQ-DATA-07`)

Los sembradores SHALL ser idempotentes mediante `upsert` o `first_or_create`, ejecutarse con `laravel db:seed` y respetar el orden `User` → `Category` → `Product`, sin guardar contraseñas reales en el repositorio.

#### Scenario: Sembrado repetido
- **WHEN** se ejecuta `laravel db:seed` dos veces seguidas
- **THEN** no se duplican usuarios, categorías ni productos y no falla por índices únicos
