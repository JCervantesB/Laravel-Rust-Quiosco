use laravel::model::model;

#[model]
pub struct Category {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub active: bool,
    pub sort_order: i32,
}
