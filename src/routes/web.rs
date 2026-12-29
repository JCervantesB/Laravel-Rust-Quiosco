use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, categories, delivery, kitchen, orders, payment, products};
use crate::http::middleware::{Role, active_user, ensure_role};

pub fn routes(route: &mut Router) {
    route.get("/", async || Redirect::to("/order/cafe"));
    route.get("/login", auth::show_login);
    route.post("/login", auth::login);
    route.get("/order/{slug}", categories::show_order_category);
    route.get("/payment", payment::show_payment);
    route.post("/startPayment", payment::start_payment);
    route.post("/payNow", orders::pay_now);
    route.get("/orders", delivery::show_ready_orders);
    route.get("/orders/api", delivery::ready_orders_api);

    route.middleware(Authenticate).group(|route| {
        route.middleware(active_user).group(|route| {
            route.post("/logout", auth::logout);

            route.get("/admin", kitchen::show_orders);
            route.get("/admin/orders", kitchen::show_orders);
            route.get("/admin/orders/api", kitchen::orders_api);
            route.get("/admin/orders/history", kitchen::show_history);
            route.post("/admin/orders/complete", kitchen::complete_order);
            route.post("/admin/orders/deliver", kitchen::deliver_order);

            route
                .get("/admin/products", products::index_admin)
                .middleware(ensure_role(Role::Admin));
            route
                .get("/admin/products/search", products::search_admin)
                .middleware(ensure_role(Role::Admin));
            route
                .get("/admin/products/new", products::show_new)
                .middleware(ensure_role(Role::Admin));
            route
                .post("/admin/products", products::create_product)
                .middleware(ensure_role(Role::Admin));
            route
                .get("/admin/products/{id}/edit", products::show_edit)
                .middleware(ensure_role(Role::Admin));
            route
                .patch("/admin/products/{id}", products::update_product)
                .middleware(ensure_role(Role::Admin));
            route
                .patch("/admin/products/{id}/toggle", products::toggle_availability)
                .middleware(ensure_role(Role::Admin));
            route
                .delete("/admin/products/{id}", products::delete_product)
                .middleware(ensure_role(Role::Admin));

            route
                .get("/admin/categories", categories::index_admin)
                .middleware(ensure_role(Role::Admin));
            route
                .post("/admin/categories", categories::create_category)
                .middleware(ensure_role(Role::Admin));
            route
                .patch("/admin/categories/{id}", categories::update_category)
                .middleware(ensure_role(Role::Admin));
            route
                .patch("/admin/categories/{id}/toggle", categories::toggle_category)
                .middleware(ensure_role(Role::Admin));
            route
                .delete("/admin/categories/{id}", categories::delete_category)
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
