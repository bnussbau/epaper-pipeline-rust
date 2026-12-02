use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage, Model};
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let html = fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/assets/framework2_og.html"),
    )?;

    let png = render(Model::OG_PLUS, &html)?;
    let bmp = render(Model::OG_BMP, &html)?;
    println!("{png}");
    println!("{bmp}");
    Ok(())
}

fn render(model: Model, html: &str) -> Result<String, Box<dyn std::error::Error>> {
    let payload = EpaperPipeline::new()
        .model(model)
        .pipe(BrowserStage::new().html(html))
        .pipe(ImageStage::new())
        .process()?;
    Ok(payload
        .as_str()
        .ok_or("pipeline did not return an image path")?
        .to_owned())
}
