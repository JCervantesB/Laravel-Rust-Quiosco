use std::fmt;

use laravel::db;
use laravel::http::IntoResponse;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct TicketView {
    pub ticket_number: String,
    pub name: String,
    pub total: f64,
    pub method: String,
    pub status: String,
}

#[derive(Clone, Deserialize)]
struct CartLineInput {
    id: u64,
    quantity: u32,
}

#[laravel::input]
#[validate(anyone)]
pub struct PayNowForm {
    reference: Option<String>,
    name: Option<String>,
    items: Option<String>,
    // Se recibe pero se ignora: el total se recalcula en servidor.
    total: Option<String>,
}

#[derive(laravel::db::FromRow)]
struct PaidPaymentRow {
    id: u64,
    amount: f64,
    method: String,
}

#[derive(laravel::db::FromRow)]
struct ProductCheckRow {
    name: String,
    price: f64,
    available: bool,
    stock: Option<i32>,
    category_active: bool,
}

/// Señal interna para reintentar la transacción con el siguiente consecutivo diario.
#[derive(Debug)]
struct TicketCollision;

impl fmt::Display for TicketCollision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("colisión de ticketNumber")
    }
}

impl std::error::Error for TicketCollision {}

pub async fn pay_now(form: Valid<PayNowForm>) -> laravel::Result<Response> {
    let mut errors = InvalidInput::new();
    let reference = form.reference.as_deref().unwrap_or("").trim();
    let name = form.name.as_deref().unwrap_or("").trim();
    if name.is_empty() {
        errors.add("name", "Tu Nombre es Obligatorio");
    }
    let lines: Vec<CartLineInput> = form
        .items
        .as_deref()
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_default();
    if lines.is_empty() || reference.is_empty() {
        errors.add("total", "Hay errores en la orden");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    for attempt in 0..8_u32 {
        let reference = reference.to_string();
        let name = name.to_string();
        let lines = lines.clone();
        let outcome = db::transaction(async |tx| -> laravel::Result<TicketView> {
            let payment = db::query!(
                tx,
                "UPDATE payments SET status = 'PAID', paid_at = now() \
                 WHERE reference = {reference} AND status = 'PENDING' AND expires_at > now() \
                 RETURNING id, amount::double precision AS amount, method"
            )
            .select_one_as::<PaidPaymentRow>()
            .await?;
            let Some(payment) = payment else {
                return Err(InvalidInput::new()
                    .with("reference", "Pago no disponible o ya utilizado")
                    .into());
            };

            let mut checked: Vec<(u64, u32)> = Vec::new();
            let mut total = 0.0_f64;
            for line in &lines {
                if line.quantity == 0 {
                    return Err(InvalidInput::new().with("total", "Hay errores en la orden").into());
                }
                let product_id = line.id;
                let row = db::query!(
                    tx,
                    "SELECT p.name, p.price::double precision AS price, p.available, p.stock, \
                            c.active AS category_active \
                     FROM products p JOIN categories c ON c.id = p.category_id \
                     WHERE p.id = {product_id}"
                )
                .select_one_as::<ProductCheckRow>()
                .await?;
                match row {
                    Some(row) if row.available && row.category_active => {
                        if let Some(stock) = row.stock
                            && stock < line.quantity as i32
                        {
                            return Err(InvalidInput::new()
                                .with("items", format!("El producto {} ya no está disponible", row.name))
                                .into());
                        }
                        total += row.price * line.quantity as f64;
                        checked.push((line.id, line.quantity));
                    }
                    other => {
                        let product_name = other.map(|r| r.name).unwrap_or_else(|| "Desconocido".to_string());
                        return Err(InvalidInput::new()
                            .with("items", format!("El producto {product_name} ya no está disponible"))
                            .into());
                    }
                }
            }

            if (total - payment.amount).abs() > 0.01 {
                return Err(InvalidInput::new().with("total", "Hay errores en la orden").into());
            }

            let ddmm = db::query!(tx, "SELECT to_char(CURRENT_DATE, 'DDMM') AS ddmm")
                .scalar::<String>()
                .await?
                .unwrap_or_else(|| "0101".to_string());
            let last = db::query!(
                tx,
                "SELECT ticket_number FROM orders WHERE service_day = CURRENT_DATE \
                 ORDER BY ticket_number DESC LIMIT 1"
            )
            .scalar::<String>()
            .await?;
            let previous = last
                .and_then(|number| number.split('-').nth(1).and_then(|seq| seq.parse::<u32>().ok()))
                .unwrap_or(0);
            let ticket_number = format!("{ddmm}-{:03}", previous + 1 + attempt);

            let payment_id = payment.id;
            let order_id = match db::query!(
                tx,
                "INSERT INTO orders (name, total, date, status, order_ready_at, delivered_at, \
                 ticket_number, service_day, payment_id) \
                 VALUES ({name}, {total}, now(), false, null, null, {ticket_number}, CURRENT_DATE, {payment_id}) \
                 RETURNING id"
            )
            .insert_returning_id()
            .await
            {
                Ok(id) => id.expect("id de la orden recién insertada"),
                Err(error) if db::is_unique_violation(&error) => return Err(TicketCollision.into()),
                Err(error) => return Err(error),
            };

            for (product_id, quantity) in &checked {
                let quantity = *quantity as i64;
                db::query!(
                    tx,
                    "INSERT INTO order_products (order_id, product_id, quantity) \
                     VALUES ({order_id}, {product_id}, {quantity})"
                )
                .statement()
                .await?;
                db::query!(
                    tx,
                    "UPDATE products SET stock = stock - {quantity} \
                     WHERE id = {product_id} AND stock IS NOT NULL"
                )
                .statement()
                .await?;
            }

            Ok(TicketView {
                ticket_number,
                name,
                total,
                method: payment.method,
                status: "PENDING".to_string(),
            })
        })
        .await;

        match outcome {
            Ok(ticket) => {
                return Ok(inertia::render("Payment/Ticket", props! { "ticket" => ticket }).into_response());
            }
            Err(error) if error.is::<TicketCollision>() => continue,
            Err(error) => return Err(error),
        }
    }

    Err(InvalidInput::new()
        .with("ticketNumber", "No se pudo asignar un ticket, reintenta")
        .into())
}
