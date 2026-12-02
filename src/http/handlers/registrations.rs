use laravel::auth::Auth;
use laravel::container::Inject;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use spatie_suspicious_login::SuspiciousLogin;

use crate::actions::audit;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Registration {
    #[validate(required, max_length = 255)]
    pub name: String,
    #[validate(required, email, max_length = 255)]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn create() -> Page {
    inertia::render("auth/Register", props! {})
}

pub async fn store(
    auth: Auth<User>,
    monitor: Inject<SuspiciousLogin>,
    form: ValidRequest<Registration>,
) -> laravel::Result<Redirect> {
    let email = form.email.to_lowercase();

    if User::first_where(User::email.eq(&email)).await?.is_some() {
        invalid!(email => "The email has already been taken.");
    }

    let user = create!(User {
        name: &form.name,
        email: &email,
        password: &form.password,
    })
    .await?;

    monitor.login(&auth, form.request(), &user, false).await?;
    audit::logged_in(&user, form.request().ip()).await?;

    Ok(redirect!(dashboard::show))
}
