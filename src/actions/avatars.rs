use std::io::Cursor;
use std::sync::atomic::{AtomicU64, Ordering};

use laravel::model::update;
use laravel::storage;
use laravel::task;
use spatie_image::image::{ImageFormat, ImageReader};
use spatie_image::{Fit, Image};
use spatie_image_optimizer::{OptimizerChain, OptimizerChainFactory, TracingLogger};
use spatie_temporary_directory::TemporaryDirectory;

use crate::config::media::Media;
use crate::models::User;

pub const SIZE: u32 = 256;

// Checked before decoding, so a small file cannot expand into a huge bitmap...
pub const MAX_SOURCE_SIDE: u32 = 6000;

pub const UPLOADS: &str = "avatar-uploads";

pub const TEMP_PREFIX: &str = "avatar-";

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

// Reads only the image header, so it is cheap enough to run inside the request...
pub fn check(source: &[u8]) -> Result<(), AvatarError> {
    let (width, height) = ImageReader::new(Cursor::new(source))
        .with_guessed_format()
        .map_err(|_| AvatarError::Unreadable)?
        .into_dimensions()
        .map_err(|_| AvatarError::Unreadable)?;
    if width.max(height) > MAX_SOURCE_SIDE {
        return Err(AvatarError::TooLarge);
    }

    Ok(())
}

pub async fn replace(user: &mut User, source: Vec<u8>) -> Result<(), AvatarError> {
    let optimizer = optimizer(laravel::config().section::<Media>());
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
    update!(user {
        avatar_path: Some(path)
    })
    .await?;
    if let Some(previous) = previous {
        discard(&previous).await;
    }

    Ok(())
}

pub async fn remove(user: &mut User) -> laravel::Result<()> {
    let Some(previous) = user.avatar_path.clone() else {
        return Ok(());
    };

    update!(user {
        avatar_path: None::<String>
    })
    .await?;
    discard(&previous).await;

    Ok(())
}

pub async fn url(user: &User) -> laravel::Result<Option<String>> {
    match &user.avatar_path {
        Some(path) => Ok(Some(storage::disk("public")?.url(path).await?)),
        None => Ok(None),
    }
}

// CPU-bound: call it from the blocking pool...
pub fn render(source: &[u8], optimizer: Option<OptimizerChain>) -> Result<Vec<u8>, AvatarError> {
    check(source)?;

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

// The binaries are opt-in; `safe_output` keeps the original unless the optimized file is smaller...
pub fn optimizer(media: &Media) -> Option<OptimizerChain> {
    if !media.optimize_images {
        return None;
    }

    OptimizerChainFactory::with_quality(QUALITY)
        .ok()
        .map(|chain| chain.safe_output(true).use_logger(TracingLogger))
}

// A failed optimization is not worth a failed upload...
fn optimized(avatar: Vec<u8>, chain: &OptimizerChain) -> Vec<u8> {
    optimize_privately(&avatar, chain).unwrap_or_else(|error| {
        tracing::warn!(%error, "avatar optimization failed, keeping the unoptimized image");
        avatar
    })
}

// The optimizer works on files. A fresh 0700 directory keeps other local users from
// planting a symlink where the avatar is written...
fn optimize_privately(avatar: &[u8], chain: &OptimizerChain) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let directory = TemporaryDirectory::new()
        .name(format!(
            "{TEMP_PREFIX}{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ))?
        .permission(0o700)
        .delete_when_destroyed(true)
        .create()?;
    let path = directory.path_for("avatar.jpg")?;

    std::fs::write(&path, avatar)?;
    chain.optimize(&path)?;
    Ok(std::fs::read(&path)?)
}

// Best effort: the database already points elsewhere...
async fn discard(path: &str) {
    let deleted = match storage::disk("public") {
        Ok(disk) => disk.delete(path).await,
        Err(error) => Err(error),
    };
    if let Err(error) = deleted {
        tracing::warn!(%path, %error, "could not delete an old avatar");
    }
}
