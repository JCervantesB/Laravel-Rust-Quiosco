use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::Serialize;
use serde_json::json;

use crate::models::User;

#[derive(laravel::db::FromRow)]
pub(crate) struct OrderRow {
    pub(crate) id: u64,
    pub(crate) ticket_number: String,
    pub(crate) name: String,
    pub(crate) total: f64,
    pub(crate) date: String,
    pub(crate) status: bool,
    pub(crate) order_ready_at: Option<String>,
    pub(crate) delivered_at: Option<String>,
}

#[derive(laravel::db::FromRow)]
pub(crate) struct OrderProductRow {
    id: u64,
    order_id: u64,
    product_id: u64,
    quantity: i32,
    p_name: String,
    p_price: f64,
    p_image: String,
    p_category_id: u64,
    p_available: bool,
    p_unavailable_reason: Option<String>,
    p_stock: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminProduct {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub image: String,
    pub category_id: u64,
    pub available: bool,
    pub unavailable_reason: Option<String>,
    pub stock: Option<i32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminOrderProduct {
    pub id: u64,
    pub order_id: u64,
    pub product_id: u64,
    pub quantity: i32,
    pub product: AdminProduct,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AdminOrder {
    pub id: u64,
    pub ticket_number: String,
    pub name: String,
    pub total: f64,
    pub date: String,
    pub status: bool,
    pub order_ready_at: Option<String>,
    pub delivered_at: Option<String>,
    pub order_products: Vec<AdminOrderProduct>,
}

pub(crate) async fn load_products(order_id: u64) -> laravel::Result<Vec<AdminOrderProduct>> {
    let rows = db::query!(
        "SELECT op.id, op.order_id, op.product_id, op.quantity, \
                p.name AS p_name, p.price::double precision AS p_price, p.image AS p_image, \
                p.category_id AS p_category_id, p.available AS p_available, \
                p.unavailable_reason AS p_unavailable_reason, p.stock AS p_stock \
         FROM order_products op JOIN products p ON p.id = op.product_id \
         WHERE op.order_id = {order_id} ORDER BY op.id"
    )
    .select_as::<OrderProductRow>()
    .await?;

    Ok(rows
        .into_iter()
        .map(|row| AdminOrderProduct {
            id: row.id,
            order_id: row.order_id,
            product_id: row.product_id,
            quantity: row.quantity,
            product: AdminProduct {
                id: row.product_id,
                name: row.p_name,
                price: row.p_price,
                image: row.p_image,
                category_id: row.p_category_id,
                available: row.p_available,
                unavailable_reason: row.p_unavailable_reason,
                stock: row.p_stock,
            },
        })
        .collect())
}

async fn load_orders(only_pending: bool) -> laravel::Result<Vec<AdminOrder>> {
    let rows = if only_pending {
        db::query!(
            "SELECT o.id, o.ticket_number, o.name, o.total::double precision AS total, \
                    o.date::text AS date, o.status, o.order_ready_at::text AS order_ready_at, \
                    o.delivered_at::text AS delivered_at \
             FROM orders o JOIN payments p ON p.id = o.payment_id AND p.status = 'PAID' \
             WHERE o.status = false ORDER BY o.id DESC"
        )
        .select_as::<OrderRow>()
        .await?
    } else {
        db::query!(
            "SELECT o.id, o.ticket_number, o.name, o.total::double precision AS total, \
                    o.date::text AS date, o.status, o.order_ready_at::text AS order_ready_at, \
                    o.delivered_at::text AS delivered_at \
             FROM orders o JOIN payments p ON p.id = o.payment_id AND p.status = 'PAID' \
             ORDER BY o.id DESC"
        )
        .select_as::<OrderRow>()
        .await?
    };

    let mut orders = Vec::with_capacity(rows.len());
    for row in rows {
        orders.push(AdminOrder {
            id: row.id,
            ticket_number: row.ticket_number,
            name: row.name,
            total: row.total,
            date: row.date,
            status: row.status,
            order_ready_at: row.order_ready_at,
            delivered_at: row.delivered_at,
            order_products: load_products(row.id).await?,
        });
    }
    Ok(orders)
}

pub async fn show_orders(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/Orders",
        props! {
            "userName" => user.name.clone(),
            "userRole" => user.role.clone(),
            "orders" => load_orders(true).await?,
        },
    ))
}

pub async fn orders_api(_user: Authenticated<User>) -> laravel::Result<Response> {
    let orders = load_orders(true).await?;
    Ok(Json(json!(orders)).with_header("cache-control", "no-store"))
}

#[laravel::input]
#[validate(anyone)]
pub struct CompleteOrderForm {
    order_id: Option<String>,
}

pub async fn complete_order(_user: Authenticated<User>, form: Valid<CompleteOrderForm>) -> laravel::Result<Redirect> {
    let raw = form.order_id.as_deref().unwrap_or("");
    let Ok(order_id) = raw.parse::<u64>() else {
        return Err(InvalidInput::new().with("order_id", "Hay errores").into());
    };
    if order_id == 0 {
        return Err(InvalidInput::new().with("order_id", "Hay errores").into());
    }

    db::query!(
        "UPDATE orders SET status = true, order_ready_at = now() \
         WHERE id = {order_id} AND status = false"
    )
    .statement()
    .await?;

    Ok(Redirect::to("/admin/orders"))
}

pub async fn deliver_order(_user: Authenticated<User>, form: Valid<CompleteOrderForm>) -> laravel::Result<Redirect> {
    let raw = form.order_id.as_deref().unwrap_or("");
    let Ok(order_id) = raw.parse::<u64>() else {
        return Err(InvalidInput::new().with("order_id", "Hay errores").into());
    };
    if order_id == 0 {
        return Err(InvalidInput::new().with("order_id", "Hay errores").into());
    }

    db::query!(
        "UPDATE orders SET delivered_at = now() \
         WHERE id = {order_id} AND status = true AND delivered_at IS NULL"
    )
    .statement()
    .await?;

    Ok(Redirect::to("/admin/orders/history"))
}

pub async fn show_history(user: Authenticated<User>) -> laravel::Result<Page> {
    Ok(inertia::render(
        "Admin/OrdersHistory",
        props! {
            "userName" => user.name.clone(),
            "userRole" => user.role.clone(),
            "orders" => load_orders(false).await?,
        },
    ))
}
