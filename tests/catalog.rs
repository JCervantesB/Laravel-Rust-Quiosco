use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct CountRow {
    n: i64,
}

#[derive(laravel::db::FromRow)]
struct ProductNameRow {
    name: String,
    price: f64,
}

#[laravel::test]
async fn seed_is_idempotent_with_exact_dataset(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    app.seed(seeders::database).await;

    let total = db::query!("SELECT count(*) AS n FROM products").scalar::<i64>().await?;
    assert_eq!(total, Some(59));

    let by_category = db::query!("SELECT count(*) AS n FROM products WHERE category_id = 1")
        .scalar::<i64>()
        .await?;
    assert_eq!(by_category, Some(14));

    let duplicate =
        db::query!("SELECT name, price::double precision AS price FROM products WHERE id IN (3, 4) ORDER BY id")
            .select_as::<ProductNameRow>()
            .await?;
    assert_eq!(duplicate.len(), 2);
    assert_eq!(duplicate[0].name, duplicate[1].name);
    assert_eq!(duplicate[0].price, 54.9);

    let trailing_space = db::query!("SELECT name, price::double precision AS price FROM products WHERE id = 17")
        .select_one_as::<ProductNameRow>()
        .await?
        .expect("producto 17");
    assert!(trailing_space.name.ends_with(' '), "se conserva el espacio final");
    assert_eq!(trailing_space.price, 19.9);
    Ok(())
}

#[laravel::test]
async fn root_redirects_and_category_page_renders_cards(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    app.get("/").await.assert_redirect_to("/order/cafe");

    app.get("/order/cafe")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Order/Category")
        .has("products");

    let count = db::query!("SELECT count(*) AS n FROM products WHERE category_id = 1")
        .select_one_as::<CountRow>()
        .await?
        .expect("conteo");
    assert_eq!(count.n, 14);
    Ok(())
}
