use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn category_slug_is_unique(_app: Application) {
    db::query!("INSERT INTO categories (name, slug, active, sort_order) VALUES ('Cafe', 'cafe', true, 1)")
        .statement()
        .await
        .expect("primera categoria válida");

    let second = db::query!("INSERT INTO categories (name, slug, active, sort_order) VALUES ('Otro', 'cafe', true, 2)")
        .statement()
        .await;

    assert!(
        db::is_unique_violation(&second.unwrap_err()),
        "slug duplicado debe fallar"
    );
}

#[laravel::test]
async fn user_email_is_unique(_app: Application) {
    db::query!(
        "INSERT INTO users (name, email, password_hash, role, active, created_at, updated_at) VALUES ('Ana', 'ana@quiosco.local', 'hash', 'COCINA', true, now(), now())"
    )
    .statement()
    .await
    .expect("primer usuario válido");

    let second = db::query!(
        "INSERT INTO users (name, email, password_hash, role, active, created_at, updated_at) VALUES ('Otra', 'ana@quiosco.local', 'hash', 'ADMIN', true, now(), now())"
    )
    .statement()
    .await;

    assert!(
        db::is_unique_violation(&second.unwrap_err()),
        "correo duplicado debe fallar"
    );
}

#[laravel::test]
async fn order_requires_payment(_app: Application) {
    let without_payment = db::query!(
        "INSERT INTO orders (name, total, status, ticket_number, service_day) VALUES ('Ana', 10.00, false, '1512-001', '2026-12-15')"
    )
    .statement()
    .await;

    assert!(without_payment.is_err(), "orden sin payment_id debe fallar");
}

#[laravel::test]
async fn ticket_number_is_unique_per_service_day(_app: Application) {
    db::query!(
        "INSERT INTO payments (reference, amount, method, status, expires_at) VALUES ('ref-1', 10.00, 'EFECTIVO', 'PAID', now() + interval '1 hour')"
    )
    .statement()
    .await
    .expect("pago válido");
    db::query!(
        "INSERT INTO payments (reference, amount, method, status, expires_at) VALUES ('ref-2', 10.00, 'EFECTIVO', 'PAID', now() + interval '1 hour')"
    )
    .statement()
    .await
    .expect("segundo pago válido");

    db::query!(
        "INSERT INTO orders (name, total, status, ticket_number, service_day, payment_id) VALUES ('Ana', 10.00, false, '1512-001', '2026-12-15', (SELECT id FROM payments WHERE reference = 'ref-1'))"
    )
    .statement()
    .await
    .expect("primera orden válida");

    let collision = db::query!(
        "INSERT INTO orders (name, total, status, ticket_number, service_day, payment_id) VALUES ('Luis', 10.00, false, '1512-001', '2026-12-15', (SELECT id FROM payments WHERE reference = 'ref-2'))"
    )
    .statement()
    .await;

    assert!(
        db::is_unique_violation(&collision.unwrap_err()),
        "ticket duplicado en el mismo día debe fallar"
    );
}
