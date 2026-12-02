#![allow(dead_code)]

use epaper_pipeline::Payload;
use epaper_pipeline::ProcessingError;
use std::path::{Path, PathBuf};

pub fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/assets")
        .join(name)
}

pub fn white_png(width: u32, height: u32) -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("temp dir");
    let path = directory.path().join("test_image.png");
    image::RgbImage::from_pixel(width, height, image::Rgb([255, 255, 255]))
        .save(&path)
        .expect("fixture png");
    (directory, path)
}

pub fn assert_output_exists(result: Result<Payload, ProcessingError>) -> PathBuf {
    let path = PathBuf::from(
        result
            .expect("stage should succeed")
            .as_str()
            .expect("path"),
    );
    assert!(path.exists(), "missing {}", path.display());
    path
}

pub fn assert_err_contains(result: Result<Payload, ProcessingError>, needle: &str) {
    let message = result.expect_err("expected an error").to_string();
    assert!(
        message.contains(needle),
        "error `{message}` does not contain `{needle}`"
    );
}

pub fn pixel(path: &Path, x: u32, y: u32) -> [u8; 3] {
    image::open(path)
        .expect("open image")
        .to_rgb8()
        .get_pixel(x, y)
        .0
}
