use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{Category, User};

#[derive(laravel::db::FromRow, Serialize, serde::Deserialize)]
pub struct CategoryRow {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub active: bool,
    pub sort_order: i32,
    pub product_count: Option<i64>,
}

#[derive(laravel::db::FromRow, Serialize)]
pub struct ProductRow {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub image: String,
    pub category_id: u64,
    pub available: bool,
}

async fn active_categories() -> laravel::Result<Vec<CategoryRow>> {
    db::query!(
        "SELECT c.id, c.name, c.slug, c.icon, c.active, c.sort_order, \
                (SELECT count(*) FROM products p WHERE p.category_id = c.id) AS product_count \
         FROM categories c WHERE c.active = true ORDER BY c.sort_order, c.id"
    )
    .select_as::<CategoryRow>()
    .await
}

pub async fn show_order_category(Params(slug): Params<String>) -> laravel::Result<Page> {
    let category = Category::query()
        .filter(Category::slug.eq(&slug))
        .filter(Category::active.eq(true))
        .first()
        .await?
        .or_abort(404)?;

    let category_id = category.id;
    let products = db::query!(
        "SELECT p.id, p.name, p.price::double precision AS price, p.image, p.category_id, p.available \
         FROM products p WHERE p.category_id = {category_id} ORDER BY p.id"
    )
    .select_as::<ProductRow>()
    .await?;

    Ok(inertia::render(
        "Order/Category",
        props! {
            "categories" => active_categories().await?,
            "activeSlug" => category.slug,
            "categoryName" => category.name,
            "products" => products,
        },
    ))
}

#[derive(laravel::db::FromRow, Serialize)]
pub struct AdminCategoryRow {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub active: bool,
    pub sort_order: i32,
    pub product_count: i64,
}

pub async fn index_admin(user: Authenticated<User>) -> laravel::Result<Page> {
    let rows = db::query!(
        "SELECT c.id, c.name, c.slug, c.icon, c.active, c.sort_order, \
                (SELECT count(*) FROM products p WHERE p.category_id = c.id) AS product_count \
         FROM categories c ORDER BY c.sort_order, c.id"
    )
    .select_as::<AdminCategoryRow>()
    .await?;

    Ok(inertia::render(
        "Admin/Categories",
        props! {
            "userName" => user.name.clone(),
            "userRole" => user.role.clone(),
            "categories" => rows,
        },
    ))
}

fn normalize_slug(raw: &str) -> String {
    raw.trim().to_lowercase()
}

#[laravel::input]
#[validate(anyone)]
pub struct CategoryForm {
    #[validate(required)]
    name: String,
    #[validate(required)]
    slug: String,
    #[validate(required)]
    sort_order: i32,
}

pub async fn create_category(_user: Authenticated<User>, form: Valid<CategoryForm>) -> laravel::Result<Redirect> {
    let slug = normalize_slug(&form.slug);
    if slug.is_empty()
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        invalid!(slug => "Slug inválido");
    }
    let existing = db::query!("SELECT id FROM categories WHERE slug = {slug}")
        .select_one_as::<CategoryRow>()
        .await?;
    if existing.is_some() {
        invalid!(slug => "El slug ya está registrado");
    }
    let name = form.name.trim();
    let icon = format!("/icon_{slug}.svg");
    let sort_order = form.sort_order;
    db::query!(
        "INSERT INTO categories (name, slug, icon, active, sort_order) \
         VALUES ({name}, {slug}, {icon}, true, {sort_order})"
    )
    .statement()
    .await?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn update_category(
    Params(id): Params<u64>,
    _user: Authenticated<User>,
    form: Valid<CategoryForm>,
) -> laravel::Result<Redirect> {
    let category_id = id;
    db::query!(
        "SELECT c.id, c.name, c.slug, c.icon, c.active, c.sort_order, 0 AS product_count \
         FROM categories c WHERE c.id = {category_id}"
    )
    .select_one_as::<CategoryRow>()
    .await?
    .or_abort(404)?;
    let slug = normalize_slug(&form.slug);
    if slug.is_empty()
        || !slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        invalid!(slug => "Slug inválido");
    }
    let existing = db::query!("SELECT id FROM categories WHERE slug = {slug} AND id <> {category_id}")
        .select_one_as::<CategoryRow>()
        .await?;
    if existing.is_some() {
        invalid!(slug => "El slug ya está registrado");
    }
    let name = form.name.trim();
    let icon = format!("/icon_{slug}.svg");
    let sort_order = form.sort_order;
    db::query!(
        "UPDATE categories SET name = {name}, slug = {slug}, icon = {icon}, sort_order = {sort_order} \
         WHERE id = {category_id}"
    )
    .statement()
    .await?;
    Ok(Redirect::to("/admin/categories"))
}

#[laravel::input]
#[validate(anyone)]
pub struct ToggleForm {
    active: bool,
}

pub async fn toggle_category(
    Params(id): Params<u64>,
    _user: Authenticated<User>,
    form: Valid<ToggleForm>,
) -> laravel::Result<Redirect> {
    let category_id = id;
    let active = form.active;
    db::query!("UPDATE categories SET active = {active} WHERE id = {category_id}")
        .statement()
        .await?;
    Ok(Redirect::to("/admin/categories"))
}

pub async fn delete_category(Params(id): Params<u64>, _user: Authenticated<User>) -> laravel::Result<Redirect> {
    let category_id = id;
    let count = db::query!("SELECT count(*) AS n FROM products WHERE category_id = {category_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if count > 0 {
        invalid!(id => "No se puede eliminar una categoría con productos; reasígnalos antes");
    }
    db::query!("DELETE FROM categories WHERE id = {category_id}")
        .statement()
        .await?;
    Ok(Redirect::to("/admin/categories"))
}
