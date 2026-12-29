use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/Login", props! {})
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginForm {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

pub async fn login(auth: Auth<User>, form: Valid<LoginForm>) -> laravel::Result<Redirect> {
    let Some(user) = auth.validate(&form.email, &form.password).await? else {
        invalid!(email => "Credenciales inválidas");
    };

    if !user.active {
        invalid!(email => "Credenciales inválidas");
    }

    auth.login(&user).await?;
    Ok(Redirect::to("/admin/orders"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(Redirect::to("/login"))
}
