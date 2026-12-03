use laravel::container::Inject;
use laravel::http::Request;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use spatie_medialibrary::MediaLibrary;
use spatie_query_builder::{QueryBuilder, QueryBuilderRequest};

use crate::models::{Post, PostSummary};
use crate::support::locales;

#[laravel::query]
pub struct PostsQuery {
    pub locale: Option<String>,
}

pub async fn index(
    Query(query): Query<PostsQuery>,
    library: Inject<MediaLibrary>,
    request: Request,
) -> laravel::Result<Json<Paginator<PostSummary>>> {
    let locale = locales::resolve(query.locale.as_deref());
    let request = QueryBuilderRequest::from_request(&request).map_err(|error| laravel::Error::new(400, error))?;

    let posts = QueryBuilder::new(Post::published(), request)
        .allowed_filters([Post::title_filter("title"), Post::tag_filter("tag")?])
        .allowed_sorts(["published_at"])
        .default_sort("-published_at")
        .build()
        .map_err(|error| laravel::Error::new(400, error))?
        .order_by(Post::id.desc())
        .paginate(15)
        .await?
        .with_query_string();

    Ok(Json(PostSummary::page(posts, locale, &library).await?))
}
