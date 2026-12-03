use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Media {
    // Off unless the host has the optimizer binaries installed and opts in...
    #[env("MEDIA_OPTIMIZE_IMAGES", default = false)]
    pub optimize_images: bool,
}
