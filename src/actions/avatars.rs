//! Profile avatars: cropped and re-encoded with spatie-image, then run through
//! spatie-image-optimizer when the host opts in, and stored on the public disk.

use std::io::Cursor;
use std::path::Path;

use laravel::storage;
use laravel::task;
use spatie_image::image::{ImageFormat, ImageReader};
use spatie_image::{Fit, Image};
use spatie_image_optimizer::{OptimizerChainFactory, TracingLogger};

use crate::config::media::Media;
use crate::models::User;

/// Avatars are stored as square JPEGs of this many pixels per side.
pub const SIZE: u32 = 256;

/// Sources with a longer side are refused before decoding, so a small file
/// cannot expand into a huge bitmap.
pub const MAX_SOURCE_SIDE: u32 = 6000;

const QUALITY: u8 = 85;

#[derive(Debug, thiserror::Error)]
pub enum AvatarError {
    #[error("The avatar could not be read as an image.")]
    Unreadable,
    #[error("The avatar may be at most {MAX_SOURCE_SIDE} pixels on each side.")]
    TooLarge,
    #[error("{0}")]
    Storage(laravel::Error),
}

impl From<laravel::Error> for AvatarError {
    fn from(error: laravel::Error) -> Self {
        Self::Storage(error)
    }
}

/// Replaces the user's avatar with a square crop of `source`.
pub async fn replace(user: &mut User, source: Vec<u8>) -> Result<(), AvatarError> {
    let optimize = laravel::config().section::<Media>().optimize_images;
    let avatar = task::spawn_blocking(move || render(&source, optimize))
        .await
        .map_err(laravel::Error::from)??;

    let path = format!(
        "avatars/{}-{}.jpg",
        user.id,
        laravel::now().timestamp().as_millisecond()
    );
    let disk = storage::disk("public")?;
    disk.put(&path, avatar).await?;

    let previous = user.avatar_path.clone();
    user.update().avatar_path(Some(path)).await?;
    if let Some(previous) = previous {
        disk.delete(&previous).await?;
    }

    Ok(())
}

pub async fn remove(user: &mut User) -> laravel::Result<()> {
    let Some(previous) = user.avatar_path.clone() else {
        return Ok(());
    };

    user.update().avatar_path(None::<String>).await?;
    storage::disk("public")?.delete(&previous).await?;

    Ok(())
}

pub async fn url(user: &User) -> laravel::Result<Option<String>> {
    match &user.avatar_path {
        Some(path) => Ok(Some(storage::disk("public")?.url(path).await?)),
        None => Ok(None),
    }
}

/// Crops `source` to a centered square and encodes it as JPEG. CPU-bound.
pub fn render(source: &[u8], optimize: bool) -> Result<Vec<u8>, AvatarError> {
    let (width, height) = ImageReader::new(Cursor::new(source))
        .with_guessed_format()
        .map_err(|_| AvatarError::Unreadable)?
        .into_dimensions()
        .map_err(|_| AvatarError::Unreadable)?;
    if width.max(height) > MAX_SOURCE_SIDE {
        return Err(AvatarError::TooLarge);
    }

    let avatar = Image::from_bytes(source)
        .and_then(|image| image.fit(Fit::Crop, SIZE, SIZE))
        .and_then(|image| image.quality(QUALITY))
        .and_then(|image| image.encode(ImageFormat::Jpeg))
        .map_err(|_| AvatarError::Unreadable)?;

    if optimize { Ok(optimized(avatar)?) } else { Ok(avatar) }
}

/// Runs the optimizer binaries on the encoded JPEG. Missing binaries are logged
/// and skipped, and `safe_output` keeps the original unless the result is smaller.
fn optimized(avatar: Vec<u8>) -> Result<Vec<u8>, laravel::Error> {
    let path = std::env::temp_dir().join(format!(
        "avatar-{}-{}.jpg",
        std::process::id(),
        laravel::now().timestamp().as_nanosecond()
    ));
    std::fs::write(&path, &avatar)?;

    let result = optimize_file(&path).and_then(|()| Ok(std::fs::read(&path)?));
    let _ = std::fs::remove_file(&path);
    result
}

fn optimize_file(path: &Path) -> Result<(), laravel::Error> {
    OptimizerChainFactory::with_quality(QUALITY)
        .map_err(|error| laravel::Error::new(500, error))?
        .safe_output(true)
        .use_logger(TracingLogger)
        .optimize(path)
        .map_err(|error| laravel::Error::new(500, error))
}
