use epaper_pipeline::{
    BrowserStage, Browsershot, Model, Payload, ProcessingError, RenderRequest, Renderer, Stage,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

mod common;

struct PngRenderer;

impl Renderer for PngRenderer {
    fn render(&self, _request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        image::RgbImage::from_pixel(1, 1, image::Rgb([255, 255, 255]))
            .save(output)
            .map_err(|error| ProcessingError::new(error.to_string()))?;
        Ok(())
    }
}

/// Writes a partial file, records where, then fails like a crashed browser would.
struct FailingRenderer {
    output: Arc<Mutex<Option<PathBuf>>>,
}

impl Renderer for FailingRenderer {
    fn render(&self, _request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        std::fs::write(output, b"partial").expect("write partial output");
        *self.output.lock().unwrap() = Some(output.to_path_buf());
        Err(ProcessingError::new("renderer crashed"))
    }
}

fn mock_stage() -> BrowserStage {
    BrowserStage::with_renderer(Box::new(PngRenderer)).html("<html></html>")
}

fn html_stage() -> BrowserStage {
    BrowserStage::new().html("<html><body><h1>Test</h1></body></html>")
}

#[test]
fn can_be_instantiated() {
    let _stage = BrowserStage::new();
}

#[test]
fn can_be_instantiated_with_custom_browsershot_instance() {
    let _stage =
        BrowserStage::with_browsershot(Browsershot::html("<html><body>Test</body></html>"));
}

#[test]
fn uses_default_browsershot_when_none_provided() {
    let _stage = BrowserStage::new();
}

#[test]
fn accepts_custom_browsershot_instance_in_constructor() {
    let stage = BrowserStage::with_browsershot(Browsershot::html("<html></html>"))
        .html("<html><body>Test</body></html>");
    assert!(stage.get_width().is_none());
}

#[test]
fn can_set_html_content() {
    let stage = BrowserStage::new().html("<html><body>Test</body></html>");
    assert!(stage.get_width().is_none());
}

#[test]
fn can_set_width_and_height() {
    let stage = BrowserStage::new().width(1024).height(768);
    assert_eq!(stage.get_width(), Some(1024));
    assert_eq!(stage.get_height(), Some(768));
}

#[test]
fn can_set_browsershot_options() {
    let stage = BrowserStage::new().set_browser_option("timeout", 30);
    assert!(stage.get_width().is_none());
}

#[test]
fn can_set_url() {
    let stage = BrowserStage::new().url("https://example.com");
    assert!(stage.get_width().is_none());
}

#[test]
fn throws_exception_when_no_html_content_or_url_is_provided() {
    let mut stage = BrowserStage::new();
    common::assert_err_contains(
        stage.process(Payload::Null),
        "No HTML content or URL provided for browser rendering. Use html() or url() method to set content or URL.",
    );
}

#[test]
fn throws_exception_when_both_html_and_url_are_provided() {
    let mut stage = BrowserStage::new()
        .html("<html><body>Test</body></html>")
        .url("https://example.com");
    common::assert_err_contains(
        stage.process(Payload::Null),
        "Provide either HTML content or a URL, not both. Use html() or url().",
    );
}

#[test]
fn can_process_url_set_on_stage() {
    let mut stage = BrowserStage::with_renderer(Box::new(PngRenderer)).url("https://example.com");
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn can_process_html_set_on_stage() {
    let mut stage = html_stage();
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn can_process_with_custom_width_and_height() {
    let mut stage = html_stage().width(1024).height(768);
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn can_process_with_browsershot_options() {
    let mut stage = html_stage().set_browser_option("timeout", 60_000);
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn can_use_default_dimensions() {
    let stage = BrowserStage::new().use_default_dimensions();
    assert!(stage.get_width().is_none());
}

#[test]
fn can_configure_from_model() {
    let stage = BrowserStage::new().configure_from_model(Model::TRMNL_OG);
    assert_eq!(stage.get_width(), Some(800));
    assert_eq!(stage.get_height(), Some(480));
}

#[test]
fn configures_dimensions_from_model_when_not_using_default_dimensions() {
    let model = Model::TRMNL_OG;
    let stage = BrowserStage::new().configure_from_model(model);
    assert_eq!(
        stage.get_width(),
        Some(u32::try_from(model.get_width()).unwrap())
    );
    assert_eq!(
        stage.get_height(),
        Some(u32::try_from(model.get_height()).unwrap())
    );
}

#[test]
fn ignores_model_dimensions_when_use_default_dimensions_is_called() {
    let stage = BrowserStage::new()
        .use_default_dimensions()
        .configure_from_model(Model::TRMNL_OG);
    assert_eq!(stage.get_width(), Some(800));
    assert_eq!(stage.get_height(), Some(480));
}

#[test]
fn can_process_with_model_configured_dimensions() {
    let mut stage = html_stage().configure_from_model(Model::TRMNL_OG);
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn can_process_with_use_default_dimensions_ignoring_model() {
    let mut stage = html_stage()
        .use_default_dimensions()
        .configure_from_model(Model::TRMNL_OG);
    common::assert_output_exists(stage.process(Payload::Null));
}

#[test]
fn throws_processing_exception_when_browsershot_fails() {
    let mut stage = html_stage().set_browser_option("timeout", 1);
    common::assert_err_contains(stage.process(Payload::Null), "Browser rendering failed:");
}

#[test]
fn cleanup_deletes_the_screenshot() {
    let mut stage = mock_stage();
    let path = common::assert_output_exists(stage.process(Payload::Null));
    stage.cleanup_temporary_files(None);
    assert!(
        !path.exists(),
        "screenshot {} was not deleted",
        path.display()
    );
}

#[test]
fn cleanup_keeps_the_screenshot_to_keep() {
    let mut stage = mock_stage();
    let path = common::assert_output_exists(stage.process(Payload::Null));
    stage.cleanup_temporary_files(Some(&path));
    assert!(
        path.exists(),
        "kept screenshot {} was deleted",
        path.display()
    );
    std::fs::remove_file(path).unwrap();
}

#[test]
fn deletes_the_output_file_when_rendering_fails() {
    let output = Arc::new(Mutex::new(None));
    let mut stage = BrowserStage::with_renderer(Box::new(FailingRenderer {
        output: Arc::clone(&output),
    }))
    .html("<html></html>");
    common::assert_err_contains(stage.process(Payload::Null), "Browser rendering failed:");
    let path = output.lock().unwrap().clone().expect("renderer was called");
    assert!(
        !path.exists(),
        "failed output {} was left behind",
        path.display()
    );
}

/// Records the options of the last render.
struct RecordingRenderer {
    options: Arc<Mutex<BTreeMap<String, Value>>>,
}

impl Renderer for RecordingRenderer {
    fn render(&self, request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        *self.options.lock().unwrap() = request.options.clone();
        PngRenderer.render(request, output)
    }
}

fn rendered_options(
    configure: impl FnOnce(BrowserStage) -> BrowserStage,
) -> BTreeMap<String, Value> {
    let options = Arc::new(Mutex::new(BTreeMap::new()));
    let renderer = RecordingRenderer {
        options: Arc::clone(&options),
    };
    let mut stage =
        configure(BrowserStage::with_renderer(Box::new(renderer)).html("<html></html>"));
    common::assert_output_exists(stage.process(Payload::Null));
    let recorded = options.lock().unwrap().clone();
    recorded
}

#[test]
fn waits_for_network_idle_by_default() {
    let options = rendered_options(|stage| stage);
    assert_eq!(options.get("waitUntil"), Some(&Value::from("networkidle0")));
}

#[test]
fn wait_until_can_be_overridden() {
    let options = rendered_options(|stage| stage.set_browser_option("waitUntil", "load"));
    assert_eq!(options.get("waitUntil"), Some(&Value::from("load")));
}
