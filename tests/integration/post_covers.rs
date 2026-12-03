use crate::support::user_with_role;
use app::config::media::Media;
use app::http::handlers::{admin, sessions};
use app::models::Post;
use app::seeders;
use app::support::access;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use spatie_image::image::{ImageFormat, Rgb, RgbImage};
use spatie_medialibrary::{HasMedia, MediaJob, MediaLibrary};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbImage::from_fn(width, height, |x, y| Rgb([x as u8, y as u8, 180]))
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("png fixture");
    bytes.into_inner()
}

#[laravel::test]
async fn guests_cannot_change_covers(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let post = Post::factory().create().await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .attach("cover", Attachment::from_data(png(400, 300), "cover.png"))
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.delete(route!(admin::post_covers::destroy, &post)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.assert_database_empty("media").await;

    Ok(())
}

#[laravel::test]
async fn cover_conversions_run_on_the_queue(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let queue = queue::fake();
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().create().await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&editor)
        .attach("cover", Attachment::from_data(png(1600, 900), "cover.png"))
        .await
        .assert_redirect()
        .assert_valid(&["cover"]);

    queue.assert_pushed_times::<MediaJob>(2);
    let library = laravel::resolve::<MediaLibrary>().await?;
    let media = library
        .get_first_media(&post.media_owner()?, Post::COVER)
        .await?
        .expect("cover stored");
    assert!(!media.has_generated_conversion("thumb"));

    Ok(())
}

#[laravel::test]
async fn editors_upload_a_cover_with_its_conversions(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().create().await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&editor)
        .attach("cover", Attachment::from_data(png(1600, 900), "cover.png"))
        .await
        .assert_redirect()
        .assert_valid(&["cover"]);

    let library = laravel::resolve::<MediaLibrary>().await?;
    let media = library
        .get_first_media(&post.media_owner()?, Post::COVER)
        .await?
        .expect("cover stored");
    assert!(media.has_generated_conversion("thumb"));
    assert!(media.has_generated_conversion("webp"));
    disk.assert_exists(&media.original_path).await;
    disk.assert_exists(library.get_path(&media, "thumb")?.1).await;
    disk.assert_exists(library.get_path(&media, "webp")?.1).await;

    app.get(route!(admin::posts::edit, &post)?)
        .acting_as(&editor)
        .await
        .assert_inertia()
        .satisfies::<String>("cover.thumb", |url| url.contains("thumb"))
        .satisfies::<String>("cover.webp", |url| url.ends_with(".webp"));

    Ok(())
}

#[laravel::test]
async fn a_new_cover_replaces_the_old_one(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().create().await?;

    for name in ["first.png", "second.png"] {
        app.post(route!(admin::post_covers::store, &post)?)
            .acting_as(&editor)
            .attach("cover", Attachment::from_data(png(400, 300), name))
            .await
            .assert_redirect();
    }

    app.assert_database_count("media", 1).await;

    Ok(())
}

#[laravel::test]
async fn covers_must_be_images(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    app.seed(seeders::roles).await;
    let editor = user_with_role(access::EDITOR).await?;
    let post = Post::factory().create().await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&editor)
        .attach(
            "cover",
            Attachment::from_data(b"<?php echo 'hi';".to_vec(), "cover.php"),
        )
        .await
        .assert_invalid(&["cover"]);

    app.assert_database_empty("media").await;

    Ok(())
}

#[laravel::test]
async fn authors_cannot_change_another_authors_cover(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = Post::factory().create().await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&author)
        .attach("cover", Attachment::from_data(png(400, 300), "cover.png"))
        .await
        .assert_status(404);
    app.delete(route!(admin::post_covers::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_status(404);

    app.assert_database_empty("media").await;

    Ok(())
}

#[laravel::test]
async fn removing_the_cover_deletes_its_files(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&author)
        .attach("cover", Attachment::from_data(png(400, 300), "cover.png"))
        .await
        .assert_redirect();
    let library = laravel::resolve::<MediaLibrary>().await?;
    let media = library
        .get_first_media(&post.media_owner()?, Post::COVER)
        .await?
        .expect("cover stored");

    app.delete(route!(admin::post_covers::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_redirect();

    app.assert_database_empty("media").await;
    disk.assert_missing(&media.original_path).await;

    Ok(())
}

#[laravel::test]
async fn deleting_a_post_deletes_its_cover(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    app.seed(seeders::roles).await;
    let author = user_with_role(access::AUTHOR).await?;
    let post = create!(Post::factory() { user: &author }).await?;

    app.post(route!(admin::post_covers::store, &post)?)
        .acting_as(&author)
        .attach("cover", Attachment::from_data(png(400, 300), "cover.png"))
        .await
        .assert_redirect();
    let library = laravel::resolve::<MediaLibrary>().await?;
    let media = library
        .get_first_media(&post.media_owner()?, Post::COVER)
        .await?
        .expect("cover stored");

    app.delete(route!(admin::posts::destroy, &post)?)
        .acting_as(&author)
        .await
        .assert_redirect_to(route!(admin::posts::index)?);

    app.assert_database_empty("media").await;
    disk.assert_missing(&media.original_path).await;

    Ok(())
}

#[laravel::test]
async fn image_optimization_is_off_unless_configured(_app: Application) {
    assert!(!laravel::config().section::<Media>().optimize_images);
}
