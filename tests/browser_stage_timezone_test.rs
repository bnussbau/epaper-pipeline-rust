use epaper_pipeline::{BrowserStage, Payload, ProcessingError, RenderRequest, Renderer, Stage};
use std::path::Path;
use std::sync::{Arc, Mutex};

mod common;

struct TimezoneRenderer {
    timezone: Arc<Mutex<Option<Option<String>>>>,
}

impl Renderer for TimezoneRenderer {
    fn render(&self, request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        *self.timezone.lock().expect("lock") = Some(request.timezone.clone());
        image::RgbImage::from_pixel(1, 1, image::Rgb([255, 255, 255]))
            .save(output)
            .map_err(|error| ProcessingError::new(error.to_string()))?;
        Ok(())
    }
}

fn stage(timezone: Arc<Mutex<Option<Option<String>>>>) -> BrowserStage {
    BrowserStage::with_renderer(Box::new(TimezoneRenderer { timezone }))
        .html("<html><body>Test</body></html>")
}

#[test]
fn does_not_set_environment_options_by_default_when_no_timezone_provided() {
    let seen = Arc::new(Mutex::new(None));
    let mut browser = stage(Arc::clone(&seen));
    common::assert_output_exists(browser.process(Payload::Null));
    assert_eq!(*seen.lock().expect("lock"), Some(None));
}

#[test]
fn sets_tz_environment_option_when_timezone_is_explicitly_provided() {
    let seen = Arc::new(Mutex::new(None));
    let mut browser = stage(Arc::clone(&seen)).timezone("America/New_York");
    common::assert_output_exists(browser.process(Payload::Null));
    assert_eq!(
        *seen.lock().expect("lock"),
        Some(Some("America/New_York".into()))
    );
}
