//! Convert HTML or images into device-ready e-paper bitmaps.

pub mod data;
pub mod error;
pub mod fake_image;
pub mod model;
pub mod payload;
pub mod pipeline;
pub mod stage;
pub mod stages;

pub use error::ProcessingError;
pub use fake_image::FakeImageFactory;
pub use model::Model;
pub use payload::Payload;
pub use pipeline::EpaperPipeline;
pub use stage::Stage;
pub use stages::{
    BrowserStage, Browsershot, ChromeRenderer, ImageStage, RenderRequest, Renderer, Source,
};
