use app::actions::avatars;
use app::jobs::ProcessAvatar;
use app::models::User;
use laravel::storage;
use laravel::testing::prelude::*;
use spatie_image::image::{ImageFormat, Rgb, RgbImage};

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbImage::from_fn(width, height, |x, y| Rgb([x as u8, y as u8, 90]))
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("png fixture");
    bytes.into_inner()
}

#[laravel::test]
async fn processing_stores_the_cropped_avatar_and_deletes_the_upload(app: Application) -> laravel::Result<()> {
    let avatars_disk = storage::fake("public")?;
    let uploads = storage::fake("local")?;
    let user = User::factory().create().await?;
    let upload = format!("{}/upload.png", avatars::UPLOADS);
    uploads.put(&upload, png(500, 300)).await?;

    app.job(ProcessAvatar {
        user: user.clone(),
        upload: upload.clone(),
    })
    .await
    .assert_succeeded();

    let path = User::find(user.id)
        .await?
        .expect("user")
        .avatar_path
        .expect("avatar stored");
    avatars_disk.assert_exists(&path).await;
    uploads.assert_missing(&upload).await;

    Ok(())
}

#[laravel::test]
async fn an_upload_that_will_not_decode_is_dropped_without_a_retry(app: Application) -> laravel::Result<()> {
    storage::fake("public")?;
    let uploads = storage::fake("local")?;
    let user = User::factory().create().await?;
    let upload = format!("{}/broken.png", avatars::UPLOADS);
    let mut truncated = png(500, 300);
    truncated.truncate(64);
    uploads.put(&upload, truncated).await?;

    app.job(ProcessAvatar {
        user: user.clone(),
        upload: upload.clone(),
    })
    .await
    .assert_succeeded();

    assert_eq!(User::find(user.id).await?.expect("user").avatar_path, None);
    uploads.assert_missing(&upload).await;

    Ok(())
}
