use laravel::container::Inject;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use spatie_markdown::MarkdownConfig;
use spatie_medialibrary::MediaLibrary;
use spatie_tags::{TagQuery, Tags};

use crate::models::{Cover, Post};
use crate::support::locales;

#[laravel::query]
pub struct BlogQuery {
    pub locale: Option<String>,
    pub tag: Option<String>,
}

/// A published post as readers see it, in one locale.
#[derive(Serialize)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub excerpt: String,
    pub published_at: Option<Timestamp>,
    pub tags: Vec<String>,
    pub cover: Option<Cover>,
}

impl PostSummary {
    pub async fn of(post: &Post, locale: &str, library: &MediaLibrary) -> laravel::Result<Self> {
        Ok(Self {
            slug: post.slug.clone(),
            title: post.translated("title", locale),
            excerpt: post.translated("excerpt", locale),
            published_at: post.published_at,
            tags: post.tag_names().await?,
            cover: post.cover(library).await?,
        })
    }

    /// Summarizes one page of posts, keeping its pagination links.
    pub async fn page(
        posts: Paginator<Post>,
        locale: &str,
        library: &MediaLibrary,
    ) -> laravel::Result<Paginator<Self>> {
        let mut summaries = Vec::with_capacity(posts.items().len());
        for post in posts.items() {
            summaries.push(Self::of(post, locale, library).await?);
        }

        let mut summaries = summaries.into_iter();
        Ok(posts.map(|_| summaries.next().expect("one summary per post")))
    }
}

#[derive(Serialize)]
struct PostPage {
    #[serde(flatten)]
    summary: PostSummary,
    html: String,
}

pub async fn index(Query(query): Query<BlogQuery>, library: Inject<MediaLibrary>) -> laravel::Result<Page> {
    let locale = locales::resolve(query.locale.as_deref());
    let tag = query.tag.as_deref().map(str::trim).filter(|tag| !tag.is_empty());

    let mut posts = Post::published();
    if let Some(tag) = tag {
        posts = posts.with_any_tag_names(&Tags::new(locales::DEFAULT)?, &[tag], None);
    }
    let posts = posts
        .order_by(Post::published_at.desc())
        .order_by(Post::id.desc())
        .paginate(10)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "blog/Index",
        props! {
            posts => PostSummary::page(posts, locale, &library).await?,
            tag,
            locale,
            locales => locales::SUPPORTED,
        },
    ))
}

pub async fn show(post: Post, Query(query): Query<BlogQuery>, library: Inject<MediaLibrary>) -> laravel::Result<Page> {
    if !post.is_published() {
        return Err(laravel::abort(404));
    }
    let locale = locales::resolve(query.locale.as_deref());
    let markdown = laravel::config().section::<MarkdownConfig>().clone();

    let page = PostPage {
        html: markdown.render(&post.translated("body", locale)).await?,
        summary: PostSummary::of(&post, locale, &library).await?,
    };

    Ok(inertia::render(
        "blog/Show",
        props! {
            post => page,
            locale,
            locales => locales::SUPPORTED,
        },
    ))
}
