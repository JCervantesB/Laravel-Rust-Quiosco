use laravel::config;
use laravel::db;
use laravel::http::IntoResponse;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

use crate::config::payments::Payments;

#[derive(Clone, Serialize, Deserialize)]
pub struct PaymentLine {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub quantity: u32,
    pub subtotal: f64,
}

#[derive(laravel::db::FromRow, Deserialize)]
struct PaymentRow {
    reference: String,
    amount: f64,
    method: String,
    status: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct PaymentView {
    pub reference: String,
    pub name: String,
    pub items: Vec<PaymentLine>,
    pub total: f64,
    pub method: String,
    pub status: String,
    pub failed: bool,
}

#[derive(Deserialize)]
struct CartLineInput {
    id: u64,
    quantity: u32,
}

#[laravel::input]
#[validate(anyone)]
pub struct StartPaymentForm {
    name: Option<String>,
    items: Option<String>,
    method: Option<String>,
    // Se recibe pero se ignora deliberadamente: el total se recalcula en servidor.
    total: Option<String>,
}

pub async fn show_payment() -> laravel::Result<Response> {
    let row = db::query!(
        "SELECT reference, amount::double precision AS amount, method, status \
         FROM payments ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<PaymentRow>()
    .await?;
    let Some(row) = row else {
        return Ok(Redirect::to("/order/cafe").into_response());
    };
    let view = PaymentView {
        reference: row.reference,
        name: "Cliente".to_string(),
        items: Vec::new(),
        total: row.amount,
        method: row.method,
        failed: row.status == "FAILED",
        status: row.status,
    };
    Ok(inertia::render("Payment/Show", props! { "payment" => view }).into_response())
}

pub async fn start_payment(form: Valid<StartPaymentForm>) -> laravel::Result<Response> {
    let mut errors = InvalidInput::new();
    let name = form.name.as_deref().unwrap_or("").trim();
    if name.is_empty() {
        errors.add("name", "Tu Nombre es Obligatorio");
    }
    let parsed_items: Vec<CartLineInput> = form
        .items
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_default();
    if parsed_items.is_empty() {
        errors.add("items", "Hay errores en la orden");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let mut lines: Vec<PaymentLine> = Vec::new();
    for item in &parsed_items {
        if item.quantity == 0 {
            errors.add("items", "Hay errores en la orden");
            break;
        }
        let product_id = item.id;
        let row = db::query!("SELECT name, price::double precision AS price FROM products WHERE id = {product_id}")
            .select_one_as::<ProductPriceRow>()
            .await?;
        match row {
            Some(product) => {
                let quantity = item.quantity as f64;
                lines.push(PaymentLine {
                    id: item.id,
                    name: product.name,
                    price: product.price,
                    quantity: item.quantity,
                    subtotal: product.price * quantity,
                });
            }
            None => {
                errors.add("items", "Hay errores en la orden");
                break;
            }
        }
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let total: f64 = lines.iter().map(|line| line.subtotal).sum();
    let method = match form.method.as_deref() {
        Some("EFECTIVO") => "EFECTIVO",
        _ => "TARJETA",
    };
    let payments_config = config().section::<Payments>().clone();
    let failed = payments_config.simulate == "fail";
    let status = if failed { "FAILED" } else { "PENDING" };
    let reference = laravel::str::ulid().to_string();

    db::query!(
        "INSERT INTO payments (reference, amount, method, status, created_at, expires_at) \
         VALUES ({reference}, {total}, {method}, {status}, now(), now() + interval '15 minutes')"
    )
    .statement()
    .await?;

    let view = PaymentView {
        reference,
        name: name.to_string(),
        items: lines,
        total,
        method: method.to_string(),
        status: status.to_string(),
        failed,
    };
    Ok(inertia::render("Payment/Show", props! { "payment" => view }).into_response())
}

#[derive(laravel::db::FromRow)]
struct ProductPriceRow {
    name: String,
    price: f64,
}
