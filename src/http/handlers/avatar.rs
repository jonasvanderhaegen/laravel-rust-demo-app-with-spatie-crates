use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::actions::avatars;
use crate::jobs::ProcessAvatar;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct AvatarUpload {
    #[validate(required, image, max_kilobytes = 5120)]
    pub avatar: UploadedFile,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<AvatarUpload>,
) -> laravel::Result<Redirect> {
    if let Err(error) = avatars::check(&form.avatar.bytes().await?) {
        invalid!(avatar => error.to_string());
    }

    let upload = form.avatar.store(avatars::UPLOADS).disk("local").await?;
    ProcessAvatar { user, upload }.dispatch().await?;

    Ok(Redirect::back().with("status", "Avatar uploaded."))
}

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    avatars::remove(&mut user).await?;

    Ok(Redirect::back().with("status", "Avatar removed."))
}
