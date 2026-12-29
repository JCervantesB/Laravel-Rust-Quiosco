use app::models::User;
use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct OrderRow {
    id: u64,
    name: String,
    total: f64,
    status: bool,
    order_ready_at: Option<String>,
    delivered_at: Option<String>,
    ticket_number: String,
    service_day: String,
    payment_id: u64,
}

#[derive(laravel::db::FromRow)]
struct OrderProductRow {
    product_id: u64,
    quantity: i32,
}

#[derive(laravel::db::FromRow)]
struct PaymentStateRow {
    id: u64,
    status: String,
}

async fn start_payment(app: &Application, name: &str, items: &str) -> laravel::Result<String> {
    app.post("/startPayment")
        .form([("name", name), ("items", items), ("method", "TARJETA")])
        .await
        .assert_ok();
    Ok(db::query!("SELECT reference FROM payments ORDER BY id DESC LIMIT 1")
        .scalar::<String>()
        .await?
        .expect("referencia del pago"))
}

#[laravel::test]
async fn pay_now_creates_atomic_pending_order_with_ticket(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let reference = start_payment(&app, "Ana", r#"[{"id":1,"quantity":2},{"id":2,"quantity":1}]"#).await?;

    app.post("/payNow")
        .form([
            ("reference", reference.as_str()),
            ("name", "Ana"),
            ("items", r#"[{"id":1,"quantity":2},{"id":2,"quantity":1}]"#),
            ("total", "1.00"),
        ])
        .await
        .assert_ok()
        .assert_inertia()
        .component("Payment/Ticket");

    let order = db::query!(
        "SELECT id, name, total::double precision AS total, status, \
                order_ready_at::text AS order_ready_at, delivered_at::text AS delivered_at, \
                ticket_number, service_day::text AS service_day, payment_id \
         FROM orders"
    )
    .select_one_as::<OrderRow>()
    .await?
    .expect("orden creada");
    assert_eq!(order.name, "Ana");
    assert_eq!(order.total, 169.7);
    assert!(!order.status);
    assert_eq!(order.order_ready_at, None);
    assert_eq!(order.delivered_at, None);
    assert_eq!(order.ticket_number.len(), 8);
    assert_eq!(&order.ticket_number[5..], "001");
    assert!(
        order.ticket_number.starts_with(
            &db::query!("SELECT to_char(CURRENT_DATE, 'DDMM') AS d")
                .scalar::<String>()
                .await?
                .unwrap()
        )
    );
    assert_eq!(
        order.service_day,
        db::query!("SELECT CURRENT_DATE::text AS d")
            .scalar::<String>()
            .await?
            .unwrap()
    );

    let payment = db::query!("SELECT id, status FROM payments WHERE reference = {reference}")
        .select_one_as::<PaymentStateRow>()
        .await?
        .expect("pago");
    assert_eq!(payment.status, "PAID");
    assert_eq!(payment.id, order.payment_id);

    let order_id = order.id;
    let products =
        db::query!("SELECT product_id, quantity FROM order_products WHERE order_id = {order_id} ORDER BY id")
            .select_as::<OrderProductRow>()
            .await?;
    assert_eq!(products.len(), 2);
    assert_eq!((products[0].product_id, products[0].quantity), (1, 2));
    assert_eq!((products[1].product_id, products[1].quantity), (2, 1));
    Ok(())
}

#[laravel::test]
async fn double_pay_now_does_not_create_a_second_order(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let items = r#"[{"id":1,"quantity":1}]"#;
    let reference = start_payment(&app, "Ana", items).await?;

    for _ in 0..2 {
        app.post("/payNow")
            .form([("reference", reference.as_str()), ("name", "Ana"), ("items", items)])
            .await;
    }

    let orders = db::query!("SELECT count(*) AS n FROM orders").scalar::<i64>().await?;
    assert_eq!(orders, Some(1));
    Ok(())
}

#[laravel::test]
async fn unavailable_product_rolls_back_payment_and_stock(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let admin = User::query()
        .filter(User::email.eq("admin@quiosco.local"))
        .first_or_fail()
        .await?;
    db::query!("UPDATE products SET stock = 10 WHERE id = 1")
        .statement()
        .await?;

    let items = r#"[{"id":1,"quantity":2}]"#;
    let reference = start_payment(&app, "Ana", items).await?;

    app.patch("/admin/products/1/toggle")
        .acting_as(&admin)
        .form([("available", "false")])
        .await
        .assert_redirect_to("/admin/products");

    let response = app
        .post("/payNow")
        .from("/payment")
        .form([("reference", reference.as_str()), ("name", "Ana"), ("items", items)])
        .await;
    response.assert_redirect_back_with_errors(&["items"]);
    let errors = response.session("errors").expect("errores de validación").to_string();
    assert!(errors.contains("ya no está disponible"), "{errors}");

    assert_eq!(
        db::query!("SELECT count(*) AS n FROM orders").scalar::<i64>().await?,
        Some(0)
    );
    assert_eq!(
        db::query!("SELECT count(*) AS n FROM order_products")
            .scalar::<i64>()
            .await?,
        Some(0)
    );
    let payment = db::query!("SELECT status FROM payments WHERE reference = {reference}")
        .scalar::<String>()
        .await?;
    assert_eq!(payment.as_deref(), Some("PENDING"));
    assert_eq!(
        db::query!("SELECT stock FROM products WHERE id = 1")
            .scalar::<i32>()
            .await?,
        Some(10)
    );
    Ok(())
}

#[laravel::test]
async fn empty_name_and_tampered_total_are_rejected(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let items = r#"[{"id":1,"quantity":1}]"#;
    let reference = start_payment(&app, "Ana", items).await?;

    let response = app
        .post("/payNow")
        .from("/payment")
        .form([("reference", reference.as_str()), ("name", ""), ("items", items)])
        .await;
    response.assert_redirect_back_with_errors(&["name"]);
    assert!(
        response
            .session("errors")
            .unwrap()
            .to_string()
            .contains("Tu Nombre es Obligatorio")
    );

    let response = app
        .post("/payNow")
        .from("/payment")
        .form([
            ("reference", reference.as_str()),
            ("name", "Ana"),
            ("items", r#"[{"id":1,"quantity":3}]"#),
        ])
        .await;
    response.assert_redirect_back_with_errors(&["total"]);
    assert!(
        response
            .session("errors")
            .unwrap()
            .to_string()
            .contains("Hay errores en la orden")
    );
    assert_eq!(
        db::query!("SELECT count(*) AS n FROM orders").scalar::<i64>().await?,
        Some(0)
    );
    assert_eq!(
        db::query!("SELECT status FROM payments WHERE reference = {reference}")
            .scalar::<String>()
            .await?
            .as_deref(),
        Some("PENDING")
    );
    Ok(())
}

#[laravel::test]
async fn ticket_collision_retries_next_sequence(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let today = db::query!("SELECT to_char(CURRENT_DATE, 'DDMM') AS d")
        .scalar::<String>()
        .await?
        .unwrap();
    let occupied = format!("{today}-001");

    // Primer pedido del día, creado con su propio pago, ocupa DDMM-001.
    db::query!(
        "INSERT INTO payments (reference, amount, method, status, created_at, paid_at, expires_at) \
         VALUES ('REF-OCUPADO', 10.00, 'TARJETA', 'PAID', now(), now(), now() + interval '15 minutes')"
    )
    .statement()
    .await?;
    let occupied_ref = occupied.clone();
    db::query!(
        "INSERT INTO orders (name, total, date, status, ticket_number, service_day, payment_id) \
         VALUES ('Otro', 10.00, now(), false, {occupied_ref}, CURRENT_DATE, \
                 (SELECT id FROM payments WHERE reference = 'REF-OCUPADO'))"
    )
    .statement()
    .await?;

    let items = r#"[{"id":1,"quantity":1}]"#;
    let reference = start_payment(&app, "Ana", items).await?;
    app.post("/payNow")
        .form([("reference", reference.as_str()), ("name", "Ana"), ("items", items)])
        .await
        .assert_ok()
        .assert_inertia()
        .component("Payment/Ticket");

    let ticket = db::query!("SELECT ticket_number FROM orders WHERE name = 'Ana'")
        .scalar::<String>()
        .await?
        .expect("ticket de Ana");
    assert_eq!(ticket, format!("{today}-002"));
    Ok(())
}

#[laravel::test]
async fn two_orders_same_day_get_distinct_sequences(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let today = db::query!("SELECT to_char(CURRENT_DATE, 'DDMM') AS d")
        .scalar::<String>()
        .await?
        .unwrap();
    let items = r#"[{"id":1,"quantity":1}]"#;

    let first = start_payment(&app, "Ana", items).await?;
    app.post("/payNow")
        .form([("reference", first.as_str()), ("name", "Ana"), ("items", items)])
        .await
        .assert_ok();

    let second = start_payment(&app, "Luis", items).await?;
    app.post("/payNow")
        .form([("reference", second.as_str()), ("name", "Luis"), ("items", items)])
        .await
        .assert_ok();

    let tickets = db::query!("SELECT ticket_number FROM orders ORDER BY id")
        .select_as::<String>()
        .await?;
    assert_eq!(tickets, vec![format!("{today}-001"), format!("{today}-002")]);
    Ok(())
}
