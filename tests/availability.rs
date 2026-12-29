use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct AvailabilityRow {
    available: bool,
    unavailable_reason: Option<String>,
}

#[laravel::test]
async fn seed_products_start_available(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let unavailable = db::query!("SELECT count(*) AS n FROM products WHERE available = false")
        .scalar::<i64>()
        .await?;
    assert_eq!(unavailable, Some(0));
    Ok(())
}

#[laravel::test]
async fn toggle_changes_availability_immediately_and_requires_admin(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    let admin = User::query()
        .filter(User::email.eq("admin@quiosco.local"))
        .first_or_fail()
        .await?;

    app.patch("/admin/products/1/toggle")
        .acting_as(&cook)
        .json(json!({ "available": false }))
        .await
        .assert_status(403);

    app.patch("/admin/products/1/toggle")
        .acting_as(&admin)
        .form([("available", "false"), ("unavailable_reason", "Agotado")])
        .await
        .assert_redirect_to("/admin/products");

    let row = db::query!("SELECT available, unavailable_reason FROM products WHERE id = 1")
        .select_one_as::<AvailabilityRow>()
        .await?
        .expect("producto 1");
    assert!(!row.available);
    assert_eq!(row.unavailable_reason.as_deref(), Some("Agotado"));

    app.get("/order/cafe")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Order/Category")
        .has("products");

    // Reactivar limpia el motivo
    app.patch("/admin/products/1/toggle")
        .acting_as(&admin)
        .form([("available", "true")])
        .await
        .assert_redirect_to("/admin/products");
    let restored = db::query!("SELECT available, unavailable_reason FROM products WHERE id = 1")
        .select_one_as::<AvailabilityRow>()
        .await?
        .expect("producto 1");
    assert!(restored.available);
    assert_eq!(restored.unavailable_reason, None);
    Ok(())
}

#[laravel::test]
async fn product_form_saves_available_flag_and_reason(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let admin = User::query()
        .filter(User::email.eq("admin@quiosco.local"))
        .first_or_fail()
        .await?;

    app.post("/admin/products")
        .acting_as(&admin)
        .form([
            ("name", "Producto Sin Stock"),
            ("price", "20.00"),
            ("category_id", "1"),
            ("image", "cafe_01"),
            ("available", "on"),
            ("unavailable_reason", ""),
        ])
        .await
        .assert_redirect_to("/admin/products");

    let row = db::query!("SELECT available, unavailable_reason FROM products WHERE name = 'Producto Sin Stock'")
        .select_one_as::<AvailabilityRow>()
        .await?
        .expect("producto creado");
    assert!(row.available);
    assert_eq!(row.unavailable_reason, None);
    Ok(())
}
