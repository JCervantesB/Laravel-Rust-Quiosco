# platform-conventions Specification

## Purpose

Establece las convenciones transversales del quiosco para precios, imágenes, seguridad, rutas públicas y redacción de requisitos, garantizando paridad con el original y un entorno seguro sin depender de una pasarela real.

## Requirements

### Requirement: Formato de moneda (`REQ-TR-01`)

El sistema SHALL mostrar todos los precios e importes en dólares estadounidenses con dos decimales mediante `Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' })`, de modo que `59.9` se muestre `$59.90`.

#### Scenario: Precio con un decimal
- **WHEN** se muestra un producto con precio `59.9`
- **THEN** aparece `$59.90` en el catálogo y en el resumen del pedido

### Requirement: Resolución de imágenes (`REQ-TR-03`)

El sistema SHALL resolver `getImagePath(path)` devolviendo `/products/{path}.jpg` cuando `path` no empiece por `https://res.cloudinary.com`, y dejando intacta cualquier URL de Cloudinary. Los 66 assets (`logo.svg`, 6 iconos y 59 fotos) SHALL estar servibles desde `public/`.

#### Scenario: Nombre de imagen local
- **WHEN** se llama `getImagePath("cafe_01")`
- **THEN** devuelve `/products/cafe_01.jpg`

#### Scenario: URL remota de Cloudinary
- **WHEN** se llama `getImagePath` con una URL de `https://res.cloudinary.com`
- **THEN** devuelve esa misma URL sin modificaciones

### Requirement: Seguridad global y pagos simulados (`REQ-TR-04`)

El sistema SHALL guardar contraseñas hasheadas, cookies `HttpOnly`, `SameSite=Lax` y `Secure` en producción, protección CSRF, rate limiting y límite de cuerpo en mutaciones públicas (`/order/{category}`, `/payment`, `/orders`, `/orders/api`), todos los secretos por variables de entorno y `.env` ignorado, y pagos simulados con `PAYMENT_MODE=sandbox` sin pedir ni guardar datos de tarjeta ni credenciales de pasarela.

#### Scenario: Mutación pública sin sesión
- **WHEN** una persona sin cuenta envía una mutación de pedido o pago
- **THEN** el servidor aplica validación de entrada, límite de cuerpo y rate limiting sin exigir sesión ni exponer datos de otros clientes

#### Scenario: Secretos fuera del repositorio
- **WHEN** se revisa el historial de Git
- **THEN** `.env` no está versionado y `.env.example` solo contiene plantillas sin credenciales

### Requirement: Independencia de framework (`REQ-TR-05`)

Los requisitos SHALL describir comportamiento, contratos y datos sin depender de Next.js ni de Prisma; las mutaciones del original se modelan como la primitiva equivalente del framework elegido conservando campos, validaciones y efectos.

#### Scenario: Cambio de motor de persistencia
- **WHEN** se implementa el mismo contrato sobre otro motor relacional con soporte transaccional
- **THEN** los escenarios de requisitos siguen siendo válidos sin reescribirlos

### Requirement: Toasts por error (`REQ-TR-02`)

La interfaz SHALL mostrar un toast por cada `issue.message` devuelto por validación, sin agruparlos ni reescribir los textos literales del original.

#### Scenario: Dos errores de validación
- **WHEN** una validación devuelve dos mensajes de error
- **THEN** aparecen dos toasts, uno con cada mensaje literal
