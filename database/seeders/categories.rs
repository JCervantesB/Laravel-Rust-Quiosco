use laravel::db::seeder;
use laravel::model::create;

use crate::models::Category;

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
    for (name, slug, icon, sort_order) in INITIAL {
        Category::first_or_create(
            Category::slug.eq(slug),
            create!(Category {
                name,
                slug,
                icon: Some(icon),
                active: true,
                sort_order,
            }),
        )
        .await?;
    }
    Ok(())
}
