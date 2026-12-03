use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use app::http::handlers::{api, blog};
use app::models::Post;
use app::support::locales;
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;
use spatie_tags::{HasTags, Tags};

async fn published(slug: &str, title: Value, body: Value) -> laravel::Result<Post> {
    create!(Post::factory().published() { slug, title: Json(title), body: Json(body) }).await
}

async fn scheduled(slug: &str) -> laravel::Result<Post> {
    let mut post = create!(Post::factory() { slug }).await?;
    post.update()
        .published_at(laravel::now().timestamp() + 24.hours())
        .await?;
    Ok(post)
}

fn slugs(rows: &[Value]) -> Vec<&str> {
    rows.iter().filter_map(|row| row["slug"].as_str()).collect()
}

#[laravel::test]
async fn readers_see_only_published_posts(app: Application) -> laravel::Result<()> {
    published("live", json!({ "en": "Live" }), json!({ "en": "Body" })).await?;
    create!(Post::factory() { slug: "draft" }).await?;
    scheduled("later").await?;

    app.get(route!(blog::index)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("blog/Index")
        .equals("posts.total", 1)
        .equals("posts.data.0.slug", "live")
        .missing("posts.data.0.body")
        .missing("posts.data.0.user_id");

    app.get(route!(blog::show, "draft")?).await.assert_status(404);
    app.get(route!(blog::show, "later")?).await.assert_status(404);
    app.get(route!(blog::show, "missing")?).await.assert_status(404);

    Ok(())
}

#[laravel::test]
async fn posts_are_read_in_the_chosen_locale_with_an_english_fallback(app: Application) -> laravel::Result<()> {
    published(
        "hello",
        json!({ "en": "Hello", "nl": "Hallo" }),
        json!({ "en": "Only in English" }),
    )
    .await?;

    app.get(route!(blog::show, post = "hello", locale = "nl")?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("blog/Show")
        .equals("locale", "nl")
        .equals("post.title", "Hallo")
        .satisfies::<String>("post.html", |html| html.contains("Only in English"));

    app.get(route!(blog::show, post = "hello", locale = "fr")?)
        .await
        .assert_inertia()
        .equals("locale", locales::DEFAULT)
        .equals("post.title", "Hello");

    Ok(())
}

#[laravel::test]
async fn bodies_render_markdown_and_escape_raw_html(app: Application) -> laravel::Result<()> {
    published(
        "markdown",
        json!({ "en": "Markdown" }),
        json!({ "en": "## Getting started\n\n<script>alert(1)</script>\n\n[link](javascript:alert(1)) ![image](javascript:alert(2))\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() {}\n```" }),
    )
    .await?;

    app.get(route!(blog::show, "markdown")?)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies::<String>("post.html", |html| {
            html.contains(r#"id="getting-started""#)
                && html.contains("heading-anchor")
                && html.contains("<table>")
                && html.contains("hl-keyword")
                && !html.contains("<script>")
                && !html.contains("javascript:")
        });

    Ok(())
}

#[laravel::test]
async fn the_blog_lists_newest_first_and_filters_by_tag(app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    let older = published("older", json!({ "en": "Older" }), json!({})).await?;
    app.travel(1.hours());
    let newer = published("newer", json!({ "en": "Newer" }), json!({})).await?;
    older.taggable().sync_names(&tags, &["Rust"], None).await?;
    newer.taggable().sync_names(&tags, &["Gardening"], None).await?;

    app.get(route!(blog::index)?)
        .await
        .assert_inertia()
        .satisfies::<Vec<Value>>("posts.data", |rows| slugs(&rows) == ["newer", "older"]);

    app.get(route!(blog::index, tag = "rust")?)
        .await
        .assert_inertia()
        .equals("tag", "rust")
        .satisfies::<Vec<Value>>("posts.data", |rows| slugs(&rows) == ["older"])
        .equals("posts.data.0.tags", json!(["Rust"]));

    Ok(())
}

#[laravel::test]
async fn the_api_lists_published_posts_as_json(app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    let rust = published(
        "rust",
        json!({ "en": "Rust in production", "nl": "Rust in productie" }),
        json!({}),
    )
    .await?;
    app.travel(1.hours());
    published("garden", json!({ "en": "Gardening" }), json!({})).await?;
    scheduled("later").await?;
    rust.taggable().sync_names(&tags, &["Rust"], None).await?;

    app.get(route!(api::posts::index)?)
        .await
        .assert_ok()
        .assert_json_path("total", 2)
        .assert_json_path_where::<Vec<Value>>("data", |rows| slugs(&rows) == ["garden", "rust"]);

    app.get(route!(api::posts::index, sort = "published_at", locale = "nl")?)
        .await
        .assert_ok()
        .assert_json_path("data.0.slug", "rust")
        .assert_json_path("data.0.title", "Rust in productie");

    app.get(route!(api::posts::index, "filter[tag]" = "rust,unknown")?)
        .await
        .assert_ok()
        .assert_json_path_where::<Vec<Value>>("data", |rows| slugs(&rows) == ["rust"]);

    app.get(route!(api::posts::index, "filter[title]" = "PRODUCTIE")?)
        .await
        .assert_ok()
        .assert_json_path_where::<Vec<Value>>("data", |rows| slugs(&rows) == ["rust"]);

    Ok(())
}

async fn queries_for(app: &Application, uri: &str) -> usize {
    let count = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&count);
    db::listen(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });

    app.get(uri).await.assert_ok();

    count.load(Ordering::Relaxed)
}

#[laravel::test]
async fn post_lists_load_tags_and_covers_in_a_fixed_number_of_queries(app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    app.get(route!(blog::index)?).await.assert_ok();

    let mut counts = Vec::new();
    for batch in 0..2 {
        for n in 0..3 {
            let post = published(&format!("post-{batch}-{n}"), json!({ "en": "Post" }), json!({})).await?;
            post.taggable().sync_names(&tags, &["Rust"], None).await?;
        }
        counts.push((
            queries_for(&app, &route!(blog::index)?).await,
            queries_for(&app, &route!(api::posts::index)?).await,
        ));
    }

    assert_eq!(counts[0], counts[1], "(blog, api) queries with 3 posts, then 6");

    Ok(())
}

#[laravel::test]
async fn the_api_rejects_unknown_filters_and_sorts(app: Application) -> laravel::Result<()> {
    app.get(route!(api::posts::index, "filter[user_id]" = 1)?)
        .await
        .assert_status(400);
    app.get(route!(api::posts::index, sort = "slug")?)
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn blog_pages_keep_the_locale_and_tag_in_their_links(app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    for post in Post::factory().published().count(11).create().await? {
        post.taggable().sync_names(&tags, &["Rust"], None).await?;
    }

    app.get(route!(blog::index, locale = "nl", tag = "Rust")?)
        .await
        .assert_inertia()
        .equals("posts.last_page", 2)
        .has_count("posts.data", 10)
        .satisfies::<Vec<Value>>("posts.links", |links| {
            links
                .iter()
                .filter_map(|link| link["url"].as_str())
                .any(|url| url.contains("page=2") && url.contains("locale=nl") && url.contains("tag=Rust"))
        });

    Ok(())
}

#[laravel::test]
async fn the_api_paginates(app: Application) -> laravel::Result<()> {
    Post::factory().published().count(16).create().await?;

    app.get(route!(api::posts::index, page = 2)?)
        .await
        .assert_ok()
        .assert_json_path("current_page", 2)
        .assert_json_path("total", 16)
        .assert_json_path_where::<Vec<Value>>("data", |rows| rows.len() == 1);

    Ok(())
}
