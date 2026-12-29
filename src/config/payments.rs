use laravel::config::Section;

/// Modo de pago simulado y resultado determinista para pruebas (`REQ-PAYMENT-02`, `REQ-PAYMENT-04`).
#[derive(Clone, Section)]
pub struct Payments {
    #[env("PAYMENT_MODE", default = "sandbox")]
    pub mode: String,
    #[env("PAYMENT_SIMULATE", default = "")]
    pub simulate: String,
}
