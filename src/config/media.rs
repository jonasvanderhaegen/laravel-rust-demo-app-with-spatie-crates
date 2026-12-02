use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Media {
    /// Run the image optimizer binaries (jpegoptim, pngquant, cwebp, ...) on
    /// conversions. Off unless the host has them installed and opts in.
    #[env("MEDIA_OPTIMIZE_IMAGES", default = false)]
    pub optimize_images: bool,
}
