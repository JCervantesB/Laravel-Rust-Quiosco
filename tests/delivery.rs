use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct DeliveryOrderRow {
    status: bool,
    order_ready_at: Option<String>,
    delivered_at: Option<String>,
}

async fn create_ready_order(app: &Application, name: &str) -> laravel::Result<u64> {
    let items = r#"[{"id":1,"quantity":1}]"#;
    app.post("/startPayment")
        .form([("name", name), ("items", items), ("method", "TARJETA")])
        .await
        .assert_ok();
    let reference = db::query!("SELECT reference FROM payments ORDER BY id DESC LIMIT 1")
        .scalar::<String>()
        .await?
        .expect("referencia");
    app.post("/payNow")
        .form([("reference", reference.as_str()), ("name", name), ("items", items)])
        .await
        .assert_ok();
    let order_id = db::query!("SELECT id FROM orders ORDER BY id DESC LIMIT 1")
        .scalar::<u64>()
        .await?
        .expect("orden");
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    app.post("/admin/orders/complete")
        .acting_as(&cook)
        .form([("order_id", order_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders");
    Ok(order_id)
}

#[laravel::test]
async fn public_board_is_empty_and_has_no_cache(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let page = app.get("/orders").await;
    page.assert_ok().assert_inertia().component("Orders/Ready");

    let response = app.get("/orders/api").await;
    response.assert_ok().assert_header("cache-control", "no-store");
    response.assert_json_count(0);
    Ok(())
}

#[laravel::test]
async fn ready_orders_api_returns_top_five_newest_not_delivered(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let ids = [
        create_ready_order(&app, "Uno").await?,
        create_ready_order(&app, "Dos").await?,
        create_ready_order(&app, "Tres").await?,
        create_ready_order(&app, "Cuatro").await?,
        create_ready_order(&app, "Cinco").await?,
        create_ready_order(&app, "Seis").await?,
    ];

    // Bajo #[laravel::test] todas las peticiones comparten una transacción y `now()` es constante;
    // separamos las marcas para comprobar el orden `orderReadyAt DESC`.
    for (index, order_id) in ids.iter().enumerate() {
        let offset = index as i64;
        db::query!("UPDATE orders SET order_ready_at = now() + ({offset} * interval '1 second') WHERE id = {order_id}")
            .statement()
            .await?;
    }

    let response = app.get("/orders/api").await;
    response.assert_ok().assert_header("cache-control", "no-store");
    response.assert_json_count(5);
    response.assert_json_path("0.id", ids[5]);
    response.assert_json_path("4.id", ids[1]);
    response.assert_json_path("0.orderProducts.0.product.name", " Café Caramel con Chocolate ");

    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    app.post("/admin/orders/deliver")
        .acting_as(&cook)
        .form([("order_id", ids[5].to_string())])
        .await
        .assert_redirect_to("/admin/orders/history");

    let response = app.get("/orders/api").await;
    response.assert_ok().assert_json_count(5);
    response.assert_json_path("0.id", ids[4]);
    Ok(())
}

#[laravel::test]
async fn deliver_order_requires_staff_ready_state_and_is_idempotent(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    let items = r#"[{"id":1,"quantity":1}]"#;
    app.post("/startPayment")
        .form([("name", "Pendiente"), ("items", items), ("method", "TARJETA")])
        .await
        .assert_ok();
    let reference = db::query!("SELECT reference FROM payments ORDER BY id DESC LIMIT 1")
        .scalar::<String>()
        .await?
        .expect("referencia");
    app.post("/payNow")
        .form([
            ("reference", reference.as_str()),
            ("name", "Pendiente"),
            ("items", items),
        ])
        .await
        .assert_ok();
    let pending_id = db::query!("SELECT id FROM orders ORDER BY id DESC LIMIT 1")
        .scalar::<u64>()
        .await?
        .expect("orden pendiente");

    let ready_id = create_ready_order(&app, "Lista").await?;

    app.post("/admin/orders/deliver")
        .header("accept", "application/json")
        .form([("order_id", ready_id.to_string())])
        .await
        .assert_unauthorized();

    let response = app
        .post("/admin/orders/deliver")
        .acting_as(&cook)
        .form([("order_id", "abc")])
        .await;
    response.assert_session_has("errors.default.order_id", json!(["Hay errores"]));

    // No se puede entregar una orden pendiente (PENDING -> DELIVERED está prohibido).
    app.post("/admin/orders/deliver")
        .acting_as(&cook)
        .form([("order_id", pending_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders/history");
    let pending = db::query!(
        "SELECT status, order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at \
         FROM orders WHERE id = {pending_id}"
    )
    .select_one_as::<DeliveryOrderRow>()
    .await?
    .expect("pendiente");
    assert!(!pending.status);
    assert_eq!(pending.delivered_at, None);

    // Entrega de la orden lista y repetición idempotente.
    app.post("/admin/orders/deliver")
        .acting_as(&cook)
        .form([("order_id", ready_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders/history");
    let first = db::query!(
        "SELECT status, order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at \
         FROM orders WHERE id = {ready_id}"
    )
    .select_one_as::<DeliveryOrderRow>()
    .await?
    .expect("lista");
    assert!(first.status);
    assert!(first.order_ready_at.is_some());
    assert!(first.delivered_at.is_some());

    app.post("/admin/orders/deliver")
        .acting_as(&cook)
        .form([("order_id", ready_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders/history");
    let second = db::query!(
        "SELECT status, order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at \
         FROM orders WHERE id = {ready_id}"
    )
    .select_one_as::<DeliveryOrderRow>()
    .await?
    .expect("lista");
    assert_eq!(second.delivered_at, first.delivered_at);

    let board = app.get("/orders/api").await;
    board.assert_ok().assert_json_count(0);

    let history = app.get("/admin/orders/history").acting_as(&cook).await;
    history
        .assert_ok()
        .assert_inertia()
        .component("Admin/OrdersHistory")
        .equals("orders.0.id", ready_id);
    Ok(())
}
