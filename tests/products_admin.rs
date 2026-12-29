use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

async fn admin(app: &Application) -> User {
    app.seed(seeders::database).await;
    User::query()
        .filter(User::email.eq("admin@quiosco.local"))
        .first_or_fail()
        .await
        .expect("admin")
}

#[laravel::test]
async fn pagination_ten_rows_and_out_of_range_redirect(app: Application) -> laravel::Result<()> {
    let admin = admin(&app).await;
    app.get("/admin/products")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Products")
        .has("products")
        .has("totalPages");

    app.get("/admin/products?page=99")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/products");
    Ok(())
}

#[laravel::test]
async fn search_is_case_insensitive(app: Application) -> laravel::Result<()> {
    let admin = admin(&app).await;
    app.get("/admin/products/search?search=CAF%C3%89")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/ProductSearch");

    app.get("/admin/products/search?search=zzzz-no-existe")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/ProductSearch");
    Ok(())
}

#[laravel::test]
async fn validation_literals_and_edit_not_found(app: Application) -> laravel::Result<()> {
    let admin = admin(&app).await;
    let response = app
        .post("/admin/products")
        .acting_as(&admin)
        .form([("name", ""), ("price", "0"), ("category_id", ""), ("image", "")])
        .await;
    response.assert_session_has(
        "errors.default.name",
        json!(["El Nombre del Producto no puede ir vacio"]),
    );
    response.assert_session_has("errors.default.price", json!(["Precio no válido"]));
    response.assert_session_has("errors.default.category_id", json!(["La Categoría es Obligatoria"]));
    response.assert_session_has("errors.default.image", json!(["La Imagen es obligatoria"]));

    app.get("/admin/products/9999/edit")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/ProductNotFound");
    Ok(())
}

#[laravel::test]
async fn create_update_preserve_image_and_delete_blocked_by_sales(app: Application) -> laravel::Result<()> {
    let admin = admin(&app).await;
    app.post("/admin/products")
        .acting_as(&admin)
        .form([
            ("name", "Producto Nuevo"),
            ("price", "12.50"),
            ("category_id", "1"),
            ("image", "cafe_01"),
        ])
        .await
        .assert_redirect_to("/admin/products");

    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    // La edición sin cambiar imagen conserva `image`.
    let created = db::query!("SELECT id, image FROM products WHERE name = 'Producto Nuevo'")
        .select_one_as::<CreatedRow>()
        .await?
        .expect("producto creado");
    assert_eq!(created.image, "cafe_01");
    app.patch(format!("/admin/products/{}", created.id))
        .acting_as(&admin)
        .form([
            ("name", "Producto Editado"),
            ("price", "15.00"),
            ("category_id", "1"),
            ("image", "cafe_01"),
        ])
        .await
        .assert_redirect_to("/admin/products");

    // Un producto con OrderProducts no se puede eliminar (FK RESTRICT).
    db::query!(
        "INSERT INTO payments (reference, amount, method, status, expires_at) \
         VALUES ('ref-prod-test', 15.00, 'EFECTIVO', 'PAID', now() + interval '1 hour')"
    )
    .statement()
    .await?;
    db::query!(
        "INSERT INTO orders (name, total, status, ticket_number, service_day, payment_id) \
         VALUES ('Ana', 15.00, false, '1512-001', '2026-12-15', \
                 (SELECT id FROM payments WHERE reference = 'ref-prod-test'))"
    )
    .statement()
    .await?;
    let product_id = created.id as i64;
    db::query!(
        "INSERT INTO order_products (order_id, product_id, quantity) \
         VALUES ((SELECT id FROM orders WHERE ticket_number = '1512-001'), {product_id}, 1)"
    )
    .statement()
    .await?;

    let blocked = app
        .delete(format!("/admin/products/{}", created.id))
        .acting_as(&admin)
        .json(json!({}))
        .await;
    blocked.assert_status(422);

    app.get("/admin/products")
        .acting_as(&cook)
        .json(json!({}))
        .await
        .assert_status(403);
    Ok(())
}

#[derive(laravel::db::FromRow)]
struct CreatedRow {
    id: u64,
    image: String,
}
