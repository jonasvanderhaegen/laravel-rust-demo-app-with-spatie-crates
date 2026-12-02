use laravel::auth::Authenticated;
use laravel::container::Inject;
use laravel::http::UploadedFile;
use laravel::prelude::*;
use laravel::validation::invalid;
use spatie_medialibrary::{Error, HasMedia, MediaLibrary};

use crate::models::{Post, PostPolicy, User};

#[laravel::input]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct CoverUpload {
    #[validate(required, image, max_kilobytes = 10240)]
    pub cover: UploadedFile,
}

pub async fn store(
    post: Post,
    library: Inject<MediaLibrary>,
    Valid(form): Valid<CoverUpload>,
) -> laravel::Result<Redirect> {
    let added = match library.add_media_from_upload(&post.media_owner()?, &form.cover) {
        Ok(adder) => adder.using_name("Cover").to_media_collection(Post::COVER, None).await,
        Err(error) => Err(error),
    };

    match added {
        Ok(_) => Ok(Redirect::back().with("status", "Cover updated.")),
        Err(error @ (Error::Rejected(_) | Error::Invalid(_) | Error::TooBig { .. } | Error::Image(_))) => {
            invalid!(cover => error.to_string())
        }
        Err(error) => Err(error.into()),
    }
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    post: Post,
    library: Inject<MediaLibrary>,
) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::update, &post).await?;

    library
        .clear_media_collection(&post.media_owner()?, Post::COVER)
        .await?;

    Ok(Redirect::back().with("status", "Cover removed."))
}
