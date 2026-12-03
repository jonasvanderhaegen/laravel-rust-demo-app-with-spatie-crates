mod support;

use app::models::{Post, PostPolicy, User};
use app::seeders;
use app::support::{access, locales};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;
use spatie_activitylog::Activity;
use spatie_tags::{HasTags, TagQuery, Tags};
use spatie_translatable::{HasTranslations, Translatable, TranslationQuery};
use support::user_with_role;

fn settings(locale: &str) -> Translatable {
    let mut settings = laravel::config::config().section::<Translatable>().clone();
    settings.locale = locale.to_owned();
    settings
}

#[laravel::test]
async fn titles_are_translated_with_an_english_fallback(_app: Application) -> laravel::Result<()> {
    let mut post = create!(Post::factory() {
        title: Json(json!({ "en": "Hello", "nl": "Hallo" })),
        body: Json(json!({ "en": "Only in English" })),
    })
    .await?;

    let dutch = settings("nl");
    let translations = post.translations(&dutch);

    assert_eq!(translations.get_attribute("title")?, json!("Hallo"));
    assert_eq!(translations.get_attribute("body")?, json!("Only in English"));

    Ok(())
}

#[laravel::test]
async fn posts_are_found_by_a_translated_title_on_postgres(_app: Application) -> laravel::Result<()> {
    create!(Post::factory() { title: Json(json!({ "en": "Rust in production", "nl": "Rust in productie" })) }).await?;
    create!(Post::factory() { title: Json(json!({ "en": "Gardening", "nl": "Tuinieren" })) }).await?;

    let found = Post::query()
        .where_translation_like(&["title"], "productie", Some(&["nl"]), &settings("nl"))
        .get()
        .await?;

    assert_eq!(found.len(), 1);
    assert_eq!(found[0].title.0["en"], "Rust in production");

    Ok(())
}

#[laravel::test]
async fn posts_are_tagged_and_queried_by_tag_name_on_postgres(_app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    let rust = Post::factory().create().await?;
    let both = Post::factory().create().await?;
    Post::factory().create().await?;

    rust.taggable().sync_names(&tags, &["Rust"], None).await?;
    both.taggable()
        .sync_names(&tags, &["Rust", "Web Development"], None)
        .await?;

    let tagged_rust = Post::query().with_any_tag_names(&tags, &["rust"], None).get().await?;
    let tagged_both = Post::query()
        .with_all_tag_names(&tags, &["Rust", "web-development"], None)
        .get()
        .await?;

    assert_eq!(tagged_rust.len(), 2);
    assert_eq!(tagged_both.iter().map(|post| post.id).collect::<Vec<_>>(), [both.id]);
    assert!(tags.find("Web Development", None).await?.is_some());

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_detaches_its_tags(app: Application) -> laravel::Result<()> {
    let tags = Tags::new(locales::DEFAULT)?;
    let post = Post::factory().create().await?;
    post.taggable().sync_names(&tags, &["Rust"], None).await?;

    post.delete().await?;

    app.assert_database_empty("taggables").await;
    app.assert_database_count("tags", 1).await;

    Ok(())
}

#[laravel::test]
async fn post_changes_are_logged(_app: Application) -> laravel::Result<()> {
    let mut post = create!(Post::factory() { title: Json(json!({ "en": "Draft" })) }).await?;
    post.update().title(Json(json!({ "en": "Final" }))).await?;

    let logged = Activity::query()
        .filter(Activity::log_name.eq("posts"))
        .order_by(Activity::id)
        .get()
        .await?;

    assert_eq!(
        logged
            .iter()
            .map(|activity| activity.event.as_deref())
            .collect::<Vec<_>>(),
        [Some("created"), Some("updated")]
    );
    assert_eq!(
        logged[1].attribute_changes,
        json!({ "attributes": { "title": { "en": "Final" } }, "old": { "title": { "en": "Draft" } } })
    );

    Ok(())
}

#[laravel::test]
async fn authors_manage_only_their_own_posts(app: Application) -> laravel::Result<()> {
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let editor = user_with_role(access::EDITOR).await?;
    let own = Post::factory().for_(Post::user, &author).create().await?;
    let other = Post::factory().create().await?;

    assert!(author.can(PostPolicy::update, &own).await?);
    assert!(author.can(PostPolicy::delete, &own).await?);
    assert!(!author.can(PostPolicy::update, &other).await?);
    assert!(!author.can(PostPolicy::delete, &other).await?);
    assert!(!author.can(PostPolicy::publish, &own).await?);
    assert!(!author.can(PostPolicy::publish, &other).await?);

    assert!(editor.can(PostPolicy::update, &other).await?);
    assert!(editor.can(PostPolicy::delete, &other).await?);
    assert!(editor.can(PostPolicy::publish, &other).await?);

    let reader = User::factory().create().await?;
    assert!(!reader.can(PostPolicy::create, ()).await?);

    Ok(())
}

#[test]
fn unsupported_locales_fall_back_to_the_default() {
    assert_eq!(locales::resolve(Some("nl")), "nl");
    assert_eq!(locales::resolve(Some("en' OR 1=1 --")), "en");
    assert_eq!(locales::resolve(None), "en");
}
