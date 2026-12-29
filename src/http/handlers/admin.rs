use laravel::auth::Authenticated;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::User;

#[derive(laravel::db::FromRow, Serialize)]
pub struct UserRow {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub active: bool,
    pub created_at: laravel::time::Timestamp,
}

pub async fn show_orders(user: Authenticated<User>) -> Page {
    inertia::render(
        "Admin/Orders",
        props! {
            "userName" => user.name.clone(),
            "userRole" => user.role.clone(),
        },
    )
}

pub async fn orders_api() -> Json<Value> {
    Json(json!([]))
}

/// Stub temporal hasta que los Módulos 5 y 7 construyan estas pantallas.
pub async fn admin_stub() -> &'static str {
    "En construcción"
}

pub async fn show_users(user: Authenticated<User>) -> laravel::Result<Page> {
    let rows = db::query!("SELECT id, name, email, role, active, created_at FROM users ORDER BY id")
        .select_as::<UserRow>()
        .await?;

    Ok(inertia::render(
        "Admin/Users",
        props! {
            "userName" => user.name.clone(),
            "userRole" => user.role.clone(),
            "users" => rows,
        },
    ))
}

#[laravel::input]
#[validate(anyone)]
pub struct CreateUserForm {
    #[validate(required)]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[validate(required)]
    role: String,
}

pub async fn create_user(_user: Authenticated<User>, form: Valid<CreateUserForm>) -> laravel::Result<Redirect> {
    if form.role != "ADMIN" && form.role != "COCINA" {
        invalid!(role => "Rol inválido");
    }

    let email = form.email.as_str();
    let existing = db::query!("SELECT id FROM users WHERE email = {email}")
        .select_one_as::<UserRow>()
        .await?;
    if existing.is_some() {
        invalid!(email => "El correo ya está registrado");
    }

    let name = form.name.as_str();
    let password = form.password.as_str();
    let role = form.role.as_str();
    db::query!(
        "INSERT INTO users (name, email, password_hash, role, active, created_at, updated_at) \
         VALUES ({name}, {email}, {password}, {role}, true, now(), now())"
    )
    .statement()
    .await?;

    Ok(Redirect::to("/admin/users"))
}

#[laravel::input]
#[validate(anyone)]
pub struct UpdateUserForm {
    id: u64,
    #[validate(required)]
    name: String,
    #[validate(required)]
    role: String,
    active: bool,
}

pub async fn update_user(_user: Authenticated<User>, form: Valid<UpdateUserForm>) -> laravel::Result<Redirect> {
    if form.role != "ADMIN" && form.role != "COCINA" {
        invalid!(role => "Rol inválido");
    }

    let target_id = form.id;
    let target = db::query!("SELECT id, name, email, role, active, created_at FROM users WHERE id = {target_id}")
        .select_one_as::<UserRow>()
        .await?
        .or_abort(404)?;

    if target.role == "ADMIN" && target.active && (form.role != "ADMIN" || !form.active) {
        let admins = db::query!("SELECT id FROM users WHERE role = 'ADMIN' AND active = true")
            .select_as::<UserRow>()
            .await?;
        if admins.len() <= 1 {
            invalid!(role => "No se puede desactivar ni degradar al último ADMIN activo");
        }
    }

    let name = form.name.as_str();
    let role = form.role.as_str();
    let active = form.active;
    db::query!(
        "UPDATE users SET name = {name}, role = {role}, active = {active}, updated_at = now() WHERE id = {target_id}"
    )
    .statement()
    .await?;

    Ok(Redirect::to("/admin/users"))
}
