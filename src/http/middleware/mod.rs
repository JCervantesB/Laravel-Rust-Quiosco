mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

pub use handle_inertia_requests::HandleInertiaRequests;

#[derive(Clone, Copy, PartialEq)]
pub enum Role {
    Admin,
    Cocina,
}

/// Rechaza sesiones de usuarios desactivados (REQ-AUTH-06).
#[middleware]
pub async fn active_user(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;
    laravel::abort_unless(user.is_some_and(|user| user.active), 401)?;
    Ok(next.run(request).await)
}

/// Exige un rol concreto dentro del grupo `/admin/*` (REQ-AUTH-04).
#[middleware]
pub async fn ensure_role(auth: Auth<User>, request: Request, next: Next, role: Role) -> laravel::Result<Response> {
    let user = auth.user().await?;
    let allowed = match role {
        Role::Admin => user.is_some_and(|user| user.role == "ADMIN"),
        Role::Cocina => user.is_some_and(|user| user.role == "ADMIN" || user.role == "COCINA"),
    };
    laravel::abort_unless(allowed, 403)?;
    Ok(next.run(request).await)
}
