use laravel::auth::Auth;
use laravel::container::Inject;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use spatie_suspicious_login::SuspiciousLogin;

use crate::actions::audit;
use crate::http::handlers::{dashboard, welcome};
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("auth/Login", props! {})
}

pub async fn store(
    auth: Auth<User>,
    monitor: Inject<SuspiciousLogin>,
    login: ValidRequest<Login>,
) -> laravel::Result<Redirect> {
    let email = login.email.to_lowercase();
    let limit = Limit::per_minute(5);
    let key = format!("login:{email}|{}", login.request().ip());

    rate_limit::check(&key, limit).await??;

    let attempt = monitor
        .attempt(&auth, login.request(), &email, &login.password, login.remember)
        .await;
    let user = match attempt {
        Ok(user) => user,
        Err(error) => {
            rate_limit::hit(&key, limit).await?;
            return Err(error);
        }
    };

    rate_limit::clear(&key).await?;
    audit::logged_in(&user, login.request().ip()).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    let user = auth.user().await?;

    auth.logout().await?;
    inertia.clear_history();

    if let Some(user) = user {
        audit::logged_out(&user).await?;
    }

    Ok(redirect!(welcome::show))
}
