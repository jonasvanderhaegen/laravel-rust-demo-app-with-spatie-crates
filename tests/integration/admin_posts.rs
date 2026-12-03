use crate::support::user_with_role;
use app::http::handlers::{admin, sessions};
use app::models::{Post, User};
use app::seeders;
use app::support::{access, locales};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde_json::Value;
use spatie_activitylog::{Activity, ModelRef};
use spatie_tags::{HasTags, Tags};

async fn tag_names(post: &Post) -> laravel::Result<Vec<String>> {
    let tags = post.taggable().tags().get().await?;
    let mut names: Vec<String> = tags
        .iter()
        .filter_map(|tag| tag.name.0[locales::DEFAULT].as_str().map(str::to_owned))
        .collect();
    names.sort();

    Ok(names)
}

async fn listed_ids(app: &Application, user: &User, query: &str) -> Vec<i64> {
    let mut ids = Vec::new();
    app.get(format!(
        "{}?{query}",
        route!(admin::posts::index).expect("the posts route")
    ))
    .acting_as(user)
    .await
    .assert_ok()
    .assert_inertia()
    .satisfies::<Vec<Value>>("posts.data", |rows| {
        ids = rows.iter().filter_map(|row| row["id"].as_i64()).collect();
        true
    });
    ids
}

fn post_form(slug: &str, title: &str) -> Value {
    json!({
        "slug": slug,
        "title": { "en": title, "nl": "" },
        "excerpt": { "en": "Short", "nl": "Kort" },
        "body": { "en": "# Heading", "nl": "# Kop" },
        "tags": "Rust",
    })
}

#[laravel::test]
async fn guests_and_readers_cannot_manage_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let reader = User::factory().create().await?;

    app.get(route!(admin::posts::index)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.get(route!(admin::posts::index)?)
        .acting_as(&reader)
        .await
        .assert_status(403);
    app.get(route!(admin::posts::create)?)
        .acting_as(&reader)
        .await
        .assert_status(403);
    app.post(route!(admin::posts::store)?)
        .acting_as(&reader)
        .json(post_form("hello", "Hello"))
        .await
        .assert_status(403);
    app.assert_database_empty("posts").await;

    Ok(())
}

#[laravel::test]
async fn admin_redirects_signed_in_users_to_the_post_list(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin").await.assert_redirect_to(route!(sessions::create)?);
    app.get("/admin")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(admin::posts::index)?);

    Ok(())
}

#[laravel::test]
async fn authors_see_only_their_own_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let editor = user_with_role(access::EDITOR).await?;
    let own = Post::factory().for_(Post::user, &author).create().await?;
    Post::factory().create().await?;

    app.get(route!(admin::posts::index)?)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Posts/Index")
        .has_count("posts.data", 1)
        .equals("posts.data.0.id", own.id)
        .equals("posts.data.0.author", &author.name)
        .equals("posts.data.0.can_update", true)
        .missing("posts.data.0.user")
        .missing("posts.data.0.email");

    app.get(route!(admin::posts::index)?)
        .acting_as(&editor)
        .await
        .assert_inertia()
        .has_count("posts.data", 2)
        .satisfies::<Vec<Value>>("posts.data", |rows| rows.iter().all(|row| row["can_update"] == true));

    Ok(())
}

#[laravel::test]
async fn the_index_filters_by_title_status_and_tag(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let tags = Tags::new(locales::DEFAULT)?;

    let draft = create!(Post::factory() { title: Json(json!({ "en": "Rust in production" })) }).await?;
    let published = Post::factory().published().create().await?;
    let mut scheduled = Post::factory().create().await?;
    scheduled
        .update()
        .published_at(laravel::now().timestamp() + 24.hours())
        .await?;
    published
        .taggable()
        .sync_names(&tags, &["Web Development"], None)
        .await?;

    let ids = |query: &'static str| listed_ids(&app, &editor, query);

    assert_eq!(ids("filter%5Bsearch%5D=RUST").await, [draft.id]);
    assert_eq!(ids("filter%5Bsearch%5D=%25").await, Vec::<i64>::new());
    assert_eq!(ids("filter%5Bstatus%5D=draft").await, [draft.id]);
    assert_eq!(ids("filter%5Bstatus%5D=scheduled").await, [scheduled.id]);
    assert_eq!(ids("filter%5Bstatus%5D=published").await, [published.id]);
    assert_eq!(ids("filter%5Btag%5D=web-development").await, [published.id]);

    Ok(())
}

#[laravel::test]
async fn unknown_filters_and_sorts_are_bad_requests(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;

    app.get(route!(admin::posts::index, "filter[user_id]" = 1)?)
        .acting_as(&editor)
        .await
        .assert_status(400);
    app.get(route!(admin::posts::index, sort = "body")?)
        .acting_as(&editor)
        .await
        .assert_status(400);

    Ok(())
}

#[laravel::test]
async fn authors_create_posts_with_translations_and_tags(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let other = User::factory().create().await?;

    app.post(route!(admin::posts::store)?)
        .acting_as(&author)
        .json(json!({
            "slug": "Hello-World",
            "title": { "en": "  Hello  ", "nl": "   " },
            "excerpt": { "en": "Short" },
            "body": { "en": "# Hello", "nl": "# Hallo" },
            "tags": " Rust, rust ,, Web Development ",
            "user_id": other.id,
            "published_at": "2020-01-01T00:00:00Z",
        }))
        .await
        .assert_redirect()
        .assert_valid(&["slug", "title", "tags"]);

    let post = Post::query()
        .filter(Post::slug.eq("hello-world"))
        .first()
        .await?
        .expect("post created");
    assert_eq!(post.user_id, author.id);
    assert_eq!(post.published_at, None);
    assert_eq!(post.title.0, json!({ "en": "Hello" }));
    assert_eq!(post.body.0, json!({ "en": "# Hello", "nl": "# Hallo" }));
    assert_eq!(tag_names(&post).await?, ["Rust", "Web Development"]);

    Ok(())
}

#[laravel::test]
async fn post_input_is_validated(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    create!(Post::factory() { slug: "taken" }).await?;

    let mut without_english = post_form("fresh", "");
    without_english["title"] = json!({ "nl": "Alleen Nederlands" });
    app.post(route!(admin::posts::store)?)
        .acting_as(&author)
        .json(without_english)
        .await
        .assert_invalid(&["title.en"]);

    app.post(route!(admin::posts::store)?)
        .acting_as(&author)
        .json(post_form("Taken", "Hello"))
        .await
        .assert_invalid(&["slug"]);

    let mut unknown_locale = post_form("fresh", "Hello");
    unknown_locale["title"]["fr"] = json!("Bonjour");
    app.post(route!(admin::posts::store)?)
        .acting_as(&author)
        .json(unknown_locale)
        .await
        .assert_invalid(&["title"]);

    let mut too_many_tags = post_form("fresh", "Hello");
    too_many_tags["tags"] = json!((1..=11).map(|n| format!("tag{n}")).collect::<Vec<_>>().join(","));
    app.post(route!(admin::posts::store)?)
        .acting_as(&author)
        .json(too_many_tags)
        .await
        .assert_invalid(&["tags"]);

    app.assert_database_count("posts", 1).await;

    Ok(())
}

#[laravel::test]
async fn authors_cannot_touch_other_authors_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory() { slug: "theirs" }).await?;

    app.get(route!(admin::posts::edit, &post)?)
        .acting_as(&author)
        .await
        .assert_status(404);
    app.put(route!(admin::posts::update, &post)?)
        .acting_as(&author)
        .json(post_form("mine-now", "Hijacked"))
        .await
        .assert_status(404);
    app.delete(route!(admin::posts::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_status(404);

    let unchanged = Post::find(post.id).await?.expect("post kept");
    assert_eq!(unchanged.slug, "theirs");

    Ok(())
}

#[laravel::test]
async fn authors_update_their_own_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory() { user: &author, slug: "mine" }).await?;
    let tags = Tags::new(locales::DEFAULT)?;
    post.taggable().sync_names(&tags, &["Old"], None).await?;

    app.get(route!(admin::posts::edit, &post)?)
        .acting_as(&author)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Posts/Edit")
        .equals("post.tags", "Old")
        .equals("can_publish", false)
        .equals("can_delete", true);

    let mut form = post_form("mine", "Updated");
    form["tags"] = json!("New");
    app.put(route!(admin::posts::update, &post)?)
        .acting_as(&author)
        .json(form)
        .await
        .assert_redirect()
        .assert_valid(&["slug"]);

    let post = Post::find(post.id).await?.expect("post kept");
    assert_eq!(post.title.0, json!({ "en": "Updated" }));
    assert_eq!(tag_names(&post).await?, ["New"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_removes_its_tag_links(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory() { user: &author }).await?;
    post.taggable()
        .sync_names(&Tags::new(locales::DEFAULT)?, &["Rust"], None)
        .await?;

    app.delete(route!(admin::posts::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_redirect_to(route!(admin::posts::index)?);

    app.assert_database_empty("posts").await;
    app.assert_database_empty("taggables").await;

    Ok(())
}

#[laravel::test]
async fn only_editors_publish_and_unpublish(app: Application) -> laravel::Result<()> {
    // Postgres stores microseconds, but Linux clocks report nanoseconds, so a publish time
    // taken from a running clock would not compare equal after the round trip.
    app.freeze_second();
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let editor = user_with_role(access::EDITOR).await?;
    let post = create!(Post::factory() { user: &author }).await?;
    let publication = route!(admin::post_publication::update, &post)?;

    app.put(&publication)
        .acting_as(&author)
        .json(json!({}))
        .await
        .assert_status(403);
    assert_eq!(Post::find(post.id).await?.expect("post").published_at, None);

    app.put(&publication)
        .acting_as(&editor)
        .json(json!({}))
        .await
        .assert_redirect();
    let published = Post::find(post.id).await?.expect("post");
    assert!(
        published
            .published_at
            .is_some_and(|at| at <= laravel::now().timestamp())
    );

    let updates = Activity::query()
        .filter(Activity::log_name.eq("posts"))
        .filter(Activity::event.eq("updated"))
        .get()
        .await?;
    assert_eq!(updates.len(), 1);
    assert_eq!(updates[0].causer(), Some(ModelRef::of(&editor)));

    let later = laravel::now().timestamp() + 48.hours();
    app.put(&publication)
        .acting_as(&editor)
        .json(json!({ "publish_at": later }))
        .await
        .assert_redirect();
    assert_eq!(Post::find(post.id).await?.expect("post").published_at, Some(later));

    app.delete(route!(admin::post_publication::destroy, &post)?)
        .acting_as(&editor)
        .await
        .assert_redirect();
    assert_eq!(Post::find(post.id).await?.expect("post").published_at, None);

    Ok(())
}

#[laravel::test]
async fn blank_filters_are_ignored_and_searches_keep_commas(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let rust = create!(Post::factory() { title: Json(json!({ "en": "Rust in production" })) }).await?;
    let greeting = create!(Post::factory() { title: Json(json!({ "en": "Hello, world" })) }).await?;

    assert_eq!(
        listed_ids(
            &app,
            &editor,
            "filter%5Bsearch%5D=rust&filter%5Bstatus%5D=&filter%5Btag%5D="
        )
        .await,
        [rust.id]
    );
    assert_eq!(
        listed_ids(&app, &editor, "filter%5Bsearch%5D=hello%2C%20world").await,
        [greeting.id]
    );
    assert_eq!(listed_ids(&app, &editor, "filter%5Btag%5D=%2C").await.len(), 2);

    Ok(())
}

#[laravel::test]
async fn filters_never_widen_an_authors_scope(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let theirs =
        create!(Post::factory() { title: Json(json!({ "en": "Secret plans", "nl": "Geheime plannen" })) }).await?;
    theirs
        .taggable()
        .sync_names(&Tags::new(locales::DEFAULT)?, &["Plans"], None)
        .await?;

    for query in [
        "filter%5Bsearch%5D=secret",
        "filter%5Bsearch%5D=geheime",
        "filter%5Btag%5D=plans",
        "filter%5Bstatus%5D=draft",
    ] {
        assert_eq!(listed_ids(&app, &author, query).await, Vec::<i64>::new(), "{query}");
    }

    Ok(())
}

#[laravel::test]
async fn pagination_links_keep_the_filters(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    Post::factory().count(21).create().await?;

    app.get(route!(admin::posts::index, "filter[status]" = "draft", sort = "slug")?)
        .acting_as(&editor)
        .await
        .assert_inertia()
        .equals("posts.total", 21)
        .has_count("posts.data", 20)
        .satisfies::<Vec<Value>>("posts.links", |links| {
            let urls: Vec<&str> = links.iter().filter_map(|link| link["url"].as_str()).collect();
            !urls.is_empty()
                && urls.iter().all(|url| {
                    (url.contains("filter%5Bstatus%5D=draft") || url.contains("filter[status]=draft"))
                        && url.contains("sort=slug")
                })
        });

    Ok(())
}

#[laravel::test]
async fn guests_cannot_publish_posts(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;
    let publication = route!(admin::post_publication::update, &post)?;

    app.put(&publication)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.delete(route!(admin::post_publication::destroy, &post)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);
    assert_eq!(Post::find(post.id).await?.expect("post").published_at, None);

    Ok(())
}

#[laravel::test]
async fn authors_cannot_unpublish(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory().published() { user: &author }).await?;

    app.delete(route!(admin::post_publication::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_status(403);

    assert_eq!(
        Post::find(post.id).await?.expect("post").published_at,
        post.published_at
    );

    Ok(())
}

#[laravel::test]
async fn republishing_a_live_post_keeps_its_date(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().published().create().await?;

    app.travel(3.days());
    app.put(route!(admin::post_publication::update, &post)?)
        .acting_as(&editor)
        .json(json!({}))
        .await
        .assert_redirect();

    assert_eq!(
        Post::find(post.id).await?.expect("post").published_at,
        post.published_at
    );

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_is_logged_with_who_did_it(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().create().await?;

    app.delete(route!(admin::posts::destroy, &post)?)
        .acting_as(&editor)
        .await
        .assert_redirect_to(route!(admin::posts::index)?);

    let deletions = Activity::query()
        .filter(Activity::log_name.eq("posts"))
        .filter(Activity::event.eq("deleted"))
        .get()
        .await?;
    assert_eq!(deletions.len(), 1);
    assert_eq!(deletions[0].causer(), Some(ModelRef::of(&editor)));

    Ok(())
}
