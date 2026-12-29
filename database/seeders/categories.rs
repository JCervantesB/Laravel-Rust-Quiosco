use laravel::db;
use laravel::db::seeder;

const INITIAL: [(&str, &str, &str, i32); 6] = [
    ("Café", "cafe", "/icon_cafe.svg", 1),
    ("Hamburguesas", "hamburguesa", "/icon_hamburguesa.svg", 2),
    ("Pizzas", "pizza", "/icon_pizza.svg", 3),
    ("Donas", "dona", "/icon_dona.svg", 4),
    ("Pasteles", "pastel", "/icon_pastel.svg", 5),
    ("Galletas", "galletas", "/icon_galletas.svg", 6),
];

#[seeder(without_events)]
pub async fn categories() -> laravel::Result<()> {
    for (id, (name, slug, icon, sort_order)) in INITIAL.iter().enumerate() {
        let id = (id + 1) as i64;
        let (name, slug, icon, sort_order) = (*name, *slug, *icon, *sort_order);
        db::query!(
            "INSERT INTO categories (id, name, slug, icon, active, sort_order) \
             VALUES ({id}, {name}, {slug}, {icon}, true, {sort_order}) \
             ON CONFLICT (slug) DO NOTHING"
        )
        .statement()
        .await?;
    }
    db::query!("SELECT setval(pg_get_serial_sequence('categories', 'id'), (SELECT max(id) FROM categories))")
        .statement()
        .await?;
    Ok(())
}
