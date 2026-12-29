use laravel::model::model;
use laravel::numeric::Decimal;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub price: Decimal,
    pub image: String,
    pub category_id: u64,
    pub available: bool,
    pub unavailable_reason: Option<String>,
    pub stock: Option<i32>,
}
