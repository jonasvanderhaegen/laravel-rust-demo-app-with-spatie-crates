use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Post, PostPolicy};

#[laravel::input]
#[validate(authorize(PostPolicy::publish, route("post")))]
pub struct Publication {
    // Absent or already passed means now, or the original date for a post that is
    // already live, so republishing keeps it...
    #[serde(default)]
    pub publish_at: Option<Timestamp>,
}

pub async fn update(mut post: Post, Valid(form): Valid<Publication>) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();
    let live_since = post.published_at.filter(|at| *at <= now);
    let publish_at = form.publish_at.filter(|at| *at > now).or(live_since).unwrap_or(now);

    if post.published_at != Some(publish_at) {
        update!(post {
            published_at: publish_at
        })
        .await?;
    }

    let status = if publish_at > now {
        "Post scheduled."
    } else {
        "Post published."
    };
    Ok(Redirect::back().with("status", status))
}

pub async fn destroy(mut post: Post, Valid(_): Valid<Publication>) -> laravel::Result<Redirect> {
    update!(post {
        published_at: None::<Timestamp>
    })
    .await?;

    Ok(Redirect::back().with("status", "Post unpublished."))
}
