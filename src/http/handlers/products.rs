use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::IntoResponse;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Category, User};

const PAGE_SIZE: i64 = 10;

#[derive(laravel::db::FromRow, Serialize)]
pub struct AdminProductRow {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub image: String,
    pub category_id: u64,
    pub category_name: String,
    pub available: bool,
}

#[laravel::query]
pub struct PageQuery {
    #[default = 1]
    pub page: i64,
}

#[laravel::query]
pub struct SearchQuery {
    #[default]
    pub search: String,
}

fn admin_props(user: &User) -> (String, String) {
    (user.name.clone(), user.role.clone())
}

async fn product_count() -> laravel::Result<i64> {
    Ok(db::query!("SELECT count(*) AS n FROM products")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

async fn page_products(page: i64) -> laravel::Result<Vec<AdminProductRow>> {
    let skip = (page - 1) * PAGE_SIZE;
    db::query!(
        "SELECT p.id, p.name, p.price::double precision AS price, p.image, p.category_id, \
                c.name AS category_name, p.available \
         FROM products p JOIN categories c ON c.id = p.category_id \
         ORDER BY p.id LIMIT {PAGE_SIZE} OFFSET {skip}"
    )
    .select_as::<AdminProductRow>()
    .await
}

async fn category_rows() -> laravel::Result<Vec<Category>> {
    Category::query().order_by(Category::sort_order).get().await
}

pub async fn index_admin(user: Authenticated<User>, Query(query): Query<PageQuery>) -> laravel::Result<Response> {
    let total = product_count().await?;
    let total_pages = (total + PAGE_SIZE - 1) / PAGE_SIZE;
    if query.page < 1 || (total_pages > 0 && query.page > total_pages) {
        return Ok(Redirect::to("/admin/products").into_response());
    }
    let (user_name, user_role) = admin_props(&user);
    let products = page_products(query.page).await?;
    let page = inertia::render(
        "Admin/Products",
        props! {
            "userName" => user_name,
            "userRole" => user_role,
            "products" => products,
            "page" => query.page,
            "totalPages" => total_pages,
            "totalProducts" => total,
        },
    );
    Ok(page.into_response())
}

pub async fn search_admin(user: Authenticated<User>, Query(query): Query<SearchQuery>) -> laravel::Result<Page> {
    let (user_name, user_role) = admin_props(&user);
    let needle = format!("%{}%", query.search.to_lowercase());
    let products = db::query!(
        "SELECT p.id, p.name, p.price::double precision AS price, p.image, p.category_id, \
                c.name AS category_name, p.available \
         FROM products p JOIN categories c ON c.id = p.category_id \
         WHERE lower(p.name) LIKE {needle} ORDER BY p.id"
    )
    .select_as::<AdminProductRow>()
    .await?;

    Ok(inertia::render(
        "Admin/ProductSearch",
        props! {
            "userName" => user_name,
            "userRole" => user_role,
            "search" => query.search,
            "products" => products,
        },
    ))
}

pub async fn show_new(user: Authenticated<User>) -> laravel::Result<Page> {
    let (user_name, user_role) = admin_props(&user);
    Ok(inertia::render(
        "Admin/ProductFormPage",
        props! {
            "userName" => user_name,
            "userRole" => user_role,
            "mode" => "create",
            "product" => Option::<AdminProductRow>::None,
            "categories" => category_rows().await?,
        },
    ))
}

pub async fn show_edit(Params(id): Params<u64>, user: Authenticated<User>) -> laravel::Result<Page> {
    let (user_name, user_role) = admin_props(&user);
    let product_id = id;
    let product = db::query!(
        "SELECT p.id, p.name, p.price::double precision AS price, p.image, p.category_id, \
                c.name AS category_name, p.available \
         FROM products p JOIN categories c ON c.id = p.category_id WHERE p.id = {product_id}"
    )
    .select_one_as::<AdminProductRow>()
    .await?;

    match product {
        Some(product) => Ok(inertia::render(
            "Admin/ProductFormPage",
            props! {
                "userName" => user_name,
                "userRole" => user_role,
                "mode" => "edit",
                "product" => product,
                "categories" => category_rows().await?,
            },
        )),
        None => Ok(inertia::render(
            "Admin/ProductNotFound",
            props! {
                "userName" => user_name,
                "userRole" => user_role,
            },
        )),
    }
}

#[laravel::input]
#[validate(anyone)]
pub struct ProductInput {
    name: Option<String>,
    price: Option<String>,
    category_id: Option<String>,
    image: Option<String>,
    available: Option<String>,
    unavailable_reason: Option<String>,
}

struct ProductFields<'a> {
    name: &'a str,
    price: &'a str,
    category_id: &'a str,
    image: &'a str,
}

impl ProductInput {
    fn fields(&self) -> ProductFields<'_> {
        ProductFields {
            name: self.name.as_deref().unwrap_or("").trim(),
            price: self.price.as_deref().unwrap_or("").trim(),
            category_id: self.category_id.as_deref().unwrap_or("").trim(),
            image: self.image.as_deref().unwrap_or("").trim(),
        }
    }
}

fn validate_product(form: &ProductFields<'_>) -> Result<(), laravel::validation::InvalidInput> {
    let mut errors = laravel::validation::InvalidInput::new();
    if form.name.is_empty() {
        errors.add("name", "El Nombre del Producto no puede ir vacio");
    }
    match form.price.parse::<f64>() {
        Err(_) => {
            errors.add("price", "La Categoría es Obligatoria"); // errata literal del fuente
        }
        Ok(value) if value <= 0.0 => {
            errors.add("price", "Precio no válido");
        }
        Ok(_) => {}
    }
    match form.category_id.parse::<u64>() {
        Ok(0) | Err(_) => {
            errors.add("category_id", "La Categoría es Obligatoria");
        }
        Ok(_) => {}
    }
    if form.image.is_empty() {
        errors.add("image", "La Imagen es obligatoria");
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

pub async fn create_product(_user: Authenticated<User>, form: Valid<ProductInput>) -> laravel::Result<Redirect> {
    let fields = form.fields();
    if let Err(errors) = validate_product(&fields) {
        return Err(errors.into());
    }
    let name = fields.name;
    let price = fields.price.parse::<f64>().unwrap_or(0.0);
    let category_id = fields.category_id.parse::<u64>().unwrap_or(0);
    let image = fields.image;
    let available = form.available.is_some();
    let unavailable_reason = form
        .unavailable_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    db::query!(
        "INSERT INTO products (name, price, image, category_id, available, unavailable_reason) \
         VALUES ({name}, {price}, {image}, {category_id}, {available}, {unavailable_reason})"
    )
    .statement()
    .await?;
    Ok(Redirect::to("/admin/products").with("status", "Producto Creado correctamente"))
}

pub async fn update_product(
    Params(id): Params<u64>,
    _user: Authenticated<User>,
    form: Valid<ProductInput>,
) -> laravel::Result<Redirect> {
    let fields = form.fields();
    if let Err(errors) = validate_product(&fields) {
        return Err(errors.into());
    }
    let name = fields.name;
    let price = fields.price.parse::<f64>().unwrap_or(0.0);
    let category_id = fields.category_id.parse::<u64>().unwrap_or(0);
    let image = fields.image;
    let available = form.available.is_some();
    let unavailable_reason = form
        .unavailable_reason
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let product_id = id;
    db::query!(
        "UPDATE products SET name = {name}, price = {price}, image = {image}, category_id = {category_id}, \
         available = {available}, unavailable_reason = {unavailable_reason} WHERE id = {product_id}"
    )
    .statement()
    .await?;
    Ok(Redirect::to("/admin/products").with("status", "Producto Actualizado correctamente"))
}

#[laravel::input]
#[validate(anyone)]
pub struct ToggleForm {
    available: bool,
    unavailable_reason: Option<String>,
}

pub async fn toggle_availability(
    Params(id): Params<u64>,
    _user: Authenticated<User>,
    form: Valid<ToggleForm>,
) -> laravel::Result<Redirect> {
    let product_id = id;
    let available = form.available;
    let unavailable_reason = if available {
        None
    } else {
        form.unavailable_reason
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    };
    db::query!(
        "UPDATE products SET available = {available}, unavailable_reason = {unavailable_reason} \
         WHERE id = {product_id}"
    )
    .statement()
    .await?;
    Ok(Redirect::to("/admin/products"))
}

pub async fn delete_product(Params(id): Params<u64>, _user: Authenticated<User>) -> laravel::Result<Redirect> {
    let product_id = id;
    let sales = db::query!("SELECT count(*) AS n FROM order_products WHERE product_id = {product_id}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if sales > 0 {
        invalid!(id => "No se puede eliminar un producto con ventas; usa available = false");
    }
    db::query!("DELETE FROM products WHERE id = {product_id}")
        .statement()
        .await?;
    Ok(Redirect::to("/admin/products"))
}

/// Imagen de respaldo para los formularios de admin (proveedor configurable por entorno).
pub async fn current_image(Params(id): Params<u64>) -> laravel::Result<Json<Value>> {
    let product_id = id;
    let image = db::query!("SELECT image FROM products WHERE id = {product_id}")
        .scalar::<String>()
        .await?;
    Ok(Json(json!({ "image": image })))
}
