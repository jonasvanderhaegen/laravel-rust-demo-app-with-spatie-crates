use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::audit;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordUpdate {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn edit() -> Page {
    inertia::render("settings/Password", props! {})
}

pub async fn update(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PasswordUpdate>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;
    audit::password_changed(&user).await?;

    Ok(Redirect::back().with("status", "Password updated."))
}
