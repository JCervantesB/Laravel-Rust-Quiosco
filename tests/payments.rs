use app::seeders;
use laravel::db;
use laravel::testing::prelude::*;

#[derive(laravel::db::FromRow)]
struct PaymentRow {
    reference: String,
    amount: f64,
    method: String,
    status: String,
}

#[laravel::test]
async fn start_payment_recalculates_total_and_creates_pending(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let items = r#"[{"id":1,"quantity":2}]"#;

    app.post("/startPayment")
        .form([
            ("name", "Ana"),
            ("items", items),
            ("total", "1.00"),
            ("method", "TARJETA"),
        ])
        .await
        .assert_ok()
        .assert_inertia()
        .component("Payment/Show");

    let payment = db::query!(
        "SELECT reference, amount::double precision AS amount, method, status \
         FROM payments ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<PaymentRow>()
    .await?
    .expect("pago creado");
    assert_eq!(payment.amount, 119.8);
    assert_eq!(payment.method, "TARJETA");
    assert_eq!(payment.status, "PENDING");
    assert_eq!(payment.reference.len(), 26);

    let orders = db::query!("SELECT count(*) AS n FROM orders").scalar::<i64>().await?;
    assert_eq!(orders, Some(0));
    Ok(())
}

#[laravel::test(app = app::testing::app_with_payment_fail)]
async fn simulated_failure_creates_failed_payment_and_no_order(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let items = r#"[{"id":1,"quantity":1}]"#;

    app.post("/startPayment")
        .form([("name", "Ana"), ("items", items), ("method", "EFECTIVO")])
        .await
        .assert_ok()
        .assert_inertia()
        .component("Payment/Show");

    let payment = db::query!(
        "SELECT reference, amount::double precision AS amount, method, status \
         FROM payments ORDER BY id DESC LIMIT 1"
    )
    .select_one_as::<PaymentRow>()
    .await?
    .expect("pago creado");
    assert_eq!(payment.status, "FAILED");
    assert_eq!(payment.method, "EFECTIVO");
    assert_eq!(payment.amount, 59.9);

    let orders = db::query!("SELECT count(*) AS n FROM orders").scalar::<i64>().await?;
    assert_eq!(orders, Some(0));
    Ok(())
}

#[laravel::test]
async fn name_is_required_and_payment_page_without_intent_redirects(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;
    let response = app
        .post("/startPayment")
        .form([("name", ""), ("items", r#"[{"id":1,"quantity":1}]"#)])
        .await;
    response.assert_session_has("errors.default.name", json!(["Tu Nombre es Obligatorio"]));

    app.get("/payment").await.assert_redirect_to("/order/cafe");
    Ok(())
}
