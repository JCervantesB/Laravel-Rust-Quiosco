use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

const GENERIC_ERROR: &str = "Credenciales inválidas";
const ADMIN_PASSWORD: &str = "admin-test-12345";
const COCINA_PASSWORD: &str = "cocina-test-67890";

async fn seed_users(app: &Application) {
    app.seed(seeders::users).await;
}

fn generic_error_assert(response: &laravel::testing::TestResponse) {
    response.assert_session_has("errors.default.email", json!([GENERIC_ERROR]));
}

async fn cook_user() -> laravel::Result<User> {
    User::query()
        .filter(User::email.eq("cocina@quiosco.local"))
        .first_or_fail()
        .await
}

#[laravel::test]
async fn login_page_renders(app: Application) {
    app.get("/login").await.assert_inertia().component("Auth/Login");
}

#[laravel::test]
async fn valid_credentials_redirect_to_admin_orders(app: Application) -> laravel::Result<()> {
    seed_users(&app).await;
    app.post("/login")
        .form([("email", "admin@quiosco.local"), ("password", ADMIN_PASSWORD)])
        .await
        .assert_redirect_to("/admin/orders");
    Ok(())
}

#[laravel::test]
async fn invalid_credentials_and_inactive_user_share_generic_error(app: Application) -> laravel::Result<()> {
    seed_users(&app).await;

    let unknown = app
        .post("/login")
        .form([("email", "nadie@quiosco.local"), ("password", ADMIN_PASSWORD)])
        .await;
    generic_error_assert(&unknown);

    let wrong = app
        .post("/login")
        .form([("email", "admin@quiosco.local"), ("password", "incorrecta")])
        .await;
    generic_error_assert(&wrong);

    let cook = cook_user().await?;
    let cook_id = cook.id;
    db::query!("UPDATE users SET active = false WHERE id = {cook_id}")
        .update()
        .await?;

    let inactive = app
        .post("/login")
        .form([("email", "cocina@quiosco.local"), ("password", COCINA_PASSWORD)])
        .await;
    generic_error_assert(&inactive);
    Ok(())
}

#[laravel::test]
async fn guest_gets_401_on_admin_json_endpoint(app: Application) {
    app.get("/admin/orders/api").json(json!({})).await.assert_status(401);
}

#[laravel::test]
async fn rbac_matrix_for_cocina(app: Application) -> laravel::Result<()> {
    seed_users(&app).await;
    let cook = cook_user().await?;

    app.get("/admin/orders/api")
        .acting_as(&cook)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!([]));

    app.get("/admin/users")
        .acting_as(&cook)
        .json(json!({}))
        .await
        .assert_status(403);

    app.get("/admin/products")
        .acting_as(&cook)
        .json(json!({}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn inactive_user_with_session_gets_401(app: Application) -> laravel::Result<()> {
    seed_users(&app).await;
    app.post("/login")
        .form([("email", "cocina@quiosco.local"), ("password", COCINA_PASSWORD)])
        .await
        .assert_redirect_to("/admin/orders");

    let cook = cook_user().await?;
    let cook_id = cook.id;
    db::query!("UPDATE users SET active = false WHERE id = {cook_id}")
        .update()
        .await?;

    app.get("/admin/orders/api").json(json!({})).await.assert_status(401);
    Ok(())
}
