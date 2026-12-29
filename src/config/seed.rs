use laravel::config::Section;

/// Contraseñas de las cuentas de personal sembradas (`REQ-AUTH-07`).
#[derive(Clone, Section)]
pub struct Seed {
    #[env("SEED_ADMIN_PASSWORD", default = "admin123456")]
    pub admin_password: String,
    #[env("SEED_COCINA_PASSWORD", default = "cocina123456")]
    pub cocina_password: String,
}
