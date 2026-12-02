use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileUpdate {
    #[validate(required, max_length = 255)]
    pub name: String,
    #[validate(required, email, max_length = 255)]
    pub email: String,
}

pub async fn edit(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render("settings/Profile", props! { name => user.name, email => user.email })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ProfileUpdate>,
) -> laravel::Result<Redirect> {
    let email = form.email.to_lowercase();

    if email != user.email && User::first_where(User::email.eq(&email)).await?.is_some() {
        invalid!(email => "The email has already been taken.");
    }

    update!(user {
        name: &form.name,
        email: &email,
    })
    .await?;

    Ok(Redirect::back().with("status", "Profile updated."))
}
