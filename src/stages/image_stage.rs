use crate::data::{ModelData, PaletteData};
use crate::fake_image::{FakeFormat, FakeImageFactory};
use crate::model::Model;
use crate::payload::Payload;
use crate::pipeline::EpaperPipeline;
use crate::stage::Stage;
use crate::stages::magick_ext;
use crate::ProcessingError;
use magick_rust::{
    ColorspaceType, CompositeOperator, DitherMethod, FilterType, ImageType, MagickWand, PixelWand,
};
use std::path::{Path, PathBuf};

const DEFAULT_WIDTH: i32 = 800;
const DEFAULT_HEIGHT: i32 = 480;
const DEFAULT_COLORS: i32 = 2;
const DEFAULT_BIT_DEPTH: i32 = 1;
const DEFAULT_OFFSET_X: i32 = 0;
const DEFAULT_OFFSET_Y: i32 = 0;
const DEFAULT_FORMAT: &str = "png";

/// Resizes, shifts, rotates, remaps, and quantizes an image for an e-paper panel.
pub struct ImageStage {
    format: Option<String>,
    width: Option<i32>,
    height: Option<i32>,
    colors: Option<i32>,
    bit_depth: Option<i32>,
    rotation: Option<i32>,
    offset_x: Option<i32>,
    offset_y: Option<i32>,
    output_path: Option<String>,
    colormap: Option<Vec<String>>,
    palette_id: Option<String>,
    explicit_palette_id: Option<String>,
    dither: Option<bool>,
}

impl ImageStage {
    pub fn new() -> Self {
        Self {
            format: None,
            width: None,
            height: None,
            colors: None,
            bit_depth: None,
            rotation: None,
            offset_x: None,
            offset_y: None,
            output_path: None,
            colormap: None,
            palette_id: None,
            explicit_palette_id: None,
            dither: None,
        }
    }

    pub fn format(mut self, format: impl Into<String>) -> Self {
        self.format = Some(format.into());
        self
    }

    pub fn get_format(&self) -> Option<&str> {
        self.format.as_deref()
    }

    pub fn width(mut self, width: i32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: i32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn colors(mut self, colors: i32) -> Self {
        self.colors = Some(colors);
        self
    }

    pub fn get_colors(&self) -> Option<i32> {
        self.colors
    }

    pub fn bit_depth(mut self, depth: i32) -> Self {
        self.bit_depth = Some(depth);
        self
    }

    pub fn get_bit_depth(&self) -> Option<i32> {
        self.bit_depth
    }

    pub fn rotation(mut self, degrees: i32) -> Self {
        self.rotation = Some(degrees);
        self
    }

    pub fn offset_x(mut self, offset: i32) -> Self {
        self.offset_x = Some(offset);
        self
    }

    pub fn offset_y(mut self, offset: i32) -> Self {
        self.offset_y = Some(offset);
        self
    }

    pub fn output_path(mut self, path: impl Into<String>) -> Self {
        self.output_path = Some(path.into());
        self
    }

    pub fn colormap(mut self, colors: Vec<String>) -> Self {
        self.colormap = Some(colors);
        self.palette_id = None;
        self.explicit_palette_id = None;
        self
    }

    pub fn get_colormap(&self) -> Option<&[String]> {
        self.colormap.as_deref()
    }

    /// Overrides the model's default palette.
    pub fn palette(mut self, palette_id: impl Into<String>) -> Self {
        let palette_id = palette_id.into();
        self.explicit_palette_id = Some(palette_id.clone());
        self.apply_palette(&palette_id);
        self
    }

    pub fn get_palette_id(&self) -> Option<&str> {
        self.palette_id.as_deref()
    }

    /// Floyd–Steinberg when `true`. `None` dithers during quantize and does not dither remaps.
    pub fn dither(mut self, enabled: bool) -> Self {
        self.dither = Some(enabled);
        self
    }

    pub fn get_dither(&self) -> Option<bool> {
        self.dither
    }

    /// Consuming form of [`Stage::configure_from_model`].
    pub fn configure_from_model(mut self, model: Model) -> Self {
        self.apply_model(model);
        self
    }

    fn apply_model(&mut self, model: Model) {
        let data = model.get_data();

        if self.width.is_none() {
            self.width = Some(if data.width > 0 {
                data.width
            } else {
                DEFAULT_WIDTH
            });
        }
        if self.height.is_none() {
            self.height = Some(data.height);
        }
        if self.rotation.is_none() {
            self.rotation = Some(data.rotation);
        }
        if self.offset_x.is_none() {
            self.offset_x = Some(data.offset_x);
        }
        if self.offset_y.is_none() {
            self.offset_y = Some(data.offset_y);
        }
        if self.format.is_none() {
            self.format = Some(format_from_mime(&data.mime_type).to_owned());
        }

        if let Some(palette_id) = self.resolve_palette_id(&data) {
            self.apply_palette(&palette_id);
        }

        if self.colors.is_none() {
            self.colors = Some(data.colors);
        }
        if self.bit_depth.is_none() {
            self.bit_depth = Some(data.bit_depth);
        }
    }

    fn resolve_palette_id(&self, data: &ModelData) -> Option<String> {
        if let Some(id) = &self.explicit_palette_id {
            return Some(id.clone());
        }
        if self.colormap.is_some() {
            return None;
        }
        data.resolved_palette_id().map(str::to_owned)
    }

    fn apply_palette(&mut self, palette_id: &str) {
        let Some(palette) = PaletteData::get_by_id(palette_id) else {
            return;
        };

        self.palette_id = Some(palette_id.to_owned());

        if let Some(colors) = palette.colors.clone() {
            self.colormap = Some(colors);
            return;
        }

        self.colormap = None;

        if !is_grayscale_palette(&palette) {
            return;
        }

        if self.colors.is_none() && palette.grays > 0 {
            self.colors = Some(palette.grays);
        }
        if self.bit_depth.is_none() && palette.grays > 0 {
            let depth = (palette.grays as f64).log2().round() as i32;
            self.bit_depth = Some(depth.max(1));
        }
    }

    fn is_color_palette(&self) -> bool {
        if let Some(id) = &self.palette_id {
            if let Some(palette) = PaletteData::get_by_id(id) {
                if palette.colors.is_some() {
                    return true;
                }
            }
        }

        if self.colors.is_some_and(|colors| colors > 256) {
            return true;
        }

        self.colors.is_some_and(|colors| colors > 0) && self.colormap.is_some()
    }

    fn output_format(&self) -> &str {
        self.format.as_deref().unwrap_or(DEFAULT_FORMAT)
    }

    fn generate_output_path(&self, input: &Path) -> PathBuf {
        let extension = self.format.clone().unwrap_or_else(|| {
            input
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or(DEFAULT_FORMAT)
                .to_owned()
        });
        let stem = input
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("image");
        let directory = input.parent().unwrap_or_else(|| Path::new("."));
        directory.join(format!("{stem}_processed.{extension}"))
    }

    fn fake_image(&self, input: &Path) -> Result<String, ProcessingError> {
        let output = self
            .output_path
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.generate_output_path(input));
        let width = u32::try_from(self.width.unwrap_or(DEFAULT_WIDTH)).unwrap_or(1);
        let height = u32::try_from(self.height.unwrap_or(DEFAULT_HEIGHT)).unwrap_or(1);
        let format = if self.output_format() == "bmp" {
            FakeFormat::Bmp
        } else {
            FakeFormat::Png
        };
        FakeImageFactory::write(
            &output,
            width,
            height,
            EpaperPipeline::get_fake_seed().as_deref(),
            format,
        )?;
        Ok(output.to_string_lossy().into_owned())
    }

    fn transform(&self, image: &mut MagickWand) -> Result<(), String> {
        self.resize(image)?;
        self.offset(image)?;
        self.rotate(image)?;
        self.apply_colormap(image)?;
        self.quantize(image)?;

        let depth = usize::try_from(self.bit_depth.unwrap_or(DEFAULT_BIT_DEPTH)).unwrap_or(1);
        image
            .set_image_depth(depth)
            .map_err(|error| error.to_string())?;

        let format = self.output_format();
        if format != "bmp" {
            let magick_format = format_from_mime(format).to_uppercase();
            image
                .set_image_format(&magick_format)
                .map_err(|error| error.to_string())?;
        }

        image.strip_image().map_err(|error| error.to_string())?;
        Ok(())
    }

    fn resize(&self, image: &mut MagickWand) -> Result<(), String> {
        let original_width = image.get_image_width();
        let original_height = image.get_image_height();
        let target_width = positive_dimension(self.width.unwrap_or(DEFAULT_WIDTH));
        let target_height = positive_dimension(self.height.unwrap_or(DEFAULT_HEIGHT));

        if target_width != original_width || target_height != original_height {
            let (fitted_width, fitted_height) =
                best_fit(original_width, original_height, target_width, target_height);
            image
                .resize_image(fitted_width, fitted_height, FilterType::Lanczos)
                .map_err(|error| error.to_string())?;
        }

        center_on_canvas(image, target_width, target_height)
    }

    fn offset(&self, image: &mut MagickWand) -> Result<(), String> {
        if self.offset_x == Some(0) && self.offset_y == Some(0) {
            return Ok(());
        }

        let width = image.get_image_width();
        let height = image.get_image_height();
        let canvas = white_canvas(width, height, image)?;
        let x = isize::try_from(self.offset_x.unwrap_or(DEFAULT_OFFSET_X)).unwrap_or(0);
        let y = isize::try_from(self.offset_y.unwrap_or(DEFAULT_OFFSET_Y)).unwrap_or(0);
        composite_over(&canvas, image, x, y)?;
        *image = canvas;
        Ok(())
    }

    fn rotate(&self, image: &MagickWand) -> Result<(), String> {
        if self.rotation == Some(0) {
            return Ok(());
        }
        let mut background = PixelWand::new();
        background
            .set_color("white")
            .map_err(|error| error.to_string())?;
        let degrees = f64::from(self.rotation.unwrap_or(0));
        image
            .rotate_image(&background, degrees)
            .map_err(|error| error.to_string())
    }

    fn apply_colormap(&self, image: &MagickWand) -> Result<(), String> {
        if let Some(colors) = &self.colormap {
            return set_image_colormap(image, colors, self.dither == Some(true));
        }

        let format = self.output_format();
        let bit_depth = self.bit_depth.unwrap_or(DEFAULT_BIT_DEPTH);
        if format != "png" || bit_depth > 2 {
            return Ok(());
        }

        let colors: Vec<String> = if bit_depth == 2 {
            ["#000000", "#555555", "#aaaaaa", "#ffffff"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        } else {
            ["#000000", "#ffffff"]
                .into_iter()
                .map(str::to_owned)
                .collect()
        };
        set_image_colormap(image, &colors, self.dither == Some(true))
    }

    fn quantize(&self, image: &mut MagickWand) -> Result<(), String> {
        let dither = self.dither.unwrap_or(true);
        image
            .set_option("dither", if dither { "FloydSteinberg" } else { "None" })
            .map_err(|error| error.to_string())?;

        let colorspace = if self.is_color_palette() {
            ColorspaceType::sRGB
        } else {
            ColorspaceType::GRAY
        };
        let count = match &self.colormap {
            Some(colors) if !colors.is_empty() => colors.len(),
            _ => usize::try_from(self.colors.unwrap_or(DEFAULT_COLORS)).unwrap_or(2),
        };
        let method = if dither {
            DitherMethod::FloydSteinberg
        } else {
            DitherMethod::No
        };
        image
            .quantize_image(count, colorspace, 0, method, false)
            .map_err(|error| error.to_string())
    }

    fn write(&self, input: &Path, image: &MagickWand) -> Result<String, String> {
        let output = self
            .output_path
            .clone()
            .map(PathBuf::from)
            .unwrap_or_else(|| self.generate_output_path(input));
        let output_string = output.to_string_lossy().into_owned();
        if self.output_format() == "bmp" {
            image
                .write_image(&format!("BMP3:{output_string}"))
                .map_err(|error| error.to_string())?;
        } else {
            image
                .write_image(&output_string)
                .map_err(|error| error.to_string())?;
        }
        Ok(output_string)
    }
}

impl Default for ImageStage {
    fn default() -> Self {
        Self::new()
    }
}

impl Stage for ImageStage {
    fn process(&mut self, payload: Payload) -> Result<Payload, ProcessingError> {
        let image_path = payload.into_path();
        if !Path::new(&image_path).exists() {
            return Err(ProcessingError::new(format!(
                "Invalid or missing image file: {image_path}"
            )));
        }

        if EpaperPipeline::is_fake() {
            return self.fake_image(Path::new(&image_path)).map(Payload::String);
        }

        magick_ext::ensure_genesis();
        let rendered = (|| {
            let mut image = MagickWand::new();
            image
                .read_image(&image_path)
                .map_err(|error| error.to_string())?;
            self.transform(&mut image)?;
            self.write(Path::new(&image_path), &image)
        })();

        match rendered {
            Ok(path) => Ok(Payload::String(path)),
            Err(error) => Err(ProcessingError::new(format!(
                "Image processing failed: {error}"
            ))),
        }
    }

    fn configure_from_model(&mut self, model: Model) {
        self.apply_model(model);
    }
}

fn is_grayscale_palette(palette: &PaletteData) -> bool {
    palette.colors.is_none() && !palette.id.starts_with("color")
}

fn format_from_mime(mime: &str) -> &'static str {
    match mime {
        "image/bmp" | "bmp" => "bmp",
        "image/webp" | "webp" => "webp",
        _ => DEFAULT_FORMAT,
    }
}

fn positive_dimension(value: i32) -> usize {
    usize::try_from(value).unwrap_or(0)
}

fn best_fit(
    original_width: usize,
    original_height: usize,
    target_width: usize,
    target_height: usize,
) -> (usize, usize) {
    if original_width == 0 || original_height == 0 || target_width == 0 || target_height == 0 {
        return (target_width.max(1), target_height.max(1));
    }
    let aspect = original_width as f64 / original_height as f64;
    let box_aspect = target_width as f64 / target_height as f64;
    if box_aspect > aspect {
        let width = (target_height as f64 * aspect).round().max(1.0) as usize;
        (width, target_height)
    } else {
        let height = (target_width as f64 / aspect).round().max(1.0) as usize;
        (target_width, height)
    }
}

fn white_pixel() -> Result<PixelWand, String> {
    let mut pixel = PixelWand::new();
    pixel
        .set_color("white")
        .map_err(|error| error.to_string())?;
    Ok(pixel)
}

fn white_canvas(width: usize, height: usize, source: &MagickWand) -> Result<MagickWand, String> {
    let mut canvas = MagickWand::new();
    let pixel = white_pixel()?;
    canvas
        .new_image(width, height, &pixel)
        .map_err(|error| error.to_string())?;
    if let Ok(format) = source.get_image_format() {
        canvas
            .set_image_format(&format)
            .map_err(|error| error.to_string())?;
    }
    Ok(canvas)
}

fn composite_over(
    canvas: &MagickWand,
    image: &MagickWand,
    x: isize,
    y: isize,
) -> Result<(), String> {
    canvas
        .compose_images(image, CompositeOperator::Over, false, x, y)
        .map_err(|error| error.to_string())
}

fn center_on_canvas(
    image: &mut MagickWand,
    canvas_width: usize,
    canvas_height: usize,
) -> Result<(), String> {
    let image_width = image.get_image_width();
    let image_height = image.get_image_height();
    if image_width == canvas_width && image_height == canvas_height {
        return Ok(());
    }

    let canvas = white_canvas(canvas_width, canvas_height, image)?;
    let x = ((canvas_width as f64 - image_width as f64) / 2.0).round() as isize;
    let y = ((canvas_height as f64 - image_height as f64) / 2.0).round() as isize;
    composite_over(&canvas, image, x, y)?;
    *image = canvas;
    Ok(())
}

fn set_image_colormap(image: &MagickWand, colors: &[String], dither: bool) -> Result<(), String> {
    let palette_blob = palette_ppm(colors)?;
    let mut palette = MagickWand::new();
    palette
        .read_image_blob(palette_blob)
        .map_err(|error| error.to_string())?;
    palette
        .set_image_type(ImageType::Palette)
        .map_err(|error| error.to_string())?;

    let method = if dither {
        DitherMethod::FloydSteinberg
    } else {
        DitherMethod::No
    };
    magick_ext::remap_image(image, &palette, method)
}

fn palette_ppm(colors: &[String]) -> Result<Vec<u8>, String> {
    let mut bytes = format!("P6\n{} 1\n255\n", colors.len()).into_bytes();
    for color in colors {
        let (red, green, blue) = parse_hex(color)?;
        bytes.extend_from_slice(&[red, green, blue]);
    }
    Ok(bytes)
}

fn parse_hex(color: &str) -> Result<(u8, u8, u8), String> {
    let hex = color.trim().trim_start_matches('#');
    let expanded;
    let hex = if hex.len() == 3 {
        expanded = hex
            .chars()
            .flat_map(|channel| [channel, channel])
            .collect::<String>();
        expanded.as_str()
    } else {
        hex
    };
    if hex.len() != 6 {
        return Err(format!("invalid colormap color '{color}'"));
    }
    let red = u8::from_str_radix(&hex[0..2], 16).map_err(|error| error.to_string())?;
    let green = u8::from_str_radix(&hex[2..4], 16).map_err(|error| error.to_string())?;
    let blue = u8::from_str_radix(&hex[4..6], 16).map_err(|error| error.to_string())?;
    Ok((red, green, blue))
}
