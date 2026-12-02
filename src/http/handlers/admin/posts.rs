use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::container::Inject;
use laravel::db::{self, Json, col};
use laravel::http::Request;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::{Map, Value};
use spatie_medialibrary::MediaLibrary;
use spatie_query_builder::{AllowedFilter, QueryBuilder, QueryBuilderRequest};
use spatie_tags::{HasTags, TagQuery, Tags};

use crate::models::{Post, PostAbilities, PostPolicy, PostStatus, User};
use crate::support::locales;

const MAX_TAGS: usize = 10;

/// Text per locale; a blank field arrives as `null`.
type Translations = BTreeMap<String, Option<String>>;

#[laravel::input]
#[validate(authorize(PostPolicy::create))]
pub struct StorePost {
    #[validate(required, alpha_dash, max_length = 255)]
    pub slug: String,
    #[validate(required, allowed_keys("en", "nl"), each(max_length = 255))]
    pub title: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(allowed_keys("en", "nl"), each(max_length = 500))]
    pub excerpt: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(allowed_keys("en", "nl"), each(max_length = 100000))]
    pub body: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(max_length = 500)]
    pub tags: Option<String>,
}

#[laravel::input]
#[validate(authorize(PostPolicy::update, route("post")))]
pub struct UpdatePost {
    #[validate(required, alpha_dash, max_length = 255)]
    pub slug: String,
    #[validate(required, allowed_keys("en", "nl"), each(max_length = 255))]
    pub title: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(allowed_keys("en", "nl"), each(max_length = 500))]
    pub excerpt: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(allowed_keys("en", "nl"), each(max_length = 100000))]
    pub body: BTreeMap<String, Option<String>>,
    #[serde(default)]
    #[validate(max_length = 500)]
    pub tags: Option<String>,
}

/// The validated, normalized content of a post form.
struct Content {
    slug: String,
    title: Value,
    excerpt: Value,
    body: Value,
    tags: Vec<String>,
}

impl Content {
    async fn validate(
        slug: &str,
        title: Translations,
        excerpt: Translations,
        body: Translations,
        tags: Option<&str>,
        ignore: Option<i64>,
    ) -> laravel::Result<Self> {
        let slug = slug.to_lowercase();
        let title = translations(title);
        let tags = tag_names(tags.unwrap_or_default());

        if !title.contains_key(locales::DEFAULT) {
            invalid!("title.en" => "An English title is required.");
        }
        if tags.len() > MAX_TAGS {
            invalid!(tags => format!("A post may have at most {MAX_TAGS} tags."));
        }

        let taken = Post::query()
            .filter(Post::slug.eq(&slug))
            .filter(Post::id.ne(ignore.unwrap_or_default()))
            .first()
            .await?;
        if taken.is_some() {
            invalid!(slug => "The slug has already been taken.");
        }

        Ok(Self {
            slug,
            title: Value::Object(title),
            excerpt: Value::Object(translations(excerpt)),
            body: Value::Object(translations(body)),
            tags,
        })
    }
}

#[derive(Serialize)]
struct PostRow {
    id: i64,
    slug: String,
    title: String,
    author: String,
    status: PostStatus,
    published_at: Option<Timestamp>,
    updated_at: Timestamp,
    can_update: bool,
    can_delete: bool,
}

#[derive(Serialize)]
struct PostDetails {
    id: i64,
    slug: String,
    title: Value,
    excerpt: Value,
    body: Value,
    tags: String,
    status: PostStatus,
    published_at: Option<Timestamp>,
}

pub async fn index(Authenticated(user): Authenticated<User>, request: Request) -> laravel::Result<Page> {
    let abilities = PostAbilities::of(&user).await?;
    if !abilities.can_create() {
        return Err(laravel::abort(403));
    }

    let mut query = Post::query().with(Post::user);
    if !abilities.can_see_every_post() {
        query = query.filter(Post::user_id.eq(user.id));
    }

    let tags = Tags::new(locales::DEFAULT)?;
    let posts = QueryBuilder::new(query, QueryBuilderRequest::from_request(&request).map_err(bad_request)?)
        .allowed_filters([
            AllowedFilter::callback("search", |query, value| {
                Ok(match text(value) {
                    Some(search) => query.filter(title_matches(&search)),
                    None => query,
                })
            })
            .delimiter(""),
            AllowedFilter::callback("status", |query, value| {
                Ok(match text(value).as_deref() {
                    Some("draft") => query.filter(Post::published_at.is_null()),
                    Some("scheduled") => query.filter(Post::published_at.is_future()),
                    Some("published") => query.filter(Post::published_at.is_past()),
                    _ => query,
                })
            }),
            AllowedFilter::callback("tag", move |query, value| {
                let names = texts(value);
                if names.is_empty() {
                    return Ok(query);
                }
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                Ok(query.with_any_tag_names(&tags, &names, None))
            }),
        ])
        .allowed_sorts(["updated_at", "published_at", "slug", "id"])
        .default_sort("-updated_at")
        .build()
        .map_err(bad_request)?
        .order_by(Post::id.desc())
        .paginate(20)
        .await?
        .with_query_string()
        .map(|post| PostRow {
            can_update: abilities.can_update(&post),
            can_delete: abilities.can_delete(&post),
            title: post.translated("title", locales::DEFAULT),
            author: post.user.name.clone(),
            status: post.status(),
            id: post.id,
            slug: post.slug,
            published_at: post.published_at,
            updated_at: post.updated_at,
        });

    Ok(inertia::render(
        "admin/Posts/Index",
        props! {
            posts,
            can_create => abilities.can_create(),
        },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(PostPolicy::create, ()).await?;

    Ok(inertia::render(
        "admin/Posts/Create",
        props! { locales => locales::SUPPORTED },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StorePost>,
) -> laravel::Result<Redirect> {
    let content = Content::validate(
        &form.slug,
        form.title,
        form.excerpt,
        form.body,
        form.tags.as_deref(),
        None,
    )
    .await?;

    let post = db::transaction(async |_| {
        let post = create!(Post {
            user_id: user.id,
            slug: &content.slug,
            title: Json(content.title.clone()),
            excerpt: Json(content.excerpt.clone()),
            body: Json(content.body.clone()),
        })
        .await?;
        sync_tags(&post, &content.tags).await?;

        Ok(post)
    })
    .await?;

    Ok(Redirect::to(format!("/admin/posts/{}/edit", post.id)).with("status", "Post created."))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    post: Post,
    library: Inject<MediaLibrary>,
) -> laravel::Result<Page> {
    let abilities = PostAbilities::of(&user).await?;
    if !abilities.can_update(&post) {
        return Err(laravel::abort(403));
    }
    let tags = post.taggable().tags().get().await?;

    let details = PostDetails {
        id: post.id,
        slug: post.slug.clone(),
        title: post.title.0.clone(),
        excerpt: post.excerpt.0.clone(),
        body: post.body.0.clone(),
        tags: tags
            .iter()
            .filter_map(|tag| tag.name.0.get(locales::DEFAULT).and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join(", "),
        status: post.status(),
        published_at: post.published_at,
    };

    Ok(inertia::render(
        "admin/Posts/Edit",
        props! {
            post => details,
            locales => locales::SUPPORTED,
            can_publish => abilities.can_publish(),
            can_delete => abilities.can_delete(&post),
            cover => post.cover(&library).await?,
        },
    ))
}

pub async fn update(post: Post, Valid(form): Valid<UpdatePost>) -> laravel::Result<Redirect> {
    let content = Content::validate(
        &form.slug,
        form.title,
        form.excerpt,
        form.body,
        form.tags.as_deref(),
        Some(post.id),
    )
    .await?;

    db::transaction(async |_| {
        let mut post = post;
        post.update()
            .slug(&content.slug)
            .title(Json(content.title.clone()))
            .excerpt(Json(content.excerpt.clone()))
            .body(Json(content.body.clone()))
            .await?;
        sync_tags(&post, &content.tags).await
    })
    .await?;

    Ok(Redirect::back().with("status", "Post saved."))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    db::transaction(async |_| post.delete().await).await?;

    Ok(Redirect::to("/admin/posts").with("status", "Post deleted."))
}

async fn sync_tags(post: &Post, names: &[String]) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    post.taggable().sync_names(&tags, &names, None).await?;

    Ok(())
}

/// Keeps the non-blank translations, trimmed.
fn translations(values: Translations) -> Map<String, Value> {
    values
        .into_iter()
        .filter_map(|(locale, text)| {
            let text = text?;
            let text = text.trim();
            (!text.is_empty()).then(|| (locale, Value::String(text.to_owned())))
        })
        .collect()
}

/// Tag names from a comma-separated list, trimmed and without duplicates.
fn tag_names(list: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in list.split(',').map(str::trim).filter(|name| !name.is_empty()) {
        if !names.iter().any(|existing| existing.eq_ignore_ascii_case(name)) {
            names.push(name.to_owned());
        }
    }
    names
}

fn title_matches(search: &str) -> db::Condition {
    let escaped = search.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_");

    db::any(
        locales::SUPPORTED
            .iter()
            .map(|locale| col(format!("title->{locale}")).like(format!("%{escaped}%"))),
    )
}

/// A filter value as trimmed text, or `None` when blank. The query builder
/// turns `true` and `false` into booleans, so those are read back as text.
fn text(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Bool(flag) => flag.to_string(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!text.is_empty()).then_some(text)
}

/// A filter value as a list: `filter[tag]=a,b` arrives as an array.
fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Array(values) => values.iter().filter_map(text).collect(),
        value => text(value).into_iter().collect(),
    }
}

fn bad_request(error: spatie_query_builder::Error) -> laravel::Error {
    laravel::Error::new(400, error)
}
