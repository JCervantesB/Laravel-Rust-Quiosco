use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use super::kitchen::{AdminOrder, OrderRow, load_products};

async fn ready_orders() -> laravel::Result<Vec<AdminOrder>> {
    let rows = db::query!(
        "SELECT o.id, o.ticket_number, o.name, o.total::double precision AS total, \
                o.date::text AS date, o.status, o.order_ready_at::text AS order_ready_at, \
                o.delivered_at::text AS delivered_at \
         FROM orders o JOIN payments p ON p.id = o.payment_id AND p.status = 'PAID' \
         WHERE o.status = true AND o.delivered_at IS NULL \
         ORDER BY o.order_ready_at DESC LIMIT 5"
    )
    .select_as::<OrderRow>()
    .await?;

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

pub async fn show_ready_orders() -> laravel::Result<Page> {
    Ok(inertia::render(
        "Orders/Ready",
        props! {
            "orders" => ready_orders().await?,
        },
    ))
}

pub async fn ready_orders_api() -> laravel::Result<Response> {
    Ok(Json(json!(ready_orders().await?)).with_header("cache-control", "no-store"))
}
