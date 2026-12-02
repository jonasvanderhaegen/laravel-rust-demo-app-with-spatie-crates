use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::avatars::{self, AvatarError};
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AvatarUpload {
    #[validate(required, image, max_kilobytes = 5120)]
    pub avatar: UploadedFile,
}

pub async fn store(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<AvatarUpload>,
) -> laravel::Result<Redirect> {
    let source = form.avatar.bytes().await?;

    match avatars::replace(&mut user, source).await {
        Ok(()) => Ok(Redirect::back().with("status", "Avatar updated.")),
        Err(AvatarError::Storage(error)) => Err(error),
        Err(error) => invalid!(avatar => error.to_string()),
    }
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    avatars::remove(&mut user).await?;

    Ok(Redirect::back().with("status", "Avatar removed."))
}
