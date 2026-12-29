use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct SlugRow {
    slug: String,
}

#[laravel::test]
async fn seed_creates_six_categories_in_exact_order(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;
    app.seed(seeders::categories).await;

    let slugs = db::query!("SELECT slug FROM categories ORDER BY sort_order, id")
        .select_as::<SlugRow>()
        .await?;
    let names: Vec<&str> = slugs.iter().map(|row| row.slug.as_str()).collect();
    assert_eq!(
        names,
        vec!["cafe", "hamburguesa", "pizza", "dona", "pastel", "galletas"]
    );
    Ok(())
}

#[laravel::test]
async fn public_category_route_and_inactive_404(app: Application) -> laravel::Result<()> {
    app.seed(seeders::categories).await;
    app.get("/order/cafe")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Order/Category");
    app.get("/order/inexistente").await.assert_status(404);

    db::query!("UPDATE categories SET active = false WHERE slug = 'cafe'")
        .update()
        .await?;
    app.get("/order/cafe").await.assert_status(404);
    Ok(())
}

#[laravel::test]
async fn admin_only_crud_and_delete_blocked_with_products(app: Application) -> laravel::Result<()> {
    app.seed(seeders::users).await;
    app.seed(seeders::categories).await;

    let cook = User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await?;
    app.get("/admin/categories")
        .acting_as(&cook)
        .json(json!({}))
        .await
        .assert_status(403);

    app.post("/admin/categories")
        .acting_as(&cook)
        .form([("name", "Postres"), ("slug", "postres"), ("sort_order", "7")])
        .await
        .assert_status(403);

    let admin = User::query()
        .filter(User::email.eq("admin@quiosco.local"))
        .first_or_fail()
        .await?;
    app.post("/admin/categories")
        .acting_as(&admin)
        .form([("name", "Postres"), ("slug", "postres"), ("sort_order", "7")])
        .await
        .assert_redirect_to("/admin/categories");

    // Duplicar slug falla por UNIQUE en la base de datos
    let duplicate =
        db::query!("INSERT INTO categories (name, slug, active, sort_order) VALUES ('Otro', 'postres', true, 8)")
            .statement()
            .await;
    assert!(db::is_unique_violation(&duplicate.unwrap_err()));

    // Un producto asociado bloquea la eliminación por FK RESTRICT
    db::query!(
        "INSERT INTO products (name, price, image, category_id, available) \
         VALUES ('Café', 10.00, 'cafe_01', (SELECT id FROM categories WHERE slug = 'cafe'), true)"
    )
    .statement()
    .await?;
    let blocked = db::query!("DELETE FROM categories WHERE slug = 'cafe'")
        .statement()
        .await;
    assert!(blocked.is_err(), "la FK RESTRICT debe bloquear el borrado");
    Ok(())
}
