use laravel::container::Inject;
use laravel::http::Request;
use laravel::pagination::Paginator;
use laravel::prelude::*;
use spatie_medialibrary::MediaLibrary;
use spatie_query_builder::{AllowedFilter, QueryBuilder, QueryBuilderRequest};
use spatie_tags::{TagQuery, Tags};

use crate::http::handlers::blog::{BlogQuery, PostSummary};
use crate::models::Post;
use crate::support::filters::{bad_request, text, texts};
use crate::support::locales;

/// Published posts as JSON, filtered with `filter[title]` and `filter[tag]`
/// and sorted with `sort=published_at` or `sort=-published_at`.
pub async fn index(
    Query(query): Query<BlogQuery>,
    library: Inject<MediaLibrary>,
    request: Request,
) -> laravel::Result<Json<Paginator<PostSummary>>> {
    let locale = locales::resolve(query.locale.as_deref());
    let tags = Tags::new(locales::DEFAULT)?;

    let posts = QueryBuilder::new(
        Post::published(),
        QueryBuilderRequest::from_request(&request).map_err(bad_request)?,
    )
    .allowed_filters([
        AllowedFilter::callback("title", |query, value| {
            Ok(match text(value) {
                Some(search) => query.filter(Post::title_contains(&search)),
                None => query,
            })
        })
        .delimiter(""),
        AllowedFilter::callback("tag", move |query, value| {
            let names = texts(value);
            if names.is_empty() {
                return Ok(query);
            }
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            Ok(query.with_any_tag_names(&tags, &names, None))
        }),
    ])
    .allowed_sorts(["published_at"])
    .default_sort("-published_at")
    .build()
    .map_err(bad_request)?
    .order_by(Post::id.desc())
    .paginate(15)
    .await?
    .with_query_string();

    Ok(Json(PostSummary::page(posts, locale, &library).await?))
}
