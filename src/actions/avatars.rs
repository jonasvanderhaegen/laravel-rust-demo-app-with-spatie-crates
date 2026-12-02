//! Profile avatars: cropped and re-encoded with spatie-image, then run through
//! spatie-image-optimizer when the host opts in, and stored on the public disk.

use std::io::Cursor;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use laravel::storage;
use laravel::task;
use spatie_image::image::{ImageFormat, ImageReader};
use spatie_image::{Fit, Image};
use spatie_image_optimizer::{OptimizerChain, OptimizerChainFactory, TracingLogger};

use crate::config::media::Media;
use crate::models::User;

/// Avatars are stored as square JPEGs of this many pixels per side.
pub const SIZE: u32 = 256;

/// Sources with a longer side are refused before decoding, so a small file
/// cannot expand into a huge bitmap.
pub const MAX_SOURCE_SIDE: u32 = 6000;

const QUALITY: u8 = 85;

/// Optimizer round trips go through `<temp dir>/<TEMP_PREFIX><pid>-<n>.jpg`.
pub const TEMP_PREFIX: &str = "avatar-";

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
    let optimizer = laravel::config()
        .section::<Media>()
        .optimize_images
        .then(optimizer)
        .flatten();
    let avatar = task::spawn_blocking(move || render(&source, optimizer))
        .await
        .map_err(laravel::Error::from)??;

    let path = format!(
        "avatars/{}-{}.jpg",
        user.id,
        laravel::now().timestamp().as_millisecond()
    );
    storage::disk("public")?.put(&path, avatar).await?;

    let previous = user.avatar_path.clone();
    user.update().avatar_path(Some(path)).await?;
    if let Some(previous) = previous {
        discard(&previous).await;
    }

    Ok(())
}

pub async fn remove(user: &mut User) -> laravel::Result<()> {
    let Some(previous) = user.avatar_path.clone() else {
        return Ok(());
    };

    user.update().avatar_path(None::<String>).await?;
    discard(&previous).await;

    Ok(())
}

pub async fn url(user: &User) -> laravel::Result<Option<String>> {
    match &user.avatar_path {
        Some(path) => Ok(Some(storage::disk("public")?.url(path).await?)),
        None => Ok(None),
    }
}

/// Crops `source` to a centered square and encodes it as JPEG, then runs the
/// optimizer when one is given. CPU-bound: call it from the blocking pool.
pub fn render(source: &[u8], optimizer: Option<OptimizerChain>) -> Result<Vec<u8>, AvatarError> {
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

    Ok(match optimizer {
        Some(chain) => optimized(avatar, &chain),
        None => avatar,
    })
}

/// The host's optimizer binaries at avatar quality. Tools that are not installed
/// are logged and skipped, and `safe_output` keeps the original unless the
/// optimized file is smaller.
fn optimizer() -> Option<OptimizerChain> {
    match OptimizerChainFactory::with_quality(QUALITY) {
        Ok(chain) => Some(chain.safe_output(true).use_logger(TracingLogger)),
        Err(error) => {
            tracing::warn!(%error, "avatar optimizer unavailable");
            None
        }
    }
}

/// The optimizer works on files, so the bytes take a round trip through a
/// temporary one. A failed optimization is not worth a failed upload.
fn optimized(avatar: Vec<u8>, chain: &OptimizerChain) -> Vec<u8> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "{TEMP_PREFIX}{}-{}.jpg",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));

    let result = optimize_through(&path, &avatar, chain);
    let _ = std::fs::remove_file(&path);

    result.unwrap_or_else(|error| {
        tracing::warn!(%error, "avatar optimization failed, keeping the unoptimized image");
        avatar
    })
}

fn optimize_through(path: &Path, avatar: &[u8], chain: &OptimizerChain) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    std::fs::write(path, avatar)?;
    chain.optimize(path)?;
    Ok(std::fs::read(path)?)
}

/// Best effort: the database already points elsewhere, so a file left behind
/// is clutter rather than a reason to fail the request.
async fn discard(path: &str) {
    let deleted = match storage::disk("public") {
        Ok(disk) => disk.delete(path).await,
        Err(error) => Err(error),
    };
    if let Err(error) = deleted {
        tracing::warn!(%path, %error, "could not delete an old avatar");
    }
}
