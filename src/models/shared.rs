//! Tipos compartidos de aplicación (`REQ-DATA-08`), independientes del framework.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrderItem {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub quantity: u32,
    pub subtotal: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProductSummary {
    pub id: u64,
    pub name: String,
    pub price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CategorySummary {
    pub id: u64,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProductsWithCategory {
    pub id: u64,
    pub name: String,
    pub price: f64,
    pub image: String,
    pub category: CategorySummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrderProductsWithProduct {
    pub id: u64,
    pub order_id: u64,
    pub product_id: u64,
    pub quantity: u32,
    pub product: ProductSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OrderWithProducts {
    pub id: u64,
    pub name: String,
    pub total: f64,
    pub status: bool,
    pub order_ready_at: Option<String>,
    pub delivered_at: Option<String>,
    pub ticket_number: String,
    pub payment_id: u64,
    pub order_products: Vec<OrderProductsWithProduct>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentMethod {
    #[serde(rename = "TARJETA")]
    Tarjeta,
    #[serde(rename = "EFECTIVO")]
    Efectivo,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PaymentStatus {
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "PAID")]
    Paid,
    #[serde(rename = "FAILED")]
    Failed,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum OrderStatus {
    #[serde(rename = "PENDING")]
    Pending,
    #[serde(rename = "READY")]
    Ready,
    #[serde(rename = "DELIVERED")]
    Delivered,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ticket {
    pub ticket_number: String,
    pub name: String,
    pub total: f64,
    pub method: PaymentMethod,
    pub status: OrderStatus,
}
