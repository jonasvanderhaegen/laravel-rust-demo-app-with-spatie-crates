// Request-supplied locales end up in JSON paths, so only these reach translation or tag queries...

pub const DEFAULT: &str = "en";
pub const SUPPORTED: [&str; 2] = ["en", "nl"];

pub fn resolve(requested: Option<&str>) -> &'static str {
    requested
        .and_then(|requested| SUPPORTED.iter().find(|locale| **locale == requested))
        .copied()
        .unwrap_or(DEFAULT)
}
