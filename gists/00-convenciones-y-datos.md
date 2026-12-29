# Gist 00 — Convenciones, seguridad y modelo de datos

> Material del instructor para el módulo 3 del curso **Laravel Rust + Inertia y React**. Se comparte con el alumno solo cuando se abre esa fase. Conserva los IDs `REQ-*`, los escenarios y los textos literales del PRD técnico: el alumno los convierte en `openspec/changes/<incremento>/specs/<capacidad>/spec.md`.

> Fundación del proyecto: requisitos transversales de imagen, seguridad e independencia de framework, modelo de datos, assets y secretos.

---

## Requisitos transversales (parte 2)

**REQ-TR-03 — Resolución de imágenes** `[ORIGINAL]`
- `getImagePath(path)`: si `path` comienza por `https://res.cloudinary.com` → devolver la URL intacta; en caso contrario → `/products/{path}.jpg`.
- Se permite cargar imágenes remotas desde `https://res.cloudinary.com`.
- *Escenario:* dado `image = "cafe_01"` → `/products/cafe_01.jpg`; dado `image = "https://res.cloudinary.com/.../x.jpg"` → esa misma URL.

**REQ-TR-04 — Seguridad global** `[EXTENSIÓN]`
- Contraseñas hasheadas (bcrypt/argon2 o estándar equivalente del framework), nunca en texto plano ni expuestas en respuestas/props.
- Cookies de sesión `HttpOnly`, `SameSite=Lax`, `Secure` en producción; protección CSRF en mutaciones; rate limiting en login.
- Todos los secretos por variables de entorno y `.gitignore`; el `.env` del fuente contiene credenciales reales que **deben rotarse** y no copiarse.
- Los pagos son simulados (`PAYMENT_MODE=sandbox`): **nunca** se piden ni guardan números de tarjeta, CVV ni credenciales de pasarela; solo una `reference` opaca y el método elegido.
- El quiosco del cliente es público: las rutas `/order/{category}`, `/payment`, `/orders` y `/orders/api` no exigen sesión. Por eso la validación de entrada, el límite de tamaño del cuerpo y el **rate limiting** en mutaciones públicas son obligatorios, no opcionales; nunca se exponen datos de otros clientes.

**REQ-TR-05 — Independencia de framework y ORM** `[DECISIÓN]`
- Los requisitos describen comportamiento, contratos y datos, no APIs de Next.js ni sintaxis de Prisma.
- La capa de persistencia debe poder implementarse sobre cualquier motor (relacional recomendado: PostgreSQL/MySQL/SQLite; o documental con equivalencia transaccional).
- Las *Server Actions* del original se modelan como operaciones de mutación (endpoint RPC/REST/acción del framework elegido) con los mismos campos, validaciones y efectos.

---

## Modelo de datos — Modelo de datos (independiente de ORM y motor) `[ORIGINAL + EXTENSIÓN]`

> **No se usa Prisma.** A continuación se definen **entidades, atributos, tipos lógicos, relaciones y restricciones**. Cualquier motor relacional (PostgreSQL, MySQL, SQLite, SQL Server) o documental con soporte transaccional puede implementarlas. Los nombres de tabla/colección y columnas se dan en `PascalCase`/`camelCase` para mantener trazabilidad con el fuente; se permite adaptar a `snake_case` según convención del framework.

### REQ-DATA-01 — Entidad `User` `[EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `name` | Texto | Obligatorio |
| `email` | Texto | Obligatorio, **UNIQUE** |
| `passwordHash` | Texto | Obligatorio (hash, nunca plano) |
| `role` | Enumerado `ADMIN \| COCINA` | Obligatorio, default `COCINA` (menor privilegio) |
| `active` | Booleano | Obligatorio, default `true` |
| `createdAt` | FechaHora | Obligatorio, default ahora |

Relaciones: `1:N` con `Session`, `1:N` opcional con `Order`.

### REQ-DATA-02 — Entidad `Session` `[EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` / `token` | Texto | PK, opaco/aleatorio |
| `userId` | Entero | FK → `User.id`, `ON DELETE CASCADE` |
| `expiresAt` | FechaHora | Obligatorio |
| `createdAt` | FechaHora | Obligatorio, default ahora |

### REQ-DATA-03 — Entidad `Category` `[ORIGINAL + EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `name` | Texto | Obligatorio |
| `slug` | Texto | Obligatorio, **UNIQUE** (extendido), `[a-z0-9-]+` |
| `icon` | Texto nullable | Default lógico `/icon_{slug}.svg` |
| `active` | Booleano | Obligatorio, default `true` `[EXTENSIÓN]` |
| `sortOrder` | Entero | Default `0` `[EXTENSIÓN]` |

Relaciones: `1:N` con `Product` (FK en `Product`).

### REQ-DATA-04 — Entidad `Product` `[ORIGINAL + EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `name` | Texto | Obligatorio |
| `price` | Numérico decimal / doble precisión | Obligatorio, `> 0` |
| `image` | Texto | Obligatorio (nombre sin extensión o URL de Cloudinary) |
| `categoryId` | Entero | Obligatorio, FK → `Category.id`, `ON DELETE RESTRICT`, `ON UPDATE CASCADE` |
| `available` | Booleano | Obligatorio, default `true` `[EXTENSIÓN]` |
| `unavailableReason` | Texto nullable | Opcional `[EXTENSIÓN]` |
| `stock` | Entero nullable | Opcional; `null` = sin límite `[EXTENSIÓN]` |

Relaciones: `N:1` con `Category`; `1:N` con `OrderProducts`.

### REQ-DATA-05 — Entidad `Order` `[ORIGINAL + EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `name` | Texto | Obligatorio (nombre del cliente) |
| `total` | Numérico decimal / doble precisión | Obligatorio |
| `date` | FechaHora | Obligatorio, default ahora |
| `status` | Booleano | Obligatorio, default `false` (`false` pendiente, `true` lista) |
| `orderReadyAt` | FechaHora nullable | Null hasta completar |
| `deliveredAt` | FechaHora nullable | Null hasta entregar `[EXTENSIÓN]` |
| `ticketNumber` | Texto | Obligatorio, formato fijo `DDMM-001` (8 caracteres, p. ej. `1512-001`) `[EXTENSIÓN]` |
| `serviceDay` | Fecha | Obligatorio, fecha local del pedido; base del consecutivo diario `[EXTENSIÓN]` |
| `paymentId` | Entero | Obligatorio, **UNIQUE**, FK → `Payment.id`, `ON DELETE RESTRICT` `[EXTENSIÓN]` |

Relaciones: `1:N` con `OrderProducts`; `1:1` obligatoria con `Payment` (una orden solo existe si su pago está confirmado). **Sin relación con `User`**: el cliente del quiosco es público y no tiene cuenta.

### REQ-DATA-06 — Entidad `OrderProducts` `[ORIGINAL]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `orderId` | Entero | Obligatorio, FK → `Order.id`, `ON DELETE RESTRICT`, `ON UPDATE CASCADE` |
| `productId` | Entero | Obligatorio, FK → `Product.id`, `ON DELETE RESTRICT`, `ON UPDATE CASCADE` |
| `quantity` | Entero | Obligatorio, `>= 1` |

Relaciones: tabla de unión `N:M` con atributo `quantity` entre `Order` y `Product`.

### REQ-DATA-07 — Diagrama de relaciones y reglas de integridad
```
User (1) ──< (N) Session          (solo personal: ADMIN, COCINA)
Payment (1) ──< (1) Order (obligatoria: Order.paymentId)
Category (1) ──< (N) Product
Order (1) ──< (N) OrderProducts >── (1) Product
```

| Regla | Detalle |
| --- | --- |
| Orden de inserción del seed | `User` (2 cuentas de personal) → `Category` → `Product` → (datos de prueba opcionales) |
| Integridad referencial | `RESTRICT` en `Product.categoryId`, `OrderProducts.orderId`, `OrderProducts.productId`, `Order.paymentId`; `CASCADE` solo en `Session.userId` |
| Atomicidad | pago y `createOrder`: `PENDING → PAID` + `Order` + todos los `OrderProducts` (+ descuento de `stock`) en una única transacción |
| Unicidad | `Category.slug` único, `User.email` único, `Session.id/token` único, `Payment.reference` único, `Order.paymentId` único, **`(serviceDay, ticketNumber)` único** |
| Generación del ticket | Consecutivo diario con ceros a la izquierda (`DDMM-001`), mostrado como `Ticket #1512-` + **`001`** destacado (los últimos 3 dígitos en mayor tamaño y negrita ámbar); nunca un UID; si dos pedidos simultáneos chocan en la restricción compuesta, la transacción se reintenta con el siguiente consecutivo |
| Transiciones de pago | `PENDING → PAID \| FAILED`; un pago `PAID` no se reutiliza; un `PENDING` caduca por `expiresAt` |
| Transiciones de orden | `PENDING → READY (status=true, orderReadyAt=now) → DELIVERED (deliveredAt=now)`; sin retroceso; toda orden nace ligada a un pago `PAID` y recibe un `ticketNumber` de 8 caracteres |
| Índices recomendados | `Product(categoryId)`, `OrderProducts(orderId)`, `OrderProducts(productId)`, `Order(status, orderReadyAt)`, `UNIQUE (serviceDay, ticketNumber)`, `Order(deliveredAt)`, `Payment(reference)`, `Product(name)` para búsqueda |

### REQ-DATA-08 — Tipos compartidos de aplicación `[ORIGINAL + EXTENSIÓN]`
```
OrderItem         = { id: number, name: string, price: number, quantity: number, subtotal: number }
OrderWithProducts = Order + { orderProducts: Array<OrderProducts + { product: Product }> }
ProductsWithCategory = Array<Product + { category: Category }>
PaymentMethod     = 'TARJETA' | 'EFECTIVO'
PaymentStatus     = 'PENDING' | 'PAID' | 'FAILED'
Ticket            = { ticketNumber: string, name: string, total: number, method: PaymentMethod, status: 'PENDING' | 'READY' | 'DELIVERED' }
```

### REQ-DATA-09 — Entidad `Payment` `[EXTENSIÓN]`
| Atributo | Tipo lógico | Restricciones |
| --- | --- | --- |
| `id` | Entero autoincremental | PK |
| `reference` | Texto | Obligatorio, **UNIQUE**, opaco |
| `amount` | Numérico decimal / doble precisión | Obligatorio, `> 0`, recalculado en servidor |
| `method` | Enumerado `TARJETA \| EFECTIVO` | Obligatorio |
| `status` | Enumerado `PENDING \| PAID \| FAILED` | Obligatorio, default `PENDING` |
| `createdAt` | FechaHora | Obligatorio, default ahora |
| `paidAt` | FechaHora nullable | Null hasta `PAID` |
| `expiresAt` | FechaHora | Obligatorio, caducidad del intento `PENDING` |

Relaciones: `1:1` obligatoria con `Order` (`Order.paymentId`). Sin `userId`: el pago se hace desde el quiosco público. Nunca guarda datos de tarjeta ni credenciales.

---

## Assets y diseño visual — Assets y diseño visual `[ORIGINAL]`

### 16.1 Assets requeridos
| Asset | Ruta | Uso |
| --- | --- | --- |
| Logotipo | `/logo.svg` | `Logo` en sidebars y `/orders` |
| 6 iconos de categoría | `/icon_{slug}.svg` | `CategoryIcon` |
| 59 fotos de producto | `/products/{image}.jpg` | `ProductCard` e `ImageUpload` ("Imagen Actual") |
| Favicon | `favicon.ico` | Icono del sitio |

Listado exacto de imágenes: Apéndice A.

### 16.2 Tokens visuales
| Token | Valor | Uso |
| --- | --- | --- |
| Fondo global | `bg-gray-100` | `body`, `main` admin |
| Ámbar activo | `bg-amber-400` | Navegación activa, "Crear Producto", "Volver", "Ir a Productos" |
| Precio | `text-amber-500 font-black text-4xl` | `ProductCard` |
| Botón primario | `bg-indigo-600 hover:bg-indigo-800 text-white` | "Agregar", "Registrar Producto", "Guardar Cambios", "Buscar", "Marcar Orden Completada" |
| Confirmar pedido | `bg-black text-white uppercase font-bold` | "Confirmar Pedido" |
| Superficies | `bg-white`, `border`, `shadow`, `rounded-lg` | Tarjetas, tablas, sidebars |
| Textos | `text-gray-900`, `text-gray-600`, `text-gray-500`, `text-slate-600`, `text-slate-800` | Jerarquía |
| Error | `text-red-600` | `XCircleIcon` de eliminar ítem |
| Tipografía | Inter (latin) | Global |
| Breakpoints | `md` 3 columnas; `lg` órdenes 2 col / summary `w-96`; `xl` catálogo 2 col; `2xl` catálogo 4 col / órdenes 3 col | Responsive |
| Polling | **1000 ms** en `/admin/orders` y `/orders`, `revalidateOnFocus: false` | Tiempo real |

---

## Configuración y secretos — Configuración y secretos

| Variable | Uso | Requerida |
| --- | --- | --- |
| `DATABASE_URL` | Conexión directa a Neon (PostgreSQL serverless) con `sslmode=require`; `.env.testing` apunta a una base separada | Sí |
| `SESSION_SECRET` | Firma/validación de sesiones | Sí |
| `CLOUDINARY_CLOUD_NAME`, `CLOUDINARY_API_KEY`, `CLOUDINARY_API_SECRET` | Subida de imágenes (o variables equivalentes del proveedor elegido) | Según proveedor |
| `CLOUDINARY_UPLOAD_PRESET` (`utgx56zx` en el fuente) | Widget de subida sin firma | Según proveedor |
| `SEED_ADMIN_PASSWORD`, `SEED_COCINA_PASSWORD` | Contraseñas de las dos cuentas de personal | Sí (seed) |
| `SESSION_TTL_DAYS` (default `7`) | Expiración de sesión | No |
| `LOGIN_RATE_LIMIT` | Límite de intentos de login | No |
| `PAYMENT_MODE` (`sandbox`) | Activa el pago simulado; nunca conecta pasarela real | Sí (pago) |
| `PAYMENT_SIMULATE` (`fail` para forzar fallo) | Resultado determinista para probar el camino de error | No |

> ⚠️ El `.env` del proyecto fuente contiene credenciales reales de Render PostgreSQL y Cloudinary. **No copiarlas**: crear nuevas y rotar las expuestas. Proveer `.env.example` y mantener `.env` ignorado por VCS.

---
