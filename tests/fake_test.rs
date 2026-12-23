use epaper_pipeline::{
    BrowserStage, EpaperPipeline, ImageStage, Model, Payload, ProcessingError, Stage,
};
use serial_test::serial;
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

mod common;

fn restore() {
    EpaperPipeline::restore();
}

#[test]
#[serial]
fn can_enable_and_disable_fake_mode() {
    restore();
    assert!(!EpaperPipeline::is_fake());
    assert!(EpaperPipeline::get_fake_seed().is_none());

    EpaperPipeline::fake(None);
    assert!(EpaperPipeline::is_fake());
    assert!(EpaperPipeline::get_fake_seed().is_none());

    EpaperPipeline::fake(Some("plugin-1".into()));
    assert_eq!(EpaperPipeline::get_fake_seed().as_deref(), Some("plugin-1"));

    EpaperPipeline::restore();
    assert!(!EpaperPipeline::is_fake());
    assert!(EpaperPipeline::get_fake_seed().is_none());
}

#[test]
#[serial]
fn returns_mock_image_path_when_browser_stage_is_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let mut stage = BrowserStage::new().html("<html><body>Test</body></html>");
    let path = common::assert_output_exists(stage.process(Payload::Null));
    let text = path.to_string_lossy();
    assert!(text.contains("browsershot_fake_"));
    assert!(text.ends_with(".png"));
    restore();
}

#[test]
#[serial]
fn returns_mock_processed_image_path_when_image_stage_is_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let (_dir, input) = common::white_png(10, 10);
    let mut stage = ImageStage::new().format("png").width(800).height(480);
    let path = common::assert_output_exists(stage.process(input.to_string_lossy().as_ref().into()));
    assert!(path.to_string_lossy().contains("_processed.png"));
    restore();
}

#[test]
#[serial]
fn processes_full_pipeline_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let mut pipeline = EpaperPipeline::new()
        .model(Model::OG)
        .pipe(BrowserStage::new().html("<html><body>Test Content</body></html>"))
        .pipe(ImageStage::new());
    let path = common::assert_output_exists(pipeline.process());
    assert!(path.to_string_lossy().contains("_processed.png"));
    restore();
}

#[test]
#[serial]
fn respects_image_stage_configuration_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let directory = tempfile::tempdir().expect("temp dir");
    let (_dir, input) = common::white_png(10, 10);
    let output = directory.path().join("custom_output.bmp");
    let mut stage = ImageStage::new()
        .format("bmp")
        .width(400)
        .height(300)
        .output_path(output.to_string_lossy().as_ref());
    let path = common::assert_output_exists(stage.process(input.to_string_lossy().as_ref().into()));
    assert_eq!(path, output);
    restore();
}

#[test]
#[serial]
fn still_validates_input_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let mut stage = BrowserStage::new();
    common::assert_err_contains(
        stage.process(Payload::Null),
        "No HTML content or URL provided for browser rendering",
    );
    restore();
}

#[test]
#[serial]
fn still_validates_file_existence_in_fake_mode() {
    restore();
    EpaperPipeline::fake(None);
    let mut stage = ImageStage::new();
    common::assert_err_contains(
        stage.process("/nonexistent/file.png".into()),
        "Invalid or missing image file",
    );
    restore();
}

fn create_fake_processed_image(seed: Option<&str>) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    EpaperPipeline::fake(seed.map(str::to_owned));
    let (_dir, input) = common::white_png(10, 10);
    let mut stage = ImageStage::new().format("png").width(800).height(480);
    let path = common::assert_output_exists(stage.process(input.to_string_lossy().as_ref().into()));
    let kept = std::env::temp_dir().join(format!(
        "fake-processed-{}-{}.png",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::copy(&path, &kept).expect("copy fake image");
    kept
}

#[test]
#[serial]
fn produces_identical_bytes_without_a_seed() {
    restore();
    let first = create_fake_processed_image(None);
    let second = create_fake_processed_image(None);
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    let _ = fs::remove_file(first);
    let _ = fs::remove_file(second);
    restore();
}

#[test]
#[serial]
fn produces_different_bytes_for_different_seeds() {
    restore();
    let first = create_fake_processed_image(Some("seed-a"));
    let second = create_fake_processed_image(Some("seed-b"));
    assert_ne!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    let _ = fs::remove_file(first);
    let _ = fs::remove_file(second);
    restore();
}

#[test]
#[serial]
fn produces_identical_bytes_for_the_same_seed() {
    restore();
    let first = create_fake_processed_image(Some("same-seed"));
    let second = create_fake_processed_image(Some("same-seed"));
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    let _ = fs::remove_file(first);
    let _ = fs::remove_file(second);
    restore();
}

#[test]
#[serial]
fn clears_the_seed_when_fake_mode_is_restored() {
    restore();
    EpaperPipeline::fake(Some("temporary-seed".into()));
    assert_eq!(
        EpaperPipeline::get_fake_seed().as_deref(),
        Some("temporary-seed")
    );
    EpaperPipeline::restore();
    assert!(EpaperPipeline::get_fake_seed().is_none());
}

/// Passes the payload on and remembers it, so a test can see the intermediate path.
struct Record(Arc<Mutex<Option<String>>>);

impl Stage for Record {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        *self.0.lock().unwrap() = payload.as_str().map(str::to_owned);
        Ok(payload)
    }
}

struct Fail;

impl Stage for Fail {
    fn process(&mut self, _payload: Payload) -> Result<Payload, ProcessingError> {
        Err(ProcessingError::new("Stage failed"))
    }
}

fn recorded(seen: &Arc<Mutex<Option<String>>>) -> PathBuf {
    PathBuf::from(seen.lock().unwrap().clone().expect("screenshot path"))
}

#[test]
#[serial]
fn pipeline_deletes_the_intermediate_screenshot_and_keeps_the_result() {
    restore();
    EpaperPipeline::fake(None);
    let seen = Arc::new(Mutex::new(None));
    let result = EpaperPipeline::new()
        .model(Model::TRMNL_OG)
        .pipe(BrowserStage::new().html("<html></html>"))
        .pipe(Record(Arc::clone(&seen)))
        .pipe(ImageStage::new().format("png"))
        .process();
    let output = common::assert_output_exists(result);
    let screenshot = recorded(&seen);
    assert!(
        !screenshot.exists(),
        "screenshot {} was left behind",
        screenshot.display()
    );
    fs::remove_file(output).unwrap();
    restore();
}

#[test]
#[serial]
fn pipeline_keeps_the_screenshot_when_it_is_the_result() {
    restore();
    EpaperPipeline::fake(None);
    let result = EpaperPipeline::new()
        .pipe(BrowserStage::new().html("<html></html>"))
        .process();
    let output = common::assert_output_exists(result);
    fs::remove_file(output).unwrap();
    restore();
}

#[test]
#[serial]
fn pipeline_deletes_the_screenshot_when_a_later_stage_fails() {
    restore();
    EpaperPipeline::fake(None);
    let seen = Arc::new(Mutex::new(None));
    let result = EpaperPipeline::new()
        .pipe(BrowserStage::new().html("<html></html>"))
        .pipe(Record(Arc::clone(&seen)))
        .pipe(Fail)
        .process();
    common::assert_err_contains(result, "Pipeline processing failed: Stage failed");
    let screenshot = recorded(&seen);
    assert!(
        !screenshot.exists(),
        "screenshot {} was left behind",
        screenshot.display()
    );
    restore();
}
