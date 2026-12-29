# PRD — Quiosco de Comida Rápida

**Solicitud formal del cliente**

Necesitamos un quiosco digital para tomar pedidos de comida rápida y coordinar lo que ocurre desde que se elige un producto hasta que se entrega.

## Objetivo

Que una persona pueda hacer su pedido sin confundirse, que la cocina sepa qué tiene que preparar en cada momento y que la administración pueda mantener el catálogo al día.

## Quiénes lo usan

- **Cliente:** se acerca al quiosco sin iniciar sesión, elige sus productos, paga y recibe un ticket con el número de pedido. Mira la pantalla de «Órdenes Listas» y presenta su ticket para recoger la compra.
- **Cocina:** inicia sesión, ve los pedidos que faltan por preparar y avisa cuando uno está terminado; también registra la entrega.
- **Administrador:** inicia sesión y hace todo lo anterior, además de gestionar el catálogo, la disponibilidad y las cuentas del personal.

Solo el personal (administrador y cocina) necesita cuenta y contraseña. El quiosco del cliente es público: cualquier persona puede usarlo sin registrarse y no guarda datos personales ni historial de compras.

## Qué debe permitir el sistema

1. **Entrar al sistema (solo personal).** El administrador y la cocina acceden con su correo y contraseña. Si la cuenta está desactivada o las credenciales no son correctas, no pueden entrar. Al cerrar sesión, su acceso queda terminado. El cliente no inicia sesión.

2. **Elegir por categorías.** Los productos están organizados en categorías (café, hamburguesas, pizzas, donas, pasteles y galletas). Cada categoría muestra un icono y se puede activar o desactivar.

3. **Ver el catálogo.** Al abrir una categoría se ven sus productos con foto, nombre y precio. Los precios se muestran siempre en dólares de Estados Unidos y la interfaz está en español.

4. **Armar «Mi Pedido».** La persona puede agregar productos, subir o bajar cantidades, quitar artículos y ver el subtotal de cada uno y el total del pedido. El carrito es propio de cada sesión y no se conserva al recargar.

5. **Pagar y recibir el ticket.** Antes de pagar se pide el nombre del cliente. Si falta, el sistema lo indica. Después se muestra el importe total y se ofrece pagar con tarjeta simulada o en efectivo en mostrador. Solo si el pago se realiza correctamente el pedido queda registrado con sus productos, cantidades e importe total y pasa a cocina; al cliente se le entrega en pantalla un **ticket con el número de pedido**. Si el pago falla, no se crea ningún pedido y el carrito sigue igual.

6. **Preparar en cocina.** La cocina consulta los pedidos pendientes, identificados por su número de ticket, y los ve actualizados casi al instante, sin tener que recargar la página. Cuando termina uno, lo marca como listo y anota el momento.

7. **Consultar órdenes listas y registrar la entrega.** La pantalla pública «Órdenes Listas» muestra los pedidos que ya están listos con su número de ticket, también casi al instante. El cliente muestra su ticket, el personal registra cuándo se entregó y ese pedido deja de aparecer como pendiente de recoger.

8. **Administrar el catálogo.** El administrador puede crear, editar, activar, desactivar y eliminar categorías y productos, subir imágenes, buscar productos por nombre, paginar el listado y decidir si un producto está disponible o no. Un producto no disponible se muestra, pero no se puede pedir.

9. **Administrar cuentas del personal.** El administrador puede crear y editar cuentas de administradores y de cocina, asignar roles y activar o desactivar cuentas. No se puede dejar al sistema sin ningún administrador activo.

## Qué queda abierto

No incluimos inicialmente notificaciones por correo, categorías adicionales, búsqueda avanzada con muchos filtros ni una hoja de ruta pública. El pago se simula para poder probar el flujo completo, sin conectar una pasarela real ni guardar datos de tarjeta. Si con el uso aparecen nuevas necesidades, se evaluarán en su momento.

---

Este documento describe **qué debe hacer el sistema**, no cómo construirlo. Los detalles de cada fase —campos exactos, mensajes literales, validaciones, reglas de cada pantalla, rutas y datos de prueba— se entregarán por partes durante el curso, cuando corresponda trabajar en esa parte del producto.
