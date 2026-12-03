use std::sync::Mutex;

use app::actions::avatars;
use app::config::media::Media;
use spatie_image::image::{self, ImageFormat, Rgb, RgbImage};
use spatie_image_optimizer::{OptimizerChain, Tool};

// Every test here works in the shared temp dir, so they take turns...
static TEMP_DIR: Mutex<()> = Mutex::new(());

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    RgbImage::from_fn(width, height, |x, y| Rgb([x as u8, y as u8, 90]))
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("png fixture");
    bytes.into_inner()
}

fn temp_entries() -> Vec<String> {
    let prefix = format!("{}{}-", avatars::TEMP_PREFIX, std::process::id());
    std::fs::read_dir(std::env::temp_dir())
        .expect("temp dir")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.starts_with(&prefix))
        .collect()
}

#[test]
fn avatars_use_the_optimizer_binaries_only_when_configured() {
    assert!(avatars::optimizer(&Media { optimize_images: false }).is_none());
    assert!(avatars::optimizer(&Media { optimize_images: true }).is_some());
}

#[test]
fn the_optimizer_round_trip_keeps_a_valid_avatar_and_cleans_up() {
    let _turn = TEMP_DIR.lock().unwrap_or_else(|poisoned| poisoned.into_inner());

    let avatar = avatars::render(&png(600, 300), Some(OptimizerChain::new())).expect("rendered");

    assert_eq!(image::guess_format(&avatar).ok(), Some(ImageFormat::Jpeg));
    let decoded = image::load_from_memory(&avatar).expect("decodable avatar");
    assert_eq!((decoded.width(), decoded.height()), (avatars::SIZE, avatars::SIZE));
    assert_eq!(temp_entries(), Vec::<String>::new());
}

#[test]
fn a_failing_optimizer_keeps_the_unoptimized_avatar() {
    let _turn = TEMP_DIR.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    // A binary path that does not exist: the tool fails to start, nothing runs...
    let broken = OptimizerChain::new().throws(true).add_optimizer(
        Tool::Jpegoptim
            .with_options(["--strip-all"])
            .set_binary_path("/nonexistent/bin"),
    );

    let avatar = avatars::render(&png(600, 300), Some(broken)).expect("rendered despite the optimizer");

    assert_eq!(avatar, avatars::render(&png(600, 300), None).expect("rendered"));
    assert_eq!(temp_entries(), Vec::<String>::new());
}

#[cfg(unix)]
#[test]
fn optimizing_never_writes_through_a_planted_symlink() {
    let _turn = TEMP_DIR.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let temp = std::env::temp_dir();
    let pid = std::process::id();
    let victim = temp.join(format!("avatar-victim-{pid}.txt"));
    std::fs::write(&victim, "secret").expect("victim file");
    let planted: Vec<_> = (0..16)
        .flat_map(|n| {
            [
                temp.join(format!("{}{pid}-{n}.jpg", avatars::TEMP_PREFIX)),
                temp.join(format!("{}{pid}-{n}", avatars::TEMP_PREFIX)),
            ]
        })
        .collect();
    for link in &planted {
        let _ = std::fs::remove_file(link);
        std::os::unix::fs::symlink(&victim, link).expect("planted symlink");
    }

    let rendered = avatars::render(&png(64, 64), Some(OptimizerChain::new()));

    for link in &planted {
        let _ = std::fs::remove_file(link);
    }
    let contents = std::fs::read(&victim).expect("victim file");
    let _ = std::fs::remove_file(&victim);
    assert!(rendered.is_ok());
    assert_eq!(contents, b"secret");
}
