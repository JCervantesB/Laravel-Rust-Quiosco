use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct KitchenOrderRow {
    status: bool,
    order_ready_at: Option<String>,
    delivered_at: Option<String>,
}

async fn paid_order(app: &Application, name: &str) -> laravel::Result<u64> {
    let items = r#"[{"id":1,"quantity":2},{"id":2,"quantity":1}]"#;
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
    Ok(db::query!("SELECT id FROM orders ORDER BY id DESC LIMIT 1")
        .scalar::<u64>()
        .await?
        .expect("orden"))
}

#[laravel::test]
async fn orders_api_requires_session_and_returns_pending_with_full_products(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    let order_id = paid_order(&app, "Ana").await?;

    app.get("/admin/orders/api")
        .header("accept", "application/json")
        .await
        .assert_unauthorized();

    let response = app.get("/admin/orders/api").acting_as(&cook).await;
    response.assert_ok().assert_header("cache-control", "no-store");
    response.assert_json_path("0.id", order_id);
    response.assert_json_path("0.name", "Ana");
    response.assert_json_path("0.status", false);
    response.assert_json_count_at("0.orderProducts", 2);
    response.assert_json_path("0.orderProducts.0.product.name", " Café Caramel con Chocolate ");
    response.assert_json_path("0.orderProducts.0.product.categoryId", 1);
    response.assert_json_path("0.orderProducts.0.product.available", true);

    let page = app.get("/admin/orders").acting_as(&cook).await;
    page.assert_ok()
        .assert_inertia()
        .component("Admin/Orders")
        .equals("orders.0.id", order_id);
    Ok(())
}

#[laravel::test]
async fn complete_order_is_idempotent_and_moves_to_history(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    let order_id = paid_order(&app, "Ana").await?;

    app.post("/admin/orders/complete")
        .acting_as(&cook)
        .form([("order_id", order_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders");

    let first = db::query!(
        "SELECT status, order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at \
         FROM orders WHERE id = {order_id}"
    )
    .select_one_as::<KitchenOrderRow>()
    .await?
    .expect("orden");
    assert!(first.status);
    assert!(first.order_ready_at.is_some());
    assert_eq!(first.delivered_at, None);

    app.post("/admin/orders/complete")
        .acting_as(&cook)
        .form([("order_id", order_id.to_string())])
        .await
        .assert_redirect_to("/admin/orders");

    let second = db::query!(
        "SELECT status, order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at \
         FROM orders WHERE id = {order_id}"
    )
    .select_one_as::<KitchenOrderRow>()
    .await?
    .expect("orden");
    assert_eq!(second.order_ready_at, first.order_ready_at);

    app.get("/admin/orders/api")
        .acting_as(&cook)
        .await
        .assert_ok()
        .assert_json_count(0);

    let history = app.get("/admin/orders/history").acting_as(&cook).await;
    history
        .assert_ok()
        .assert_inertia()
        .component("Admin/OrdersHistory")
        .equals("orders.0.id", order_id)
        .equals("orders.0.name", "Ana");
    Ok(())
}

#[laravel::test]
async fn invalid_order_id_and_cocina_rbac(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;

    for invalid in ["abc", "0", ""] {
        let response = app
            .post("/admin/orders/complete")
            .acting_as(&cook)
            .form([("order_id", invalid)])
            .await;
        response.assert_session_has("errors.default.order_id", json!(["Hay errores"]));
    }

    app.get("/admin/users").acting_as(&cook).await.assert_forbidden();
    app.get("/admin/categories").acting_as(&cook).await.assert_forbidden();
    Ok(())
}
