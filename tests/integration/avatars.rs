use app::actions::avatars::{self, AvatarError};
use app::http::handlers::{avatar, profile, sessions};
use app::jobs::ProcessAvatar;
use app::models::User;
use laravel::http::client::Attachment;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::Value;
use spatie_image::image::{self, ImageFormat, Rgb, RgbImage};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbImage::from_fn(width, height, |x, y| Rgb([x as u8, y as u8, 90]))
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("png fixture");
    bytes.into_inner()
}

/// The user as the next request would load it: `acting_as` keeps the instance it
/// was given, while a real session reads the user afresh on every request.
async fn fresh(user: &User) -> laravel::Result<User> {
    Ok(User::find(user.id).await?.expect("user"))
}

async fn avatar_path(user: &User) -> laravel::Result<Option<String>> {
    Ok(fresh(user).await?.avatar_path)
}

#[laravel::test]
async fn users_upload_a_square_jpeg_avatar(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    storage::fake("local")?;
    let user = User::factory().create().await?;

    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach("avatar", Attachment::from_data(png(800, 400), "me.png"))
        .await
        .assert_redirect()
        .assert_valid(&["avatar"])
        .assert_session_has("status", "Avatar uploaded.");

    let path = avatar_path(&user).await?.expect("avatar stored");
    assert!(path.starts_with(&format!("avatars/{}-", user.id)));
    assert_square_jpeg(&disk.get(&path).await?);

    app.get(route!(profile::edit)?)
        .acting_as(&fresh(&user).await?)
        .await
        .assert_inertia()
        .satisfies::<String>("auth.user.avatar", |url| url.ends_with(&path));

    Ok(())
}

#[laravel::test]
async fn avatars_are_cropped_on_the_queue(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    storage::fake("local")?;
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach("avatar", Attachment::from_data(png(800, 400), "me.png"))
        .await
        .assert_redirect()
        .assert_valid(&["avatar"]);

    queue
        .assert_pushed_where::<ProcessAvatar>(|job| job.user.id == user.id && job.upload.starts_with(avatars::UPLOADS));
    assert_eq!(avatar_path(&user).await?, None);

    Ok(())
}

#[laravel::test]
async fn a_new_avatar_replaces_the_old_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    storage::fake("local")?;
    let user = User::factory().create().await?;

    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach("avatar", Attachment::from_data(png(300, 300), "first.png"))
        .await
        .assert_redirect();
    let first = avatar_path(&user).await?.expect("first avatar");
    app.travel(1.seconds());

    app.post(route!(avatar::store)?)
        .acting_as(&fresh(&user).await?)
        .attach("avatar", Attachment::from_data(png(300, 300), "second.png"))
        .await
        .assert_redirect();
    let second = avatar_path(&user).await?.expect("second avatar");

    assert_ne!(first, second);
    disk.assert_missing(&first).await;
    disk.assert_exists(&second).await;

    Ok(())
}

#[laravel::test]
async fn removing_the_avatar_deletes_the_file(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("public")?;
    storage::fake("local")?;
    let user = User::factory().create().await?;
    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach("avatar", Attachment::from_data(png(300, 300), "me.png"))
        .await
        .assert_redirect();
    let path = avatar_path(&user).await?.expect("avatar stored");

    app.delete(route!(avatar::destroy)?)
        .acting_as(&fresh(&user).await?)
        .await
        .assert_redirect()
        .assert_session_has("status", "Avatar removed.");

    assert_eq!(avatar_path(&user).await?, None);
    disk.assert_missing(&path).await;
    app.get(route!(profile::edit)?)
        .acting_as(&fresh(&user).await?)
        .await
        .assert_inertia()
        .equals("auth.user.avatar", Value::Null);

    Ok(())
}

#[laravel::test]
async fn only_reasonably_sized_images_are_accepted(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    storage::fake("local")?;
    let user = User::factory().create().await?;

    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach("avatar", Attachment::from_data(b"<?php echo 1;".to_vec(), "me.php"))
        .await
        .assert_invalid(&["avatar"]);

    app.post(route!(avatar::store)?)
        .acting_as(&user)
        .attach(
            "avatar",
            Attachment::from_data(png(avatars::MAX_SOURCE_SIDE + 1, 2), "wide.png"),
        )
        .await
        .assert_invalid(&["avatar"]);

    assert_eq!(avatar_path(&user).await?, None);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_change_avatars(app: Application) -> laravel::Result<()> {
    app.post(route!(avatar::store)?)
        .attach("avatar", Attachment::from_data(png(10, 10), "me.png"))
        .await
        .assert_redirect_to(route!(sessions::create)?);
    app.delete(route!(avatar::destroy)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[test]
fn rendering_rejects_bytes_that_are_not_an_image() {
    assert!(matches!(
        avatars::render(b"not an image", None),
        Err(AvatarError::Unreadable)
    ));
}

fn assert_square_jpeg(bytes: &[u8]) {
    assert_eq!(image::guess_format(bytes).ok(), Some(ImageFormat::Jpeg));
    let avatar = image::load_from_memory(bytes).expect("decodable avatar");
    assert_eq!((avatar.width(), avatar.height()), (avatars::SIZE, avatars::SIZE));
}
