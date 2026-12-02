use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy};

#[laravel::input]
#[validate(authorize(PostPolicy::publish))]
pub struct Publication {
    /// When to publish; now when absent or already passed.
    #[serde(default)]
    pub publish_at: Option<Timestamp>,
}

pub async fn update(mut post: Post, Valid(form): Valid<Publication>) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();
    let publish_at = form.publish_at.filter(|at| *at > now).unwrap_or(now);

    post.update().published_at(publish_at).await?;

    let status = if publish_at > now {
        "Post scheduled."
    } else {
        "Post published."
    };
    Ok(Redirect::back().with("status", status))
}

pub async fn destroy(mut post: Post, Valid(_): Valid<Publication>) -> laravel::Result<Redirect> {
    post.update().published_at(None::<Timestamp>).await?;

    Ok(Redirect::back().with("status", "Post unpublished."))
}
