mod categories;
pub use categories::categories;

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    categories::categories().await?;
    Ok(())
}

#[seeder(without_events)]
pub async fn users() -> laravel::Result<()> {
    let admin_password = std::env::var("SEED_ADMIN_PASSWORD").unwrap_or_else(|_| "password".to_string());
    let cocina_password = std::env::var("SEED_COCINA_PASSWORD").unwrap_or_else(|_| "password".to_string());

    User::first_or_create(
        User::email.eq("admin@quiosco.local"),
        create!(User {
            name: "Administrador",
            email: "admin@quiosco.local",
            password_hash: admin_password,
            role: "ADMIN",
            active: true,
        }),
    )
    .await?;

    User::first_or_create(
        User::email.eq("cocina@quiosco.local"),
        create!(User {
            name: "Cocina",
            email: "cocina@quiosco.local",
            password_hash: cocina_password,
            role: "COCINA",
            active: true,
        }),
    )
    .await?;

    Ok(())
}
