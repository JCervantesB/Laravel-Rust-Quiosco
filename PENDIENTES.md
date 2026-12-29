# Pendientes del Quiosco 1.0

Trabajo deliberadamente **fuera de alcance** del curso. No forma parte de los 83 `REQ-*` entregados ni de los 14 módulos verificados.

| Pendiente | Motivo |
|---|---|
| Notificaciones por correo o SMS al cliente | Requiere integración con un proveedor externo y credenciales; el aviso al cliente se hace en el tablero público «Ordenes Listas». |
| Categorías adicionales a las seis | El dataset sembrado y los iconos se fijan en seis categorías; añadir más no aporta nueva regla de negocio. |
| Búsqueda avanzada con filtros combinados | El alcance cubre búsqueda por nombre en administración; los filtros combinados pertenecen a una iteración posterior. |
| Hoja de ruta pública y deduplicación de sugerencias | No hay formulario de sugerencias ni hoja de ruta en el producto. |
| Endurecer el límite de «Agregar» a 5 unidades | El carrito aplica el límite en cliente; reforzarlo en servidor y con pruebas de concurrencia queda para la siguiente iteración. |
| Pasarela de pago real y datos de tarjeta | El pago es simulado (`PAYMENT_MODE=sandbox`, `PAYMENT_SIMULATE=fail`); nunca se recogen ni guardan datos bancarios. |
| Impresión física del ticket | La pantalla de ticket se muestra y vuelve al inicio tras 8 segundos; la impresión depende de hardware ajeno al curso. |
| Actualizar versiones beta de Laravel Rust | Las versiones quedan fijadas en `Cargo.lock` y `package-lock.json`; cualquier actualización exige un cambio OpenSpec explícito. |
