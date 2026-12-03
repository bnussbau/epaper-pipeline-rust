use crate::fake_image::{FakeFormat, FakeImageFactory};
use crate::model::Model;
use crate::payload::Payload;
use crate::pipeline::EpaperPipeline;
use crate::stage::Stage;
use crate::ProcessingError;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub use spatie_browsershot::Browsershot;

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

/// Default renderer. Drives [`Browsershot`] the same way the PHP stage does.
#[derive(Debug, Default)]
pub struct ChromeRenderer {
    browsershot: Option<Browsershot>,
}

impl ChromeRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Start from a configured Browsershot, matching PHP's optional constructor instance.
    pub fn with_browsershot(browsershot: Browsershot) -> Self {
        Self {
            browsershot: Some(browsershot),
        }
    }
}

impl Renderer for ChromeRenderer {
    fn render(&self, request: &RenderRequest, output: &Path) -> Result<(), ProcessingError> {
        let mut shot = match (&self.browsershot, &request.source) {
            (Some(browsershot), Source::Url(url)) => browsershot.clone().set_url(url),
            (Some(browsershot), Source::Html(html)) => browsershot.clone().set_html(html),
            (None, Source::Url(url)) => Browsershot::url(url),
            (None, Source::Html(html)) => Browsershot::html(html),
        };
        shot = shot
            .window_size(request.width, request.height)
            .set_screenshot_type("png", None);
        if let Some(timezone) = &request.timezone {
            shot = shot.set_environment_options([("TZ", timezone.as_str())]);
        }
        for (name, value) in &request.options {
            shot = shot.set_option(name, value.clone());
        }
        shot.save(output)
            .map_err(|error| ProcessingError::new(error.to_string()))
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
        Self::with_renderer(Box::new(ChromeRenderer::new()))
    }

    /// Use a preconfigured [`Browsershot`], as PHP's `new BrowserStage($browsershot)` does.
    pub fn with_browsershot(browsershot: Browsershot) -> Self {
        Self::with_renderer(Box::new(ChromeRenderer::with_browsershot(browsershot)))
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
