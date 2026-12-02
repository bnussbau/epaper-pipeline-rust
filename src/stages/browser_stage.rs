use crate::fake_image::{FakeFormat, FakeImageFactory};
use crate::model::Model;
use crate::payload::Payload;
use crate::pipeline::EpaperPipeline;
use crate::stage::Stage;
use crate::ProcessingError;
use headless_chrome::protocol::cdp::{Emulation, Page};
use headless_chrome::{Browser, LaunchOptions};
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEFAULT_WIDTH: u32 = 800;
const DEFAULT_HEIGHT: u32 = 480;

/// What the browser should load.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Html(String),
    Url(String),
}

/// Inputs a [`Renderer`] needs. Mirrors the Browsershot call `BrowserStage` builds.
#[derive(Debug, Clone)]
pub struct RenderRequest {
    pub source: Source,
    pub width: u32,
    pub height: u32,
    pub timezone: Option<String>,
    pub options: BTreeMap<String, Value>,
}

/// Renders a [`RenderRequest`] to a PNG file. Tests pass a mock; the default is Chrome.
pub trait Renderer {
    fn render(&self, request: &RenderRequest, output: &Path) -> Result<(), ProcessingError>;
}

/// Headless Chrome via `headless_chrome`, standing in for Puppeteer.
#[derive(Debug, Default)]
pub struct ChromeRenderer;

impl Renderer for ChromeRenderer {
    fn render(&self, request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        let browser = launch_browser(request.width, request.height)?;
        let tab = browser
            .new_tab()
            .map_err(|error| ProcessingError::new(error.to_string()))?;

        if let Some(timeout) = number_u64(&request.options, "timeout") {
            tab.set_default_timeout(Duration::from_millis(timeout));
        }

        let scale = number_f64(&request.options, "deviceScaleFactor").unwrap_or(1.0);
        tab.call_method(Emulation::SetDeviceMetricsOverride {
            width: request.width,
            height: request.height,
            device_scale_factor: scale,
            mobile: false,
            scale: None,
            screen_width: None,
            screen_height: None,
            position_x: None,
            position_y: None,
            dont_set_visible_size: None,
            screen_orientation: None,
            viewport: None,
            display_feature: None,
            device_posture: None,
        })
        .map_err(|error| ProcessingError::new(error.to_string()))?;

        if let Some(timezone) = &request.timezone {
            tab.call_method(Emulation::SetTimezoneOverride {
                timezone_id: timezone.clone(),
            })
            .map_err(|error| ProcessingError::new(error.to_string()))?;
        }

        let html_file = match &request.source {
            Source::Html(html) => Some(write_html(html)?),
            Source::Url(_) => None,
        };
        let url = match &request.source {
            Source::Html(_) => file_url(html_file.as_ref().expect("html temp file").path())?,
            Source::Url(url) => url.clone(),
        };

        tab.navigate_to(&url)
            .map_err(|error| ProcessingError::new(error.to_string()))?;
        let timeout = number_u64(&request.options, "timeout").unwrap_or(60_000);
        wait_until_ready(&tab, Duration::from_millis(timeout))?;

        if let Some(css) = style_content(&request.options) {
            let literal = serde_json::to_string(&css)
                .map_err(|error| ProcessingError::new(error.to_string()))?;
            let script = format!(
                "(function(){{var s=document.createElement('style');s.textContent={literal};(document.head||document.documentElement).appendChild(s);}})()"
            );
            tab.evaluate(&script, false)
                .map_err(|error| ProcessingError::new(error.to_string()))?;
        }

        if let Some(delay) = number_u64(&request.options, "delay") {
            std::thread::sleep(Duration::from_millis(delay));
        }

        let png = tab
            .capture_screenshot(
                Page::CaptureScreenshotFormatOption::Png,
                None,
                Some(Page::Viewport {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(request.width),
                    height: f64::from(request.height),
                    scale: 1.0,
                }),
                true,
            )
            .map_err(|error| ProcessingError::new(error.to_string()))?;
        std::fs::write(output, png).map_err(|error| ProcessingError::new(error.to_string()))?;
        drop(html_file);
        Ok(())
    }
}

/// Screenshots HTML or a URL. Dimensions fall back to 800×480.
pub struct BrowserStage {
    html: Option<String>,
    url: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    use_default_dimensions: bool,
    options: BTreeMap<String, Value>,
    timezone: Option<String>,
    renderer: Box<dyn Renderer>,
}

impl BrowserStage {
    pub fn new() -> Self {
        Self::with_renderer(Box::new(ChromeRenderer))
    }

    pub fn with_renderer(renderer: Box<dyn Renderer>) -> Self {
        Self {
            html: None,
            url: None,
            width: None,
            height: None,
            use_default_dimensions: false,
            options: BTreeMap::new(),
            timezone: None,
            renderer,
        }
    }

    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html = Some(html.into());
        self
    }

    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: u32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn get_width(&self) -> Option<u32> {
        self.width
    }

    pub fn get_height(&self) -> Option<u32> {
        self.height
    }

    pub fn set_browser_option(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.options.insert(name.into(), value.into());
        self
    }

    pub fn timezone(mut self, timezone: impl Into<String>) -> Self {
        self.timezone = Some(timezone.into());
        self
    }

    pub fn use_default_dimensions(mut self) -> Self {
        self.use_default_dimensions = true;
        self
    }

    pub fn configure_from_model(mut self, model: Model) -> Self {
        self.apply_model(model);
        self
    }

    fn apply_model(&mut self, model: Model) {
        if !self.use_default_dimensions {
            if self.width.is_none() {
                self.width = Some(model_dimension(model.get_width()));
            }
            if self.height.is_none() {
                self.height = Some(model_dimension(model.get_height()));
            }
        } else {
            if self.width.is_none() {
                self.width = Some(DEFAULT_WIDTH);
            }
            if self.height.is_none() {
                self.height = Some(DEFAULT_HEIGHT);
            }
        }
    }

    fn source(&self) -> Result<Source, ProcessingError> {
        let has_html = self.html.as_ref().is_some_and(|html| !html.is_empty());
        let has_url = self.url.as_ref().is_some_and(|url| !url.is_empty());

        if has_html && has_url {
            return Err(ProcessingError::new(
                "Provide either HTML content or a URL, not both. Use html() or url().",
            ));
        }
        if !has_html && !has_url {
            return Err(ProcessingError::new(
                "No HTML content or URL provided for browser rendering. Use html() or url() method to set content or URL.",
            ));
        }

        if has_url {
            Ok(Source::Url(self.url.clone().unwrap_or_default()))
        } else {
            Ok(Source::Html(self.html.clone().unwrap_or_default()))
        }
    }

    fn fake_image() -> Result<String, ProcessingError> {
        let path = temp_png("browsershot_fake_")?;
        FakeImageFactory::write(
            &path,
            DEFAULT_WIDTH,
            DEFAULT_HEIGHT,
            EpaperPipeline::get_fake_seed().as_deref(),
            FakeFormat::Png,
        )?;
        Ok(path.to_string_lossy().into_owned())
    }
}

impl Default for BrowserStage {
    fn default() -> Self {
        Self::new()
    }
}

impl Stage for BrowserStage {
    fn process(&mut self, _payload: Payload) -> Result<Payload, ProcessingError> {
        let source = self.source()?;
        if EpaperPipeline::is_fake() {
            return Self::fake_image().map(Payload::String);
        }

        let request = RenderRequest {
            source,
            width: self.width.unwrap_or(DEFAULT_WIDTH),
            height: self.height.unwrap_or(DEFAULT_HEIGHT),
            timezone: self.timezone.clone(),
            options: self.options.clone(),
        };
        let output = temp_png("browsershot_")?;
        self.renderer.render(&request, &output).map_err(|error| {
            ProcessingError::with_source(format!("Browser rendering failed: {error}"), error)
        })?;

        if !output.exists() {
            return Err(ProcessingError::new(
                "Browser rendering failed: Failed to generate browser screenshot",
            ));
        }
        Ok(Payload::String(output.to_string_lossy().into_owned()))
    }

    fn configure_from_model(&mut self, model: Model) {
        self.apply_model(model);
    }
}

fn model_dimension(value: i32) -> u32 {
    u32::try_from(value).unwrap_or(DEFAULT_WIDTH)
}

fn temp_png(prefix: &str) -> Result<PathBuf, ProcessingError> {
    let file = tempfile::Builder::new()
        .prefix(prefix)
        .suffix(".png")
        .tempfile()
        .map_err(|error| ProcessingError::new(error.to_string()))?;
    file.into_temp_path()
        .keep()
        .map_err(|error| ProcessingError::new(error.to_string()))
}

fn write_html(html: &str) -> Result<tempfile::NamedTempFile, ProcessingError> {
    let mut file = tempfile::Builder::new()
        .suffix(".html")
        .tempfile()
        .map_err(|error| ProcessingError::new(error.to_string()))?;
    file.write_all(html.as_bytes())
        .map_err(|error| ProcessingError::new(error.to_string()))?;
    Ok(file)
}

fn file_url(path: &Path) -> Result<String, ProcessingError> {
    url::Url::from_file_path(path)
        .map(|url| url.to_string())
        .map_err(|()| {
            ProcessingError::new(format!("Failed to build file URL for {}", path.display()))
        })
}

fn launch_browser(width: u32, height: u32) -> Result<Browser, ProcessingError> {
    let options = LaunchOptions::default_builder()
        .headless(true)
        .sandbox(true)
        .window_size(Some((width, height)))
        .build()
        .map_err(|error| ProcessingError::new(error.to_string()))?;
    Browser::new(options).map_err(|error| ProcessingError::new(error.to_string()))
}

fn number_u64(options: &BTreeMap<String, Value>, key: &str) -> Option<u64> {
    options.get(key).and_then(|value| match value {
        Value::Number(number) => number
            .as_u64()
            .or_else(|| number.as_i64().map(|value| value as u64)),
        _ => None,
    })
}

fn number_f64(options: &BTreeMap<String, Value>, key: &str) -> Option<f64> {
    options.get(key).and_then(Value::as_f64)
}

fn style_content(options: &BTreeMap<String, Value>) -> Option<String> {
    options
        .get("addStyleTag")
        .and_then(|value| value.get("content"))
        .and_then(Value::as_str)
        .map(str::to_owned)
}

/// Waits until Chrome has left `about:blank` and finished the navigation.
///
/// `Tab::wait_until_navigated` sleeps 100ms between checks, so a Browsershot
/// timeout under 100ms uses a 1ms poll instead. A 1ms timeout still fails.
fn wait_until_ready(tab: &headless_chrome::Tab, timeout: Duration) -> Result<(), ProcessingError> {
    if timeout >= Duration::from_millis(100) {
        tab.set_default_timeout(timeout);
        return tab
            .wait_until_navigated()
            .map(|_| ())
            .map_err(|error| ProcessingError::new(error.to_string()));
    }

    let started = Instant::now();
    loop {
        if started.elapsed() > timeout {
            return Err(ProcessingError::new("navigation timed out"));
        }
        let left_blank = !tab.get_url().starts_with("about:");
        if left_blank {
            if let Ok(state) = tab.evaluate("document.readyState", false) {
                let complete =
                    matches!(state.value, Some(Value::String(ref ready)) if ready == "complete");
                if complete && started.elapsed() <= timeout {
                    return Ok(());
                }
            }
        }
        if started.elapsed() > timeout {
            return Err(ProcessingError::new("navigation timed out"));
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
