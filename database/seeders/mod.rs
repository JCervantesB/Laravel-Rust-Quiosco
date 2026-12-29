mod categories;
mod products;
pub use categories::categories;
pub use products::products;

use laravel::config;
use laravel::db;
use laravel::db::seeder;
use laravel::hash;
use laravel::model::create;

use crate::config::seed::Seed;
use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    categories::categories().await?;
    products::products().await?;
    Ok(())
}

async fn ensure_staff(email: &str, name: &str, role: &str, password: &str) -> laravel::Result<()> {
    let user = User::first_or_create(
        User::email.eq(email),
        create!(User {
            name,
            email,
            password_hash: password,
            role,
            active: true,
        }),
    )
    .await?;

    // Si la cuenta ya existía con otra contraseña, actualiza el hash para que
    // cambiar SEED_* en .env surta efecto al volver a sembrar.
    if !hash::check(password, &user.password_hash).await {
        let password_hash = hash::make(password).await?;
        let user_id = user.id;
        db::query!("UPDATE users SET password_hash = {password_hash} WHERE id = {user_id}")
            .statement()
            .await?;
    }
    Ok(())
}

#[seeder(without_events)]
pub async fn users() -> laravel::Result<()> {
    let seed = config().section::<Seed>().clone();
    ensure_staff("admin@quiosco.local", "Administrador", "ADMIN", &seed.admin_password).await?;
    ensure_staff("cocina@quiosco.local", "Cocina", "COCINA", &seed.cocina_password).await?;
    Ok(())
}
