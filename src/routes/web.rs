use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, welcome};
use crate::http::middleware::{Role, active_user, ensure_role};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);

    route.middleware(Authenticate).group(|route| {
        route.middleware(active_user).group(|route| {
            route.post("/logout", auth::logout);

            route.get("/admin", admin::show_orders);
            route.get("/admin/orders", admin::show_orders);
            route.get("/admin/orders/api", admin::orders_api);

            route
                .get("/admin/products", admin::admin_stub)
                .middleware(ensure_role(Role::Admin));
            route
                .get("/admin/categories", admin::admin_stub)
                .middleware(ensure_role(Role::Admin));
            route
                .get("/admin/users", admin::show_users)
                .middleware(ensure_role(Role::Admin));
            route
                .post("/admin/users", admin::create_user)
                .middleware(ensure_role(Role::Admin));
            route
                .patch("/admin/users/{id}", admin::update_user)
                .middleware(ensure_role(Role::Admin));
        });
    });

    route.fallback(async || laravel::abort(404));
}
